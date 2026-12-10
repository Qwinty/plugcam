//! Phone PCM between the scrcpy reader and the virtual microphone's output clock.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const RATE: u32 = 48_000;
/// Extra camera capture latency over mic capture on the phone (ms); calibrated on real hardware.
pub const PHONE_CAMERA_EXTRA_MS: f32 = 0.0;

const FRAMES_PER_MS: f64 = RATE as f64 / 1000.0;
const BASE_FILL: usize = RATE as usize / 25;
const MAX_EXTRA_MS: f64 = 300.0;
const HEADROOM: usize = RATE as usize / 5;
const FADE: usize = RATE as usize / 200;
const GAIN_RAMP: usize = RATE as usize / 100;

/// Post-limiter output RMS and peak, each mapped as ((dBFS + 48) / 42) clamped to 0..=1.
/// Silence and levels at or below -48 dBFS read 0, levels at or above -6 dBFS read 1.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MicLevel {
    pub rms: f32,
    pub peak: f32,
    pub hot: bool,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioStats {
    pub fill_ms: f32,
    pub ratio_ppm: f32,
    pub underruns: u64,
    pub overflows: u64,
    pub limiting: bool,
    pub silent_for_ms: u64,
    pub packets_received: u64,
}

pub fn gain_db(percent: u16) -> f32 {
    match percent {
        0 => f32::NEG_INFINITY,
        1..=100 => 40.0 * (f32::from(percent) / 100.0).log10(),
        _ => f32::from(percent - 100) * 0.18,
    }
}

#[derive(Default)]
pub struct MeterSlot {
    enabled: AtomicBool,
    level: Mutex<Option<MicLevel>>,
    ready: Condvar,
}

impl MeterSlot {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn set_enabled(&self, on: bool) {
        let mut level = self.level.lock().unwrap();
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            *level = None;
            self.ready.notify_all();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn offer(&self, level: MicLevel) {
        if !self.is_enabled() {
            return;
        }
        let mut slot = self.level.lock().unwrap();
        if self.is_enabled() {
            *slot = Some(level);
            self.ready.notify_one();
        }
    }

    pub fn take(&self, timeout: Duration) -> Option<MicLevel> {
        let slot = self.level.lock().unwrap();
        let (mut slot, _) =
            self.ready.wait_timeout_while(slot, timeout, |level| level.is_none() && self.is_enabled()).unwrap();
        slot.take()
    }

    pub fn clear(&self) {
        *self.level.lock().unwrap() = None;
    }
}

#[derive(Clone, Copy)]
struct Ramp {
    value: f32,
    target: f32,
    step: f32,
    remaining: usize,
}

impl Ramp {
    fn new(value: f32) -> Self {
        Self { value, target: value, step: 0.0, remaining: 0 }
    }

    fn set(&mut self, target: f32, frames: usize) {
        if target != self.target {
            self.target = target;
            self.remaining = frames;
            self.step = (target - self.value) / frames as f32;
        }
    }

