//! Small JPEG preview of the camera picture for the app window, at most 40 fps (a 30 fps
//! stream shows every frame) and only while the window is visible. The pipeline offers the
//! virtual camera frame or a smaller uncropped view during crop editing. The preview thread
//! scales the frame to the window's width and encodes the JPEG.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use fast_image_resize::images::{TypedImage, TypedImageRef};
use fast_image_resize::pixels::U8x3;
use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};

const INTERVAL: Duration = Duration::from_millis(25);
/// Widest preview sent, whatever the window asks for.
pub const MAX_WIDTH: u32 = 960;
const MIN_WIDTH: u32 = 160;

/// Fits the output shape into a square of side `MAX_WIDTH` for the crop editor.
pub fn preview_size(vw: u32, vh: u32) -> (u32, u32) {
    let longest = vw.max(vh);
    if longest <= MAX_WIDTH {
        return (vw, vh);
    }
    let scale = |side| (u64::from(side) * u64::from(MAX_WIDTH) / u64::from(longest)) as u32;
    (scale(vw), scale(vh))
}

#[derive(Default)]
pub struct PreviewSlot {
    enabled: AtomicBool,
    uncropped: AtomicBool,
    /// Width the window shows the picture at, in physical pixels; 0 = `MAX_WIDTH`.
    width: AtomicU32,
    /// Bumped whenever the displayed preview is cleared, so frames already taken for encoding
    /// are dropped before they can reach the window.
    generation: AtomicU64,
    inner: Mutex<Slot>,
    ready: Condvar,
}

#[derive(Default)]
struct Slot {
    frame: Vec<u8>,
    width: u32,
    height: u32,
    fresh: bool,
    release: bool,
    last: Option<Instant>,
}

impl PreviewSlot {
    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn release(&self) {
        let mut s = self.inner.lock().unwrap();
        self.set_enabled(false);
        self.generation.fetch_add(1, Ordering::AcqRel);
        s.frame = Vec::new();
        s.fresh = false;
        s.release = true;
        s.last = None;
        self.ready.notify_one();
    }

    /// Drops any pending frame and invalidates frames already taken for encoding.
    /// Returns the new monotonic generation.
    pub fn clear(&self) -> u64 {
        let mut s = self.inner.lock().unwrap();
        let generation = self.generation.fetch_add(1, Ordering::AcqRel) + 1;
        s.fresh = false;
        s.last = None;
        generation
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn set_uncropped(&self, on: bool) {
        self.uncropped.store(on, Ordering::Relaxed);
    }

    pub fn wants_uncropped(&self) -> bool {
        self.is_enabled() && self.uncropped.load(Ordering::Relaxed)
    }

    pub fn set_width(&self, width: u32) {
        self.width.store(width.clamp(MIN_WIDTH, MAX_WIDTH), Ordering::Relaxed);
    }

    /// How wide the JPEG should be.
    pub fn width(&self) -> u32 {
        match self.width.load(Ordering::Relaxed) {
            0 => MAX_WIDTH,
            w => w,
        }
    }

    /// Called by the pipeline for every frame; copies at most 40 of them per second.
    pub fn offer(&self, bgr: &[u8], width: u32, height: u32) {
        let mut s = self.inner.lock().unwrap();
        if !self.is_enabled() || s.last.is_some_and(|t| t.elapsed() < INTERVAL) {
            return;
        }
        s.frame.clear();
        s.frame.extend_from_slice(bgr);
        (s.width, s.height, s.fresh, s.last) = (width, height, true, Some(Instant::now()));
        self.ready.notify_one();
    }

    /// Waits for a frame or release. Releases the consumer's buffers before swapping in a
    /// frame that arrived after a reopen.
    pub fn take(&self, buf: &mut Vec<u8>, release_encoder: impl FnOnce()) -> Option<(u32, u32, u64)> {
        let guard = self.inner.lock().unwrap();
        let mut s = self.ready.wait_while(guard, |s| !s.fresh && !s.release).unwrap();
        if std::mem::take(&mut s.release) {
            *buf = Vec::new();
            release_encoder();
        }
        if !s.fresh {
            return None;
        }
        s.fresh = false;
        std::mem::swap(buf, &mut s.frame);
        Some((s.width, s.height, self.generation.load(Ordering::Acquire)))
    }
}

pub struct PreviewEncoder {
    max_width: u32,
    resizer: Resizer,
    scaled: Vec<u8>,
}

impl PreviewEncoder {
    pub fn new(max_width: u32) -> Self {
        Self { max_width, resizer: Resizer::new(), scaled: Vec::new() }
    }

