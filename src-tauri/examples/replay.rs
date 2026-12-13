//! Replays a raw stream recorded with `plugcam-cli --dump FILE` through the decoder and the
//! frame converter, without a phone, and times both. Optionally saves the last converted
//! frame as a BMP (the first ones are often still dark while the camera starts).
//!
//! cargo run --release --example replay -- FILE [last-frame.bmp]
//!
//! `PLUGCAM_SOFTWARE_DECODE=1` compares with decoding on the CPU.

use std::io::Write;
use std::time::{Duration, Instant};

use plugcam::decode::VideoDecoder;
use plugcam::frame::FrameConverter;
use plugcam::scrcpy::protocol::{self, Codec, Packet};

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: replay FILE [last-frame.bmp]");
    let bmp = args.next();
    env_logger::Builder::new().filter_level(log::LevelFilter::Info).init();

    let data = std::fs::read(&path).expect("read dump");
    let mut r = data.as_slice();
    let mut decoder = None;
    let mut converter = FrameConverter::new(1920, 1080);
    // PLUGCAM_CROP=left,right,top,bottom (percent) times the converter with a crop.
    if let Ok(v) = std::env::var("PLUGCAM_CROP") {
        let p: Vec<f64> = v.split(',').map(|n| n.trim().parse().expect("PLUGCAM_CROP: four numbers")).collect();
        let crop = plugcam::frame::Crop::percent(p[0], p[1], p[2], p[3]);
        println!("crop {crop:?}");
        converter.set_crop(crop);
    }
    // PLUGCAM_ROTATION=90|180|270 and PLUGCAM_MIRROR=1 turn the picture like the settings do.
    if let Ok(v) = std::env::var("PLUGCAM_ROTATION") {
        converter.set_rotation(v.trim().parse().expect("PLUGCAM_ROTATION: degrees"));
    }
    if std::env::var("PLUGCAM_MIRROR").is_ok_and(|v| v != "0") {
        converter.set_mirror(true);
    }
    // PLUGCAM_CODEC=h265 replays a dump recorded with `plugcam-cli --codec h265 --dump`.
    let codec = match std::env::var("PLUGCAM_CODEC").as_deref() {
        Ok("h265" | "hevc") => Codec::H265,
        _ => Codec::H264,
    };
    let (mut packets, mut frames) = (0, 0);
    let (mut decode_time, mut convert_time) = (Duration::ZERO, Duration::ZERO);
    let cpu_start = process_cpu();
    let wall_start = Instant::now();

    while !r.is_empty() {
        let packet = match protocol::read_packet(&mut r) {
            Ok(p) => p,
            Err(e) => {
                println!("stream ends: {e}");
                break;
            }
        };
        packets += 1;
        match packet {
            Packet::Session { width, height } => {
                println!("session {width}x{height}");
                decoder = Some(VideoDecoder::new(codec, width, height).expect("decoder"));
            }
            Packet::Config(c) => decoder.as_mut().unwrap().decode(&c, 0, &mut |_| {}).expect("config"),
            Packet::Frame { pts_us, data, .. } => {
                let d = decoder.as_mut().unwrap();
                let started = Instant::now();
                let mut converting = Duration::ZERO;
                if let Some((w, h)) = d.picture_size() {
                    d.set_prescale(converter.prescale(w, h));
                }
                d.decode(&data, pts_us, &mut |f| {
                    frames += 1;
                    let t = Instant::now();
                    converter.convert(f).expect("convert");
                    converting += t.elapsed();
                })
                .unwrap_or_else(|e| panic!("packet {packets}: {e}"));
                decode_time += started.elapsed() - converting;
                convert_time += converting;
            }
        }
    }
    println!("{packets} packets, {frames} frames decoded");
    if let Some(path) = bmp {
        write_bmp(&path, 1920, 1080, converter.output());
    }
    let per_frame = |d: Duration| d.as_secs_f64() * 1000.0 / frames.max(1) as f64;
    println!("decode {:.2} ms, convert {:.2} ms per frame", per_frame(decode_time), per_frame(convert_time));
    let (wall, cpu) = (wall_start.elapsed(), process_cpu() - cpu_start);
    println!("CPU time {:.2} ms per frame ({:.1} cores while replaying)", per_frame(cpu), cpu.as_secs_f64() / wall.as_secs_f64());
    println!("private memory: {} MB now, {} MB at most", private_mb().0, private_mb().1);
}

/// Private bytes of this process in MB: current and peak.
#[cfg(not(windows))]
fn private_mb() -> (usize, usize) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |key: &str| {
        status.lines().find_map(|l| l.strip_prefix(key)?.split_whitespace().next()?.parse::<usize>().ok()).unwrap_or(0)
    };
    (kb("VmRSS:") >> 10, kb("VmHWM:") >> 10)
}

/// Private bytes of this process in MB: current and peak.
#[cfg(windows)]
fn private_mb() -> (usize, usize) {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size).unwrap() };
    (c.PrivateUsage >> 20, c.PeakPagefileUsage >> 20)
}

/// User + kernel time of this process so far.
#[cfg(not(windows))]
fn process_cpu() -> Duration {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let time = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1000);
    time(usage.ru_utime) + time(usage.ru_stime)
}

/// User + kernel time of this process so far.
#[cfg(windows)]
fn process_cpu() -> Duration {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let [mut a, mut b, mut kernel, mut user] = [FILETIME::default(); 4];
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user).unwrap() };
    let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    Duration::from_nanos((ticks(kernel) + ticks(user)) * 100)
}

fn write_bmp(path: &str, w: u32, h: u32, bgr: &[u8]) {
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut f = std::fs::File::create(path).unwrap();
    let mut header = Vec::with_capacity(54);
    header.extend(b"BM");
    header.extend(size.to_le_bytes());
    header.extend([0u8; 4]);
    header.extend(54u32.to_le_bytes());
    header.extend(40u32.to_le_bytes());
    header.extend((w as i32).to_le_bytes());
    header.extend((-(h as i32)).to_le_bytes()); // top-down
    header.extend(1u16.to_le_bytes());
    header.extend(24u16.to_le_bytes());
    header.extend([0u8; 24]);
    f.write_all(&header).unwrap();
    let pad = vec![0u8; (row - w * 3) as usize];
    for line in bgr.chunks_exact(w as usize * 3) {
        f.write_all(line).unwrap();
        f.write_all(&pad).unwrap();
    }
}