    fn next(&mut self) -> f32 {
        if self.remaining != 0 {
            self.remaining -= 1;
            self.value = if self.remaining == 0 { self.target } else { self.value + self.step };
        }
        self.value
    }
}

fn channels(frame: &[u8; 4]) -> (i16, i16) {
    (i16::from_le_bytes([frame[0], frame[1]]), i16::from_le_bytes([frame[2], frame[3]]))
}

#[derive(Default)]
struct Downmix {
    dominant_right: Option<bool>,
    challenger_frames: usize,
    right_weight: Option<Ramp>,
}

impl Downmix {
    fn append(&mut self, frames: &[[u8; 4]], skip: usize, ring: &mut VecDeque<f32>, silent_frames: &mut u64) {
        let (mut ll, mut rr, mut lr) = (0.0, 0.0, 0.0);
        for frame in frames {
            let (left, right) = channels(frame);
            // One s16 LSB is -90.3 dBFS. Inspect both raw mics before gain or channel selection.
            if left.unsigned_abs().max(right.unsigned_abs()) <= 1 {
                *silent_frames += 1;
            } else {
                *silent_frames = 0;
            }
            let (l, r) = (f64::from(left), f64::from(right));
            ll += l * l;
            rr += r * r;
            lr += l * r;
        }

        let right = self.dominant_right.unwrap_or(rr > ll);
        if ll + rr > 0.0 {
            self.dominant_right = Some(right);
        }
        let correlated = lr > 0.90 * (ll * rr).sqrt() || ll + rr == 0.0;
        let (current, other) = if right { (rr, ll) } else { (ll, rr) };
        let mut switch_at = usize::MAX;
        if !correlated && other > current * 1.995262315 {
            switch_at = RATE as usize / 2 - self.challenger_frames;
            if frames.len() >= switch_at {
                self.dominant_right = Some(!right);
                self.challenger_frames = 0;
            } else {
                self.challenger_frames += frames.len();
            }
        } else {
            self.challenger_frames = 0;
        }

        let target = if correlated { 0.5 } else { u8::from(right) as f32 };
        let mix = self.right_weight.get_or_insert_with(|| Ramp::new(target));
        mix.set(target, GAIN_RAMP);
        for (i, frame) in frames.iter().enumerate() {
            if i == switch_at {
                mix.set(u8::from(!right) as f32, GAIN_RAMP);
            }
            let weight = mix.next();
            if i >= skip {
                let (l, r) = channels(frame);
                let l = f32::from(l);
                ring.push_back((l + weight * (f32::from(r) - l)) / 32768.0);
            }
        }
    }
}

#[derive(Default)]
struct PlayoutClock {
    extra_ms: f64,
    applied_extra: f64,
    prime_frames: usize,
    elapsed: f64,
    fill: Option<f64>,
    integral: f64,
    correction: f64,
}

impl PlayoutClock {
    fn target(&self) -> f64 {
        BASE_FILL as f64 + self.extra_ms * FRAMES_PER_MS
    }

    fn update(&mut self, frames: usize, buffered: f64, desired_ms: f64) {
        let dt = frames as f64 / f64::from(RATE);
        self.extra_ms += (desired_ms - self.extra_ms).clamp(-2.0 * dt, 2.0 * dt);
        let target = self.target();
        // Account for the samples we deliberately consumed before filtering arrival jitter.
        // The integral estimates the phone's clock offset. A progressively longer EMA
        // rejects bursts during steady playout without delaying initial acquisition.
        let fill = self.fill.get_or_insert(target);
        *fill += (self.integral - self.correction) * frames as f64;
        let tau = (1.0 + self.elapsed / 4.0).min(120.0);
        *fill += (buffered - *fill) * -(-dt / tau).exp_m1();
        self.elapsed += dt;
        // Error is seconds of audio, so the gains are independent of callback size.
        let error = (*fill - target) / f64::from(RATE);
        let proportional = 0.040 * error;
        const LIMIT: f64 = 500e-6;
        // The +/-500 ppm actuator can build only 0.5 ms of delay per second. Charge
        // intentional delay to A/V alignment as it is actually applied; otherwise a
        // large video-latency change winds up the crystal-drift integral for minutes.
        let clock_error = (*fill - BASE_FILL as f64 - self.applied_extra) / f64::from(RATE);
        let next = (self.integral + 0.0007 * clock_error * dt).clamp(-LIMIT, LIMIT);
        let drift_proportional = 0.040 * clock_error;
        if (drift_proportional + next).abs() <= LIMIT || next.abs() < self.integral.abs() {
            self.integral = next;
        }
        self.correction = (proportional + self.integral).clamp(-LIMIT, LIMIT);
        let drift_only = (drift_proportional + self.integral).clamp(-LIMIT, LIMIT);
        self.applied_extra += (drift_only - self.correction) * frames as f64;
    }
}

struct Limiter {
    gain: f32,
    hot_frames: usize,
}

impl Default for Limiter {
    fn default() -> Self {
        Self { gain: 1.0, hot_frames: 0 }
    }
}

// Continuous slope at the knee, asymptotic ceiling. The transient knee catches the very
// first peak while the 1 ms attack is still moving, without look-ahead or hard clipping.
fn soft_knee(peak: f32, knee: f32) -> f32 {
    let excess = peak - knee;
    knee + excess / (1.0 + excess / (0.99 - knee))
}

impl Limiter {
    fn process(&mut self, raw: f32, gain: f32) -> f32 {
        const KNEE: f32 = 0.707_945_76;
        let input = raw * gain;
        let peak = input.abs();
        let target = if peak > KNEE { soft_knee(peak, KNEE) / peak } else { 1.0 };
        // 1 - exp(-1 / (RATE * tau)), for 1 ms attack and 100 ms release.
        let rate = if target < self.gain { 0.020_617_82 } else { 0.000_208_312 };
        self.gain += (target - self.gain) * rate;
        let reduced = input * self.gain;
        let output = if reduced.abs() > 0.95 { soft_knee(reduced.abs(), 0.95).copysign(input) } else { reduced };
        if raw.abs() >= 32767.0 / 32768.0 || peak >= 1.0 || self.gain < 0.891_250_9 {
            self.hot_frames = RATE as usize / 4;
        } else {
            self.hot_frames = self.hot_frames.saturating_sub(1);
        }
        output
    }
}

struct AudioBuffer {
    mono: VecDeque<f32>,
    downmix: Downmix,
    clock: PlayoutClock,
    phase: f64,
    previous: f32,
    playing: bool,
    last_output: f32,
    fade_from: f32,
    fade: Ramp,
    gain: Ramp,
    limiter: Limiter,
    video_latency_ms: f32,
    silent_frames: u64,
    stats: AudioStats,
}

impl AudioBuffer {
    fn start_fade(&mut self) {
        self.fade_from = self.last_output;
        self.fade = Ramp::new(0.0);
        self.fade.set(1.0, FADE);
    }