    pub fn set_max_width(&mut self, max_width: u32) {
        self.max_width = max_width;
    }

    pub fn release(&mut self) {
        self.scaled = Vec::new();
        self.resizer.reset_internal_buffers();
    }

    /// Scales a BGR frame down to `max_width` (keeping the aspect ratio) and encodes it as JPEG.
    pub fn encode(&mut self, bgr: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
        let (w, h) = if width > self.max_width {
            (self.max_width, (height as u64 * self.max_width as u64 / width as u64).max(1) as u32)
        } else {
            (width, height)
        };
        let pixels: &[u8] = if (w, h) == (width, height) {
            bgr
        } else {
            self.scaled.resize(w as usize * h as usize * 3, 0);
            let src = TypedImageRef::<U8x3>::from_buffer(width, height, bgr).map_err(|e| e.to_string())?;
            let mut dst = TypedImage::<U8x3>::from_buffer(w, h, &mut self.scaled).map_err(|e| e.to_string())?;
            let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear));
            self.resizer.resize_typed(&src, &mut dst, &options).map_err(|e| e.to_string())?;
            &self.scaled
        };
        let mut jpeg = Vec::with_capacity(64 * 1024);
        jpeg_encoder::Encoder::new(&mut jpeg, 75)
            .encode(pixels, w as u16, h as u16, jpeg_encoder::ColorType::Bgr)
            .map_err(|e| e.to_string())?;
        Ok(jpeg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{OUTPUT_ASPECTS, TIERS};

    #[test]
    fn preview_sizes_keep_the_camera_aspect_with_even_dimensions() {
        for tier in TIERS {
            for aspect in OUTPUT_ASPECTS {
                let (vw, vh) = aspect.vcam_size(tier);
                let (w, h) = preview_size(vw, vh);
                assert_eq!(w * vh, h * vw);
                assert_eq!(w.max(h), vw.max(vh).min(960));
                assert_eq!((w % 2, h % 2), (0, 0));
            }
        }
    }

    #[test]
    fn editing_only_requests_uncropped_frames_while_preview_is_enabled() {
        let slot = PreviewSlot::default();
        slot.set_uncropped(true);
        assert!(!slot.wants_uncropped());
        slot.set_enabled(true);
        assert!(slot.wants_uncropped());
        slot.set_uncropped(false);
        assert!(!slot.wants_uncropped());
    }

    #[test]
    fn slot_passes_frames_only_when_enabled_and_throttles() {
        let slot = PreviewSlot::default();
        let mut buf = Vec::new();
        slot.offer(&[1; 12], 2, 2);
        assert!(!slot.inner.lock().unwrap().fresh);

        slot.set_enabled(true);
        slot.offer(&[1; 12], 2, 2);
        slot.offer(&[2; 12], 2, 2); // too soon, dropped
        assert_eq!(slot.take(&mut buf, || panic!("unexpected release")), Some((2, 2, 0)));
        assert_eq!(buf, [1; 12]);
        assert!(!slot.inner.lock().unwrap().fresh);
    }

    #[test]
    fn release_frees_the_pending_frame_and_consumer_buffers() {
        let slot = PreviewSlot::default();
        slot.set_enabled(true);
        slot.offer(&[1; 12], 2, 2);
        slot.release();
        assert!(!slot.is_enabled());
        {
            let state = slot.inner.lock().unwrap();
            assert_eq!(state.frame.capacity(), 0);
            assert!(!state.fresh);
        }
        let mut buf = vec![2; 12];
        let mut released = false;
        assert_eq!(slot.take(&mut buf, || released = true), None);
        assert!(released);
        assert_eq!(buf.capacity(), 0);
    }

    #[test]
    fn offer_rechecks_enabled_after_release() {
        let slot = PreviewSlot::default();
        slot.set_enabled(true);
        let observed_enabled = std::sync::Barrier::new(2);
        let release_done = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let enabled = slot.is_enabled();
                observed_enabled.wait();
                release_done.wait();
                assert!(enabled);
                slot.offer(&[1; 12], 2, 2);
            });
            observed_enabled.wait();
            slot.release();
            release_done.wait();
        });
        let state = slot.inner.lock().unwrap();
        assert!(!state.fresh);
        assert_eq!(state.frame.capacity(), 0);
    }

    #[test]
    fn reopening_before_consumer_wakes_keeps_the_new_frame() {
        let slot = PreviewSlot::default();
        slot.set_enabled(true);
        slot.offer(&[1; 12], 2, 2);
        slot.release();
        slot.set_enabled(true);
        slot.offer(&[3; 18], 3, 2);
        let mut buf = vec![2; 12];
        let mut released = false;
        assert_eq!(slot.take(&mut buf, || released = true), Some((3, 2, 1)));
        assert!(released);
        assert_eq!(buf, [3; 18]);
        assert_eq!(slot.inner.lock().unwrap().frame.capacity(), 0);
    }

    #[test]
    fn clear_drops_pending_frame_and_invalidates_taken_generation() {
        let slot = PreviewSlot::default();
        slot.set_enabled(true);
        slot.offer(&[1; 12], 2, 2);
        let gen_after_clear = slot.clear();
        {
            let state = slot.inner.lock().unwrap();
            assert!(!state.fresh);
            assert!(state.last.is_none());
        }
        assert_eq!(gen_after_clear, 1);
        assert_eq!(slot.generation(), gen_after_clear);

        // Next offer succeeds right away (throttle reset) and carries the current generation.
        slot.offer(&[2; 12], 2, 2);
        let mut buf = Vec::new();
        assert_eq!(slot.take(&mut buf, || panic!("unexpected release")), Some((2, 2, gen_after_clear)));
        assert_eq!(buf, [2; 12]);
        assert_eq!(slot.generation(), gen_after_clear);

        // Clearing while the taken frame is being encoded invalidates its generation.
        let next_gen = slot.clear();
        assert_eq!(next_gen, gen_after_clear + 1);
        assert_eq!(slot.generation(), next_gen);
    }

    #[test]
    fn encodes_a_scaled_jpeg() {
        let bgr = vec![128u8; 1920 * 1080 * 3];
        let mut encoder = PreviewEncoder::new(640);
        let jpeg = encoder.encode(&bgr, 1920, 1080).unwrap();
        assert_eq!(&jpeg[..2], [0xFF, 0xD8]);
        // SOF0 carries height then width.
        let sof = jpeg.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
        let h = u16::from_be_bytes([jpeg[sof + 5], jpeg[sof + 6]]);
        let w = u16::from_be_bytes([jpeg[sof + 7], jpeg[sof + 8]]);
        assert_eq!((w, h), (640, 360));
        assert!(encoder.scaled.capacity() > 0);
        assert!(encoder.resizer.size_of_internal_buffers() > 0);
        encoder.release();
        assert_eq!(encoder.scaled.capacity(), 0);
        assert_eq!(encoder.resizer.size_of_internal_buffers(), 0);
    }

    #[test]
    fn width_is_clamped() {
        let slot = PreviewSlot::default();
        assert_eq!(slot.width(), MAX_WIDTH);
        slot.set_width(5000);
        assert_eq!(slot.width(), MAX_WIDTH);
        slot.set_width(10);
        assert_eq!(slot.width(), MIN_WIDTH);
        slot.set_width(620);
        assert_eq!(slot.width(), 620);
    }

    /// `cargo test --release encode_speed -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn encode_speed() {
        // Something like a real picture: smooth gradients with a little noise.
        let bgr: Vec<u8> = (0..1920 * 1080 * 3).map(|i: usize| ((i / 3 % 1920 / 8 + i / 5760 / 6) as u8).wrapping_add((i * 7919 % 13) as u8)).collect();
        for width in [960, 640] {
            let mut enc = PreviewEncoder::new(width);
            let t = std::time::Instant::now();
            let mut size = 0;
            for _ in 0..20 {
                size = enc.encode(&bgr, 1920, 1080).unwrap().len();
            }
            println!("preview {width} wide: {:.2} ms per frame, {} KB", t.elapsed().as_secs_f64() * 1000.0 / 20.0, size / 1024);
        }
    }
}
