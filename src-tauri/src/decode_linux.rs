//! H.264 → NV12 on Linux with the OpenH264 decoder (Cisco), on the CPU. Same public API as the
//! Windows `decode.rs`.
//!
//! scrcpy feeds complete Annex B access units (or SPS/PPS). OpenH264 hands out planar I420; the
//! frame converter wants NV12, so only U and V are interleaved (into one reused buffer): the Y
//! plane is passed on as it is, with its own stride. Colorimetry is not in the bitstream here:
//! phones stream full-range BT.601, which is `ColorInfo::default()` too (see `crate::frame`).
//!
//! Based on the first Linux port by dealenx.

use std::time::{Duration, Instant};

use openh264::decoder::Decoder;
use openh264::formats::YUVSource;

use crate::frame::{ColorInfo, Nv12Frame, Prescale};
use crate::scrcpy::protocol::Codec;

/// This many access units in a row without a picture, each rejected by the decoder, end the
/// stream: the pipeline reconnects, and the new session starts with a key frame.
const MAX_FAILURES_IN_A_ROW: u32 = 30;
/// A rejected access unit is logged at most this often (the first one always is).
const WARN_EVERY: Duration = Duration::from_secs(5);

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("OpenH264: {0}")]
    Codec(#[from] openh264::Error),
    #[error("OpenH264 rejected {count} access units in a row, the last one with: {last}")]
    TooManyFailures { count: u32, last: String },
    #[error("OpenH264 gave a {width}x{height} picture with chroma planes too short for it")]
    ShortPlane { width: u32, height: u32 },
    #[error("this build decodes H.264 only")]
    UnsupportedCodec,
}

pub struct VideoDecoder {
    decoder: Decoder,
    /// Interleaved UV plane of the picture being handed over, reused between pictures.
    uv: Vec<u8>,
    size: Option<(u32, u32)>,
    failures: Failures,
}

impl VideoDecoder {
    /// `width`/`height` come from the scrcpy session packet; OpenH264 reads the real geometry
    /// from the SPS, so they are only the first guess for `picture_size`.
    pub fn new(codec: Codec, width: u32, height: u32) -> Result<Self, DecodeError> {
        // OpenH264 decodes H.264 only; the pipeline asks `supports` first and falls back.
        if codec != Codec::H264 {
            return Err(DecodeError::UnsupportedCodec);
        }
        Ok(Self { decoder: Decoder::new()?, uv: Vec::new(), size: Some((width, height)), failures: Failures::default() })
    }

    /// Only H.264 has a decoder on Linux, without adding a second library.
    pub fn supports(codec: Codec) -> bool {
        codec == Codec::H264
    }

    /// OpenH264 decodes on the CPU only.
    pub fn is_hardware(&self) -> bool {
        false
    }

    /// Size of the pictures coming out: what the session said, then what the decoder gave.
    pub fn picture_size(&self) -> Option<(u32, u32)> {
        self.size
    }

    /// Crop and scale the next pictures before they are handed over; only a GPU decoder can,
    /// so on the CPU the frame converter does it and pictures come out whole.
    pub fn set_prescale(&mut self, _prescale: Option<Prescale>) {}

    /// Feeds one Annex B access unit (a frame, or SPS/PPS) and calls `on_frame` for every
    /// picture that comes out.
    ///
    /// An access unit the decoder rejects is skipped (the next P-frames then show what
    /// OpenH264 makes of the gap), but after `MAX_FAILURES_IN_A_ROW` of them the stream is
    /// given up with an error.
    pub fn decode(&mut self, access_unit: &[u8], _pts_us: u64, on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        // Destructure so the picture (borrowed from `decoder`) and `uv`/`size` are disjoint.
        let Self { decoder, uv, size, failures } = self;
        let picture = match decoder.decode(access_unit) {
            Ok(Some(picture)) => picture,
            // SPS/PPS, or the decoder wants more data.
            Ok(None) => return Ok(()),
            Err(e) => {
                let error = e.to_string();
                failures.reject(&error, Instant::now())?;
                return Ok(());
            }
        };

        let (width, height) = picture.dimensions();
        let (y_stride, u_stride, v_stride) = picture.strides();
        let (cw, ch) = (width.div_ceil(2), height.div_ceil(2));
        let short = || DecodeError::ShortPlane { width: width as u32, height: height as u32 };
        interleave_uv(uv, picture.u(), u_stride, picture.v(), v_stride, cw, ch).ok_or_else(short)?;
        if picture.y().len() < y_stride * height {
            return Err(short());
        }

        failures.clear();
        *size = Some((width as u32, height as u32));
        on_frame(&Nv12Frame {
            width: width as u32,
            height: height as u32,
            y: picture.y(),
            y_stride: y_stride as u32,
            uv,
            uv_stride: (cw * 2) as u32,
            color: ColorInfo::default(),
            prescaled: false,
        });
        Ok(())
    }
}