    fn interpolate(&mut self) -> f32 {
        let (a, b, c, d) = (self.previous, self.mono[0], self.mono[1], self.mono[2]);
        let t = self.phase as f32;
        let sample = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
        self.phase += 1.0 + self.clock.correction;
        let advance = self.phase as usize;
        self.phase -= advance as f64;
        for _ in 0..advance {
            self.previous = self.mono.pop_front().unwrap();
        }
        sample
    }

    fn render(&mut self, out: &mut [f32], queued: u32, latency_ms: f32) {
        let fill = self.mono.len() as f64 + f64::from(queued);
        if !self.playing && !self.mono.is_empty() {
            // Prime on the output clock: crossing a packet-size watermark on a burst would
            // permanently bias the starting fill by the jitter of that particular packet.
            if self.clock.prime_frames == 0 {
                self.clock.prime_frames = fill as usize;
                if fill < self.clock.target() {
                    // The first nonempty observation is a packet arrival. Center it in the
                    // callback interval so we don't prime on the crest of the packet sawtooth.
                    self.clock.prime_frames = self.clock.prime_frames.saturating_sub(out.len() / 2);
                }
            }
            let reserve = (self.clock.target() - f64::from(queued)).clamp(3.0, BASE_FILL as f64 / 2.0);
            if self.clock.prime_frames as f64 >= self.clock.target()
                && self.mono.len() as f64 >= reserve
                && self.fade.remaining == 0
            {
                self.playing = true;
                self.previous = self.mono[0];
                self.start_fade();
            } else {
                self.clock.prime_frames += out.len();
            }
        }
        if self.playing {
            let desired =
                f64::from(self.video_latency_ms + PHONE_CAMERA_EXTRA_MS - latency_ms).clamp(0.0, MAX_EXTRA_MS);
            self.clock.update(out.len(), fill, desired);
            self.stats.fill_ms = (self.clock.fill.unwrap() / FRAMES_PER_MS) as f32;
            self.stats.ratio_ppm = (self.clock.correction * 1e6) as f32;
        } else {
            self.stats.fill_ms = (fill / FRAMES_PER_MS) as f32;
        }
        for dst in out {
            if self.playing && self.mono.len() < 3 {
                self.playing = false;
                self.mono.clear();
                self.phase = 0.0;
                self.clock = PlayoutClock {
                    extra_ms: self.clock.extra_ms,
                    applied_extra: self.clock.extra_ms * FRAMES_PER_MS,
                    ..PlayoutClock::default()
                };
                self.stats.ratio_ppm = 0.0;
                self.silent_frames = 0;
                self.stats.underruns += 1;
                self.start_fade();
            }
            let sample = if self.playing { self.interpolate() } else { 0.0 };
            let output = self.limiter.process(sample, self.gain.next());
            self.last_output = if self.fade.remaining > 0 {
                let blend = self.fade.next();
                self.fade_from * (1.0 - blend) + output * blend
            } else {
                output
            };
            *dst = self.last_output;
        }
        self.stats.limiting = self.limiter.hot_frames > 0;
    }
}

pub struct AudioBus {
    buffer: Mutex<AudioBuffer>,
    meter: Arc<MeterSlot>,
}

impl AudioBus {
    pub fn new(meter: Arc<MeterSlot>) -> Arc<Self> {
        Arc::new(Self {
            buffer: Mutex::new(AudioBuffer {
                mono: VecDeque::with_capacity(BASE_FILL + (MAX_EXTRA_MS * FRAMES_PER_MS) as usize + HEADROOM),
                downmix: Downmix::default(),
                clock: PlayoutClock::default(),
                phase: 0.0,
                previous: 0.0,
                playing: false,
                last_output: 0.0,
                fade_from: 0.0,
                fade: Ramp::new(1.0),
                gain: Ramp::new(1.0),
                limiter: Limiter::default(),
                video_latency_ms: 0.0,
                silent_frames: 0,
                stats: AudioStats::default(),
            }),
            meter,
        })
    }

    pub fn push_stereo_s16(&self, pcm: &[u8], _pts_us: u64) {
        let (frames, _) = pcm.as_chunks::<4>();
        if frames.is_empty() {
            return;
        }
        let mut guard = self.buffer.lock().unwrap();
        let buffer = &mut *guard;
        let cap = buffer.clock.target().ceil() as usize + HEADROOM;
        let excess = (buffer.mono.len() + frames.len()).saturating_sub(cap);
        let discard = excess.min(buffer.mono.len());
        let overlap = (excess > 0 && buffer.playing).then(|| {
            let mut old = [buffer.mono.back().copied().unwrap_or(buffer.previous); FADE];
            for (dst, sample) in old.iter_mut().zip(&buffer.mono) {
                *dst = *sample;
            }
            old
        });
        if excess > 0 {
            buffer.mono.drain(..discard);
            buffer.stats.overflows += 1;
        }
        buffer.downmix.append(frames, excess - discard, &mut buffer.mono, &mut buffer.silent_frames);
        if let Some(old) = overlap {
            for (i, (dst, sample)) in buffer.mono.iter_mut().zip(old).enumerate() {
                let blend = (i + 1) as f32 / FADE as f32;
                *dst = sample + (*dst - sample) * blend;
            }
        }
        buffer.stats.packets_received += 1;
    }

    pub fn mark_gap(&self) {
        let mut buffer = self.buffer.lock().unwrap();
        buffer.mono.clear();
        buffer.start_fade();
        buffer.playing = false;
        buffer.phase = 0.0;
        buffer.clock = PlayoutClock::default();
        buffer.downmix = Downmix::default();
        buffer.limiter = Limiter::default();
        buffer.video_latency_ms = 0.0;
        buffer.silent_frames = 0;
        buffer.stats = AudioStats::default();
        self.meter.clear();
    }

    pub fn set_video_latency_ms(&self, ms: f32) {
        self.buffer.lock().unwrap().video_latency_ms = ms;
    }

    pub fn set_gain(&self, percent: u16) {
        self.buffer.lock().unwrap().gain.set(10_f32.powf(gain_db(percent.min(200)) / 20.0), GAIN_RAMP);
    }

    pub fn pull_mono_f32(&self, out: &mut [f32], device_queued_frames: u32, out_latency_ms: f32) {
        if out.is_empty() {
            return;
        }
        let mut buffer = self.buffer.lock().unwrap();
        buffer.render(out, device_queued_frames, out_latency_ms);
        if self.meter.is_enabled() {
            let (squares, peak) =
                out.iter().fold((0.0, 0.0_f32), |(sum, peak), &sample| (sum + sample * sample, peak.max(sample.abs())));
            let scale = |amplitude: f32| ((20.0 * amplitude.log10() + 48.0) / 42.0).clamp(0.0, 1.0);
            self.meter.offer(MicLevel {
                rms: scale((squares / out.len() as f32).sqrt()),
                peak: scale(peak),
                hot: buffer.stats.limiting,
            });
        }
    }