/// Weaves `rows` rows of `cw` U and V samples (planes `u_stride` and `v_stride` apart) into a
/// tight NV12 chroma plane `cw * 2` bytes wide: U V U V ... `None` when a plane is too short.
fn interleave_uv(dst: &mut Vec<u8>, u: &[u8], u_stride: usize, v: &[u8], v_stride: usize, cw: usize, rows: usize) -> Option<()> {
    fn row_of(plane: &[u8], stride: usize, row: usize, len: usize) -> Option<&[u8]> {
        plane.get(row * stride..row * stride + len)
    }
    dst.resize(cw * 2 * rows, 0);
    for (row, out) in dst.chunks_exact_mut((cw * 2).max(1)).enumerate().take(rows) {
        let (u_row, v_row) = (row_of(u, u_stride, row, cw)?, row_of(v, v_stride, row, cw)?);
        for (pair, (&u, &v)) in out.chunks_exact_mut(2).zip(u_row.iter().zip(v_row)) {
            pair[0] = u;
            pair[1] = v;
        }
    }
    Some(())
}

/// Rejected access units, counted until a picture comes out.
#[derive(Default)]
struct Failures {
    in_a_row: u32,
    last_warned: Option<Instant>,
    /// Rejections since the last warning that were not logged.
    unlogged: u32,
}

impl Failures {
    fn clear(&mut self) {
        self.in_a_row = 0;
    }