    pub fn stats(&self) -> AudioStats {
        let buffer = self.buffer.lock().unwrap();
        AudioStats { silent_for_ms: buffer.silent_frames * 1000 / u64::from(RATE), ..buffer.stats.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const BLOCK: usize = 240;

    fn pcm(n: usize, mut channel_pair: impl FnMut(usize) -> (i16, i16)) -> Vec<u8> {
        (0..n)
            .flat_map(|i| {
                let (l, r) = channel_pair(i);
                let [a, b] = l.to_le_bytes();
                let [c, d] = r.to_le_bytes();
                [a, b, c, d]
            })
            .collect()
    }

    fn tone(i: usize, hz: f64, delay_s: f64, amplitude: f64) -> i16 {
        ((TAU * hz * (i as f64 / f64::from(RATE) - delay_s)).sin() * amplitude * 32768.0).round() as i16
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn gain_curve() {
        assert_eq!(gain_db(0), f32::NEG_INFINITY);
        assert!((gain_db(50) - -12.0412).abs() < 0.0001);
        assert_eq!(gain_db(100), 0.0);
        assert_eq!(gain_db(200), 18.0);
    }

    #[test]
    fn downmix_avoids_comb_filtering() {
        let n = 4800;
        for (delay, right_amp, expected_amp) in [(0.0003, 0.4, 0.4), (0.0, 0.4, 0.4), (0.0, 0.2, 0.3)] {
            let bus = AudioBus::new(MeterSlot::new());
            bus.push_stereo_s16(&pcm(n, |i| (tone(i, 1670.0, 0.0, 0.4), tone(i, 1670.0, delay, right_amp))), 0);
            let mut out = vec![0.0; n - 3];
            bus.pull_mono_f32(&mut out, 0, 0.0);
            let relative_db = 20.0 * (rms(&out[FADE..]) * 2_f32.sqrt() / expected_amp).log10();
            assert!(relative_db.abs() < 1.0, "relative level {relative_db} dB");
        }

        let bus = AudioBus::new(MeterSlot::new());
        bus.push_stereo_s16(&pcm(BASE_FILL, |_| (4096, -1024)), 0);
        let mut out = [0.0; BLOCK];
        bus.pull_mono_f32(&mut out, 0, 0.0);
        let challenger = pcm(BLOCK, |_| (4096, -16384));
        let mut rendered = Vec::new();
        for _ in 0..120 {
            bus.push_stereo_s16(&challenger, 0);
            bus.pull_mono_f32(&mut out, 0, 0.0);
            rendered.extend(out);
        }
        let stable = BASE_FILL - BLOCK + RATE as usize / 2;
        assert!(rendered[..stable - 1].iter().all(|v| (*v - 0.125).abs() < 0.0001));
        assert!(rendered[stable + GAIN_RAMP + 1..].iter().all(|v| (*v + 0.5).abs() < 0.0001));
        assert!(rendered.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.002));
    }

    // Smoothly vary transport latency by +/-20 ms independently of the capture clock.
    // Knots 60 ms apart preserve FIFO ordering, even at opposite extremes.
    fn arrival(packet: usize, ppm: f64) -> f64 {
        let jitter = |k: usize| {
            if k == 0 {
                return 0.0;
            }
            let z = (k as u32).wrapping_mul(2_654_435_761);
            let z = (z ^ (z >> 16)).wrapping_mul(2_246_822_519);
            (f64::from(z ^ (z >> 13)) / 4294967296.0 * 2.0 - 1.0) * 960.0
        };
        let knot = packet / 12;
        let frac = (packet % 12) as f64 / 12.0;
        (packet * BLOCK) as f64 / (1.0 + ppm * 1e-6) + 960.0 + (1.0 - frac) * jitter(knot) + frac * jitter(knot + 1)
    }

    #[derive(Default)]
    struct Waveform {
        previous: [f32; 2],
        curvature: f32,
        max: f32,
    }

    impl Waveform {
        fn observe(&mut self, out: &[f32]) {
            for &sample in out {
                self.curvature = self.curvature.max((sample - 2.0 * self.previous[1] + self.previous[0]).abs());
                self.previous = [self.previous[1], sample];
                self.max = self.max.max(sample.abs());
            }
        }
    }

    #[test]
    fn drift_pi_resampler_10min_simulation() {
        let packet = pcm(BLOCK, |i| {
            let s = tone(i, 1000.0, 0.0, 0.4);
            (s, s)
        });
        let mut out = [0.0; BLOCK];
        let callbacks = 600 * RATE as usize / BLOCK;
        for ppm in [-100.0, 100.0] {
            let bus = AudioBus::new(MeterSlot::new());
            let mut wave = Waveform::default();
            let mut next = 0;
            let mut occupancy = 0;
            let mut settled_ratio_error = 0.0_f32;
            for i in 0..callbacks {
                while arrival(next, ppm) <= (i * BLOCK) as f64 {
                    bus.push_stereo_s16(&packet, (next * 5000) as u64);
                    next += 1;
                }
                // Independent observation of real occupancy, averaged over seconds 16..19.
                if (3200..3800).contains(&i) {
                    occupancy += bus.buffer.lock().unwrap().mono.len() + BLOCK;
                }
                bus.pull_mono_f32(&mut out, BLOCK as u32, 0.0);
                wave.observe(&out);
                let stats = bus.stats();
                if i >= 3800 {
                    assert!((stats.fill_ms - 40.0).abs() <= 5.0, "drift {ppm}, callback {i}, {stats:?}");
                }
                if i >= callbacks - 12000 {
                    settled_ratio_error = settled_ratio_error.max((stats.ratio_ppm - ppm as f32).abs());
                }
            }
            let mean_fill_ms = occupancy as f64 / 600.0 / FRAMES_PER_MS;
            assert!((mean_fill_ms - 40.0).abs() <= 5.0, "drift {ppm}, measured {mean_fill_ms} ms");
            let stats = bus.stats();
            assert_eq!((stats.underruns, stats.overflows), (0, 0));
            eprintln!(
                "{ppm:+} ppm: {mean_fill_ms:.2} ms mean fill at 16..19 s, {settled_ratio_error:.2} ppm worst final-minute ratio error"
            );
            assert!(settled_ratio_error < 10.0, "drift {ppm}, max final-minute error {settled_ratio_error} ppm");
            // A 0.4-amplitude 1 kHz sine has a max second difference of 0.00685.
            assert!(wave.curvature < 0.008 && wave.max > 0.39, "curvature {}, peak {}", wave.curvature, wave.max);
        }
    }

    #[test]
    fn soft_limiter_bounds_and_hot_flag() {
        let meter = MeterSlot::new();
        meter.set_enabled(true);
        let bus = AudioBus::new(meter.clone());
        let tone_packet = pcm(BLOCK, |i| {
            let s = tone(i, 1000.0, 0.0, 0.5);
            (s, s)
        });
        bus.push_stereo_s16(&tone_packet.repeat(8), 0);
        let mut out = [0.0; BLOCK];
        bus.set_gain(200);
        for _ in 0..80 {
            bus.pull_mono_f32(&mut out, 0, 0.0);
            assert!(out.iter().all(|s| s.abs() <= 0.99));
            bus.push_stereo_s16(&tone_packet, 0);
        }
        assert!(rms(&out) > 0.5);
        assert!(bus.stats().limiting && meter.take(Duration::ZERO).unwrap().hot);
        bus.set_gain(0);
        for _ in 0..200 {
            bus.pull_mono_f32(&mut out, 0, 0.0);
            bus.push_stereo_s16(&tone_packet, 0);
        }
        assert_eq!(out, [0.0; BLOCK]);
        assert_eq!(meter.take(Duration::ZERO), Some(MicLevel::default()));
    }

    #[test]
    fn av_sync_slew_is_click_free() {
        let bus = AudioBus::new(MeterSlot::new());
        let packet = pcm(BLOCK, |i| {
            let s = tone(i, 1000.0, 0.0, 0.4);
            (s, s)
        });
        bus.set_video_latency_ms(0.0);
        bus.push_stereo_s16(&packet.repeat(7), 0);
        let mut out = [0.0; BLOCK];
        let mut wave = Waveform::default();
        for i in 0..60000 {
            if i == 200 {
                bus.set_video_latency_ms(120.0);
            }
            bus.push_stereo_s16(&packet, 0);
            bus.pull_mono_f32(&mut out, 0, 20.0);
            if [199, 2199, 12199].contains(&i) {
                let elapsed = (i as f64 + 1.0) * 0.005 - 1.0;
                let expected_extra = (2.0 * elapsed).clamp(0.0, 100.0);
                assert!((bus.buffer.lock().unwrap().clock.extra_ms - expected_extra).abs() < 0.01);
            }
            assert!(bus.stats().ratio_ppm.abs() <= 500.0);
            wave.observe(&out);
        }
        let stats = bus.stats();
        assert_eq!((stats.underruns, stats.overflows), (0, 0));
        assert!((stats.fill_ms - 140.0).abs() < 5.0, "{stats:?}");
        let actual_ms = (bus.buffer.lock().unwrap().mono.len() + BLOCK) as f64 / FRAMES_PER_MS;
        assert!((actual_ms - 140.0).abs() < 5.0, "queued {actual_ms} ms, {stats:?}");
        assert!(wave.curvature < 0.008 && wave.max > 0.39);
    }

    #[test]
    fn silence_detector_tracks_phone_call_busy() {
        let bus = AudioBus::new(MeterSlot::new());
        bus.set_gain(0);
        bus.push_stereo_s16(&pcm(BASE_FILL - BLOCK, |_| (0, 0)), 0);
        let mut out = [0.0; BLOCK];
        for _ in 0..720 {
            bus.push_stereo_s16(&[0; BLOCK * 4], 0);
            bus.pull_mono_f32(&mut out, 0, 0.0);
        }
        assert!(bus.stats().silent_for_ms >= 3500);
        bus.push_stereo_s16(&pcm(BLOCK, |_| (0, 2)), 0);
        assert_eq!(bus.stats().silent_for_ms, 0);
        bus.push_stereo_s16(&[0; BLOCK * 4], 0);
        for _ in 0..20 {
            bus.pull_mono_f32(&mut out, 0, 0.0);
        }
        assert_eq!(bus.stats().underruns, 1);
        assert_eq!(bus.stats().silent_for_ms, 0);
    }

    #[test]
    fn meter_zero_overhead_when_disabled() {
        let meter = MeterSlot::new();
        let bus = AudioBus::new(meter.clone());
        let packet = pcm(BASE_FILL, |_| (4096, 4096));
        bus.push_stereo_s16(&packet, 0);
        let mut out = [0.0; BLOCK];
        bus.pull_mono_f32(&mut out, 0, 0.0);
        meter.offer(MicLevel::default());
        assert_eq!(meter.take(Duration::ZERO), None);
        meter.set_enabled(true);
        bus.pull_mono_f32(&mut out, 0, 0.0);
        let level = meter.take(Duration::ZERO).unwrap();
        // 1/8 FS is -18.062 dBFS, or 0.713 on the UI's -48..-6 dBFS scale.
        assert!((level.peak - 0.7128).abs() < 0.001 && (level.rms - 0.7128).abs() < 0.001);
        assert!(!level.hot);
        bus.pull_mono_f32(&mut out, 0, 0.0);
        meter.set_enabled(false);
        meter.set_enabled(true);
        assert_eq!(meter.take(Duration::ZERO), None);
    }

    #[test]
    fn overflow_and_reconnect_preserve_continuity_and_configured_gain() {
        let meter = MeterSlot::new();
        meter.set_enabled(true);
        let bus = AudioBus::new(meter.clone());
        bus.set_gain(50);
        bus.push_stereo_s16(&pcm(BASE_FILL, |_| (16384, 16384)), 0);
        let mut out = [0.0; GAIN_RAMP];
        bus.pull_mono_f32(&mut out, 0, 0.0);
        assert!((out[GAIN_RAMP - 1] - 0.125).abs() < 1e-6);
        bus.push_stereo_s16(&pcm(48000, |_| (-16384, -16384)), 0);
        bus.pull_mono_f32(&mut out, 0, 0.0);
        assert_eq!(bus.stats().overflows, 1);
        assert!(out[0] > 0.12 && (out[FADE] + 0.125).abs() < 1e-6);
        assert!(out.windows(2).all(|w| (w[1] - w[0]).abs() < 0.002));
        bus.mark_gap();
        assert_eq!(bus.stats(), AudioStats::default());
        assert_eq!(meter.take(Duration::ZERO), None);
        bus.pull_mono_f32(&mut out, 0, 0.0);
        assert!(out[0] < -0.12 && out[FADE..].iter().all(|s| *s == 0.0));
        bus.push_stereo_s16(&pcm(BASE_FILL, |_| (16384, 16384)), 0);
        bus.pull_mono_f32(&mut out, 0, 0.0);
        assert!(out[0] < 0.001 && (out[FADE] - 0.125).abs() < 1e-6);
    }
}