    /// Counts one more rejected access unit and logs it unless one was logged lately. Errors
    /// once there are `MAX_FAILURES_IN_A_ROW` of them in a row.
    fn reject(&mut self, error: &str, now: Instant) -> Result<(), DecodeError> {
        self.in_a_row += 1;
        if self.in_a_row >= MAX_FAILURES_IN_A_ROW {
            return Err(DecodeError::TooManyFailures { count: self.in_a_row, last: error.to_string() });
        }
        if self.last_warned.is_none_or(|t| now.duration_since(t) >= WARN_EVERY) {
            log::warn!("H.264 decoder rejected an access unit, skipping it ({} in a row, {} more not logged): {error}", self.in_a_row, self.unlogged);
            self.last_warned = Some(now);
            self.unlogged = 0;
        } else {
            self.unlogged += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Planar chroma with stride `stride` and rows of `cw` samples counting up from `base`;
    /// the padding is filled with 0xEE.
    fn plane(base: u8, stride: usize, cw: usize, rows: usize) -> Vec<u8> {
        (0..stride * rows).map(|i| if i % stride < cw { base + (i / stride * cw + i % stride) as u8 } else { 0xEE }).collect()
    }

    #[test]
    fn a_new_decoder_is_software_and_knows_the_session_size() {
        let mut d = VideoDecoder::new(Codec::H264, 640, 480).unwrap();
        assert!(!d.is_hardware());
        assert_eq!(d.picture_size(), Some((640, 480)));
        d.set_prescale(None);
        // SPS/PPS alone (a tiny 16x16 Baseline set) give no picture and no error.
        let config = [0, 0, 0, 1, 0x67, 0x42, 0xc0, 0x0a, 0xda, 0x1e, 0x84, 0, 0, 0, 1, 0x68, 0xce, 0x3c, 0x80];
        d.decode(&config, 0, &mut |_| panic!("no picture expected")).unwrap();
    }

    #[test]
    fn u_and_v_are_interleaved() {
        let (cw, rows) = (3, 2);
        let u = plane(10, cw, cw, rows);
        let v = plane(100, cw, cw, rows);
        let mut uv = Vec::new();
        interleave_uv(&mut uv, &u, cw, &v, cw, cw, rows).unwrap();
        assert_eq!(uv, [10, 100, 11, 101, 12, 102, 13, 103, 14, 104, 15, 105]);
    }

    #[test]
    fn padding_is_left_out_of_the_chroma_plane() {
        // Stride 8 for 3 samples, different strides for U and V, and a dirty reused buffer.
        let (cw, rows) = (3, 2);
        let u = plane(10, 8, cw, rows);
        let v = plane(100, 5, cw, rows);
        let mut uv = vec![0x55; 40];
        interleave_uv(&mut uv, &u, 8, &v, 5, cw, rows).unwrap();
        assert_eq!(uv, [10, 100, 11, 101, 12, 102, 13, 103, 14, 104, 15, 105]);
        assert!(!uv.contains(&0xEE) && !uv.contains(&0x55));
    }

    #[test]
    fn a_short_chroma_plane_is_refused() {
        let u = plane(10, 4, 3, 2);
        let v = plane(100, 4, 3, 1);
        assert!(interleave_uv(&mut Vec::new(), &u, 4, &v, 4, 3, 2).is_none());
    }

    #[test]
    fn thirty_rejected_access_units_in_a_row_end_the_stream() {
        let mut failures = Failures::default();
        let now = Instant::now();
        for _ in 1..MAX_FAILURES_IN_A_ROW {
            failures.reject("bad", now).unwrap();
        }
        match failures.reject("bad", now) {
            Err(DecodeError::TooManyFailures { count, last }) => assert_eq!((count, last.as_str()), (MAX_FAILURES_IN_A_ROW, "bad")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_picture_resets_the_failure_count() {
        let mut failures = Failures::default();
        let now = Instant::now();
        for _ in 0..3 * MAX_FAILURES_IN_A_ROW {
            for _ in 1..MAX_FAILURES_IN_A_ROW {
                failures.reject("bad", now).unwrap();
            }
            failures.clear();
        }
    }

    #[test]
    fn warnings_are_rate_limited() {
        let mut failures = Failures::default();
        let start = Instant::now();
        failures.reject("a", start).unwrap();
        assert_eq!((failures.last_warned, failures.unlogged), (Some(start), 0));
        failures.reject("b", start + Duration::from_secs(1)).unwrap();
        failures.reject("c", start + Duration::from_secs(4)).unwrap();
        assert_eq!((failures.last_warned, failures.unlogged), (Some(start), 2));
        let later = start + WARN_EVERY;
        failures.reject("d", later).unwrap();
        assert_eq!((failures.last_warned, failures.unlogged), (Some(later), 0));
    }

    /// The recorded OnePlus 11R stream (High profile, 1 IDR + P-frames, no B-frames): every
    /// frame fed comes out as a whole 640x480 NV12 picture with the right plane sizes.
    #[test]
    fn the_real_stream_decodes_frame_for_frame() {
        use crate::scrcpy::protocol::{self, Packet};

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/oneplus11r-front-640x480.scrcpy");
        let data = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut reader = &data[..];
        let mut packets = Vec::new();
        while let Ok(p) = protocol::read_packet(&mut reader) {
            packets.push(p);
        }

        let mut decoder = VideoDecoder::new(Codec::H264, 640, 480).unwrap();
        let (mut fed, mut decoded) = (0, 0);
        let mut last_pts = None;
        for p in &packets {
            let (data, pts) = match p {
                Packet::Session { .. } => continue,
                Packet::Config(c) => (c, 0),
                Packet::Frame { data, pts_us, .. } => (data, *pts_us),
            };
            fed += matches!(p, Packet::Frame { .. }) as u32;
            decoder
                .decode(data, pts, &mut |f| {
                    assert_eq!((f.width, f.height), (640, 480));
                    assert!(f.y_stride >= 640 && f.uv_stride == 640 && !f.prescaled);
                    assert!(f.y.len() >= (f.y_stride * 480) as usize);
                    assert_eq!(f.uv.len(), 640 * 240);
                    assert_eq!(f.color, ColorInfo::default());
                    decoded += 1;
                    last_pts = Some(pts);
                })
                .unwrap();
        }
        assert_eq!(decoder.picture_size(), Some((640, 480)));
        assert_eq!(decoder.failures.in_a_row, 0);
        println!("fixture: fed {fed} frames, decoded {decoded}, last pts {last_pts:?}");
        assert!(decoded >= 78 && decoded + 1 >= fed, "{decoded} of {fed} frames decoded");
    }

    #[test]
    fn garbage_is_skipped_until_there_is_too_much_of_it() {
        let mut d = VideoDecoder::new(Codec::H264, 640, 480).unwrap();
        // A slice NAL without any parameter sets: nothing to decode it with.
        let garbage = [0, 0, 0, 1, 0x41, 0x9a, 0x00, 0x11, 0x22, 0x33];
        let mut result = Ok(());
        let mut rejected = 0;
        for _ in 0..MAX_FAILURES_IN_A_ROW + 5 {
            result = d.decode(&garbage, 0, &mut |_| panic!("no picture expected"));
            if result.is_err() {
                break;
            }
            rejected = d.failures.in_a_row;
        }
        // Either OpenH264 rejected each one and the 30th ended the stream, or it quietly asked
        // for more data every time (then nothing was counted and there is no error).
        match result {
            Err(DecodeError::TooManyFailures { count, .. }) => assert_eq!(count, MAX_FAILURES_IN_A_ROW),
            Ok(()) => assert_eq!(rejected, 0),
            Err(e) => panic!("{e}"),
        }
    }
}
