//! Decoded NV12 picture → BGR frame of the virtual camera: color conversion, scaling to fit
//! with black bars, optional picture adjustments, rotation and mirroring.

use fast_image_resize::images::{TypedImage, TypedImageRef};
use fast_image_resize::pixels::{U8, U8x2};
use fast_image_resize::{FilterType, PixelTrait, ResizeAlg, ResizeOptions, Resizer};
use yuvutils_rs::{YuvBiPlanarImage, YuvConversionMode, YuvRange, YuvStandardMatrix};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PixelFormat {
    Bgr24,
    Nv12,
}

impl PixelFormat {
    pub const fn frame_len(self, w: u32, h: u32) -> usize {
        match self {
            Self::Bgr24 => (w as usize) * (h as usize) * 3,
            Self::Nv12 => (w as usize) * (h as usize) * 3 / 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FrameShape {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
}

pub const NV12_BLACK: (u8, u8) = (16, 128);
pub const NV12_SLATE_Y: u8 = 52;
pub const NV12_GLYPH_Y: u8 = 112;

pub fn black_frame(shape: FrameShape) -> Vec<u8> {
    let mut frame = vec![0; shape.format.frame_len(shape.width, shape.height)];
    fill_black(&mut frame, shape.format);
    frame
}

fn fill_black(frame: &mut [u8], format: PixelFormat) {
    match format {
        PixelFormat::Bgr24 => frame.fill(0),
        PixelFormat::Nv12 => {
            let (y, uv) = frame.split_at_mut(frame.len() / 3 * 2);
            y.fill(NV12_BLACK.0);
            uv.fill(NV12_BLACK.1);
        }
    }
}

/// How the YUV values are to be read. Phones (OnePlus 11R included) send full-range BT.601,
/// which is also the fallback when the decoder does not report it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorInfo {
    pub full_range: bool,
    pub bt709: bool,
}

impl Default for ColorInfo {
    fn default() -> Self {
        Self { full_range: true, bt709: false }
    }
}

/// Simple picture adjustments, each from -100 to 100. All zero leaves the picture untouched
/// and costs nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ColorAdjust {
    /// Lifts or deepens the mid tones; black stays black and white stays white.
    #[serde(deserialize_with = "lenient_percent")]
    pub brightness: i8,
    #[serde(deserialize_with = "lenient_percent")]
    pub contrast: i8,
    /// -100 is black and white.
    #[serde(deserialize_with = "lenient_percent")]
    pub saturation: i8,
    /// Positive is warmer (towards orange), negative cooler (towards blue).
    #[serde(deserialize_with = "lenient_percent")]
    pub warmth: i8,
}

/// Any number (or null) reads as a value from -100 to 100, so one odd value in settings.json
/// does not throw all the other settings away.
fn lenient_percent<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i8, D::Error> {
    let v: Option<f64> = serde::Deserialize::deserialize(d)?;
    Ok(v.filter(|v| v.is_finite()).map_or(0, |v| v.round().clamp(-100.0, 100.0) as i8))
}

impl ColorAdjust {
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    pub fn clamped(self) -> Self {
        let c = |v: i8| v.clamp(-100, 100);
        Self { brightness: c(self.brightness), contrast: c(self.contrast), saturation: c(self.saturation), warmth: c(self.warmth) }
    }

    /// Four bytes in one word, for handing to the pipeline thread without a lock.
    pub fn to_bits(self) -> u32 {
        u32::from_le_bytes([self.brightness as u8, self.contrast as u8, self.saturation as u8, self.warmth as u8])
    }

    pub fn from_bits(bits: u32) -> Self {
        let [b, c, s, w] = bits.to_le_bytes().map(|v| v as i8);
        Self { brightness: b, contrast: c, saturation: s, warmth: w }
    }
}

/// How much of the picture to cut off on each side, as it is shown (after rotation and
/// mirroring), like OBS's crop filter. What is left is scaled to fill the frame with its own
/// aspect ratio. Kept in hundredths of a percent, so a rectangle drawn on the preview can match
/// the frame's aspect ratio closely; settings.json has plain percents (`12.5`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Crop {
    #[serde(serialize_with = "percent_out", deserialize_with = "lenient_crop")]
    pub left: u16,
    #[serde(serialize_with = "percent_out", deserialize_with = "lenient_crop")]
    pub right: u16,
    #[serde(serialize_with = "percent_out", deserialize_with = "lenient_crop")]
    pub top: u16,
    #[serde(serialize_with = "percent_out", deserialize_with = "lenient_crop")]
    pub bottom: u16,
}

/// Opposite sides together cut off at most this much (90%): a tenth of the picture stays.
pub const MAX_CROP: u16 = 9000;

fn lenient_crop<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let v: Option<f64> = serde::Deserialize::deserialize(d)?;
    Ok(v.filter(|v| v.is_finite()).map_or(0, |v| (v * 100.0).round().clamp(0.0, MAX_CROP as f64) as u16))
}

fn percent_out<S: serde::Serializer>(v: &u16, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64(*v as f64 / 100.0)
}

/// Whether a `w`x`h` rectangle is within 1% of the `out_w`x`out_h` aspect ratio: then it is
/// stretched to fill the frame rather than leaving bars a few pixels wide.
fn fills(w: u32, h: u32, out_w: u32, out_h: u32) -> bool {
    let (a, b) = (w as u64 * out_h as u64, h as u64 * out_w as u64);
    a.abs_diff(b) * 100 <= a.max(b)
}

impl Crop {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// From percents, e.g. `Crop::percent(12.5, 12.5, 0.0, 10.0)`.
    pub fn percent(left: f64, right: f64, top: f64, bottom: f64) -> Self {
        let c = |v: f64| (v * 100.0).round().clamp(0.0, MAX_CROP as f64) as u16;
        Self { left: c(left), right: c(right), top: c(top), bottom: c(bottom) }
    }

    /// Each side within 0..=90% and opposite sides together at most 90% (the second one gives).
    pub fn clamped(self) -> Self {
        let pair = |a: u16, b: u16| {
            let a = a.min(MAX_CROP);
            (a, b.min(MAX_CROP - a))
        };
        let (left, right) = pair(self.left, self.right);
        let (top, bottom) = pair(self.top, self.bottom);
        Self { left, right, top, bottom }
    }

    /// One word, for handing to the pipeline thread without a lock.
    pub fn to_bits(self) -> u64 {
        [self.left, self.right, self.top, self.bottom].iter().rev().fold(0, |bits, &v| bits << 16 | v as u64)
    }

    pub fn from_bits(bits: u64) -> Self {
        let side = |i: u32| (bits >> (16 * i)) as u16;
        Self { left: side(0), right: side(1), top: side(2), bottom: side(3) }
    }

    /// The same cut in the coordinates of the decoded picture, before it is turned clockwise
    /// by `rotation` and then mirrored.
    pub(crate) fn in_source(self, rotation: u16, mirror: bool) -> Self {
        let Self { left, right, top, bottom } = if mirror { Self { left: self.right, right: self.left, ..self } } else { self };
        match rotation {
            // Turned clockwise, the source's left edge ends up on top, its top on the right...
            90 => Self { left: top, top: right, right: bottom, bottom: left },
            180 => Self { left: right, right: left, top: bottom, bottom: top },
            270 => Self { left: bottom, top: left, right: top, bottom: right },
            _ => Self { left, right, top, bottom },
        }
    }

    /// The source crop mapped to the displayed picture, after rotation and mirroring.
    pub fn from_source(src: Crop, rotation: u16, mirror: bool) -> Self {
        let inverse = match rotation {
            90 => 270,
            270 => 90,
            _ => rotation,
        };
        src.in_source(inverse, false).in_source(0, mirror)
    }

    /// Reshapes a crop around its center, keeping its area when the picture bounds allow it.
    pub fn fit_to_aspect(self, picture_shown: (u32, u32), frame: (u32, u32)) -> Self {
        if self.is_none() || picture_shown.0 == 0 || picture_shown.1 == 0 || frame.0 == 0 || frame.1 == 0 {
            return self;
        }
        let (pw, ph) = (f64::from(picture_shown.0), f64::from(picture_shown.1));
        let x0 = pw * f64::from(self.left) / 10_000.0;
        let y0 = ph * f64::from(self.top) / 10_000.0;
        let w = pw - x0 - pw * f64::from(self.right) / 10_000.0;
        let h = ph - y0 - ph * f64::from(self.bottom) / 10_000.0;
        let aspect = f64::from(frame.0) / f64::from(frame.1);
        let nw = (w * h * aspect).sqrt();
        let nh = nw / aspect;
        let grow = 1.0_f64.max(0.1 * pw / nw).max(0.1 * ph / nh);
        let (nw, nh) = (nw * grow, nh * grow);
        let shrink = 1.0_f64.min(pw / nw).min(ph / nh);
        let (nw, nh) = ((nw * shrink).min(pw), (nh * shrink).min(ph));
        let x = (x0 + (w - nw) / 2.0).clamp(0.0, pw - nw);
        let y = (y0 + (h - nh) / 2.0).clamp(0.0, ph - nh);
        Self::percent(x / pw * 100.0, (pw - x - nw) / pw * 100.0, y / ph * 100.0, (ph - y - nh) / ph * 100.0)
            .clamped()
    }

    pub fn fills_frame(self, picture_shown: (u32, u32), frame: (u32, u32)) -> bool {
        let (_, _, w, h) = self.rect(picture_shown.0, picture_shown.1);
        fills(w, h, frame.0, frame.1)
    }

    /// The kept rectangle of a `w`x`h` NV12 picture: `(x, y, width, height)`, on even pixels
    /// so the half-resolution UV plane is cut at the same place.
    fn rect(self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        if self.is_none() {
            return (0, 0, w, h);
        }
        let span = |size: u32, start: u16, end: u16| {
            if start == 0 && end == 0 {
                return (0, size);
            }
            let from = (size as u64 * start as u64 / 10_000) as u32 & !1;
            let to = size - (size as u64 * end as u64 / 10_000) as u32;
            let len = (to.saturating_sub(from) & !1).max(2).min(size - from);
            (from, len)
        };
        let (x, cw) = span(w, self.left, self.right);
        let (y, ch) = span(h, self.top, self.bottom);
        (x, y, cw, ch)
    }
}

/// Lookup tables for `ColorAdjust`: one for Y (unless it stays as it is), one each for U and V.
struct ColorLuts {
    key: (ColorAdjust, bool),
    y: Option<[u8; 256]>,
    u: [u8; 256],
    v: [u8; 256],
    /// U and V stay as they are, so the UV plane can be used unchanged.
    chroma_neutral: bool,
}

impl ColorLuts {
    fn new(adjust: ColorAdjust, full_range: bool) -> Self {
        // Nominal black and white of Y, and the reach of U/V around 128.
        let (black, white, chroma) = if full_range { (0.0, 255.0, 127.5) } else { (16.0, 235.0, 112.0) };
        let gamma = 2f32.powf(-adjust.brightness as f32 / 100.0);
        let contrast = 2f32.powf(adjust.contrast as f32 / 100.0);
        let y = (adjust.brightness != 0 || adjust.contrast != 0).then(|| {
            std::array::from_fn(|i| {
                let t = ((i as f32 - black) / (white - black)).clamp(0.0, 1.0);
                let t = (t.powf(gamma) - 0.5) * contrast + 0.5;
                (black + t * (white - black)).round().clamp(0.0, 255.0) as u8
            })
        });
        let saturation = 1.0 + adjust.saturation as f32 / 100.0;
        // At 100 a fifth of the full chroma reach: clearly warm, not orange.
        let shift = adjust.warmth as f32 / 100.0 * 0.2 * chroma;
        let chroma_lut = |shift: f32| -> [u8; 256] {
            std::array::from_fn(|i| (128.0 + (i as f32 - 128.0) * saturation + shift).round().clamp(0.0, 255.0) as u8)
        };
        Self {
            key: (adjust, full_range),
            y,
            u: chroma_lut(-shift),
            v: chroma_lut(shift),
            chroma_neutral: adjust.saturation == 0 && adjust.warmth == 0,
        }
    }
}

/// `ColorLuts` for NV12 output, which is always limited range: full-range input is folded
/// into the tables (Y to 16..=235, U and V to 16..=240), so one lookup does both jobs.
struct Nv12Luts {
    key: (ColorAdjust, bool),
    y: [u8; 256],
    u: [u8; 256],
    v: [u8; 256],
}

impl Nv12Luts {
    fn new(adjust: ColorAdjust, full_range: bool) -> Self {
        let base = ColorLuts::new(adjust, full_range);
        let luma = |i: usize| {
            let y = base.y.map_or(i as u8, |lut| lut[i]);
            if full_range { (16.0 + f32::from(y) * 219.0 / 255.0).round() as u8 } else { y }
        };
        let chroma = |lut: &[u8; 256], i: usize| {
            if full_range { (128.0 + (f32::from(lut[i]) - 128.0) * 224.0 / 255.0).round() as u8 } else { lut[i] }
        };
        Self {
            key: (adjust, full_range),
            y: std::array::from_fn(luma),
            u: std::array::from_fn(|i| chroma(&base.u, i)),
            v: std::array::from_fn(|i| chroma(&base.v, i)),
        }
    }
}

/// A borrowed NV12 picture: Y plane, then interleaved UV at half resolution.
pub struct Nv12Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub y: &'a [u8],
    pub y_stride: u32,
    pub uv: &'a [u8],
    pub uv_stride: u32,
    pub color: ColorInfo,
    /// Already cropped and scaled as `FrameConverter::prescale` asked (done on the GPU).
    pub prescaled: bool,
}

/// Crop and scale a decoder can do before handing the picture over (the GPU decoder does it
/// with the video processor, so the CPU gets a picture it does not have to scale): the
/// rectangle `x, y, width, height` of the decoded picture, stretched to `out_width` x
/// `out_height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prescale {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub out_width: u32,
    pub out_height: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("color conversion: {0}")]
    Yuv(#[from] yuvutils_rs::YuvError),
    #[error("scaling: {0}")]
    Resize(String),
}

/// Where the picture lands inside the output frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub width: u32,
    pub height: u32,
    pub x: u32,
    pub y: u32,
}

/// Largest rectangle with the source aspect ratio that fits the output, centered.
pub fn fit(src_w: u32, src_h: u32, out_w: u32, out_h: u32) -> Placement {
    let (w, h) = if src_w as u64 * out_h as u64 > src_h as u64 * out_w as u64 {
        (out_w, ((src_h as u64 * out_w as u64 + src_w as u64 / 2) / src_w as u64) as u32)
    } else {
        (((src_w as u64 * out_h as u64 + src_h as u64 / 2) / src_h as u64) as u32, out_h)
    };
    let (w, h) = (w.clamp(1, out_w), h.clamp(1, out_h));
    Placement { width: w, height: h, x: (out_w - w) / 2, y: (out_h - h) / 2 }
}

pub(crate) fn shown_picture((w, h): (u32, u32), rotation: u16) -> (u32, u32) {
    if matches!(rotation, 90 | 270) { (h, w) } else { (w, h) }
}

/// The pause slate's background; matches the app's neutral stage color `#2a2a2a`.
const SLATE_BACKGROUND: u8 = 0x2A;
const SLATE_GLYPH: u8 = 0x70;

/// Fills a BGR24 frame with a calm neutral gray and a muted "camera off" glyph in the middle:
/// a camera body and lens struck through by a slash. No text and no branding, so any app can
/// show it as is. Every pixel stays gray (`B == G == R`).
pub(crate) fn paint_slate(out: &mut [u8], w: u32, h: u32) {
    type P = (f32, f32);
    let dot = |a: P, b: P| a.0 * b.0 + a.1 * b.1;
    let sub = |a: P, b: P| (a.0 - b.0, a.1 - b.1);
    let len = |a: P| a.0.hypot(a.1);
    let coverage = |signed_distance: f32| (0.5 - signed_distance).clamp(0.0, 1.0);

    out.fill(SLATE_BACKGROUND);
    let s = w.min(h) as f32 * 0.2;
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let reach = s * 0.8;
    let range = |center: f32, limit: u32| ((center - reach).floor().max(0.0) as u32)..(((center + reach).ceil() as u32).min(limit));

    // Rounded camera body, lens triangle pointing at it, slash through the middle.
    let (body_center, body_half, body_radius) = ((-0.15 * s, 0.0), (0.42 * s, 0.30 * s), 0.09 * s);
    let lens = [(0.31 * s, 0.0), (0.57 * s, -0.20 * s), (0.57 * s, 0.20 * s)];
    let lens_middle = ((lens[0].0 + lens[1].0 + lens[2].0) / 3.0, 0.0);
    let (slash_from, slash_to) = ((-0.5 * s, -0.5 * s), (0.5 * s, 0.5 * s));
    let slash_half = (0.04 * s).max(0.75);
    let gap_half = slash_half + (0.05 * s).max(1.0);

    for y in range(cy, h) {
        for x in range(cx, w) {
            let p = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let q = sub(p, body_center);
            let q = (q.0.abs() - body_half.0 + body_radius, q.1.abs() - body_half.1 + body_radius);
            let body = len((q.0.max(0.0), q.1.max(0.0))) + q.0.max(q.1).min(0.0) - body_radius;
            let lens_distance = (0..3)
                .map(|i| {
                    let (a, b) = (lens[i], lens[(i + 1) % 3]);
                    let edge = sub(b, a);
                    let normal = (edge.1 / len(edge), -edge.0 / len(edge));
                    let outward = if dot(normal, sub(lens_middle, a)) > 0.0 { -1.0 } else { 1.0 };
                    outward * dot(normal, sub(p, a))
                })
                .fold(f32::MIN, f32::max);

            let along = sub(slash_to, slash_from);
            let t = (dot(sub(p, slash_from), along) / dot(along, along)).clamp(0.0, 1.0);
            let slash = len(sub(p, (slash_from.0 + along.0 * t, slash_from.1 + along.1 * t)));

            let camera = coverage(body.min(lens_distance)) * (1.0 - coverage(slash - gap_half));
            let level = f32::from(SLATE_GLYPH - SLATE_BACKGROUND) * camera.max(coverage(slash - slash_half));
            let i = (y as usize * w as usize + x as usize) * 3;
            out[i..i + 3].fill(SLATE_BACKGROUND + level.round() as u8);
        }
    }
}

pub fn slate(shape: FrameShape) -> Vec<u8> {
    if shape.format == PixelFormat::Bgr24 {
        let mut out = vec![0; shape.format.frame_len(shape.width, shape.height)];
        paint_slate(&mut out, shape.width, shape.height);
        return out;
    }
    assert!(shape.width.is_multiple_of(2) && shape.height.is_multiple_of(2), "NV12 frames must have even dimensions");
    let mut bgr = vec![0; PixelFormat::Bgr24.frame_len(shape.width, shape.height)];
    paint_slate(&mut bgr, shape.width, shape.height);
    let y_len = shape.width as usize * shape.height as usize;
    let mut out = vec![0; PixelFormat::Nv12.frame_len(shape.width, shape.height)];
    for (i, pixel) in bgr.as_chunks::<3>().0.iter().enumerate() {
        let level = pixel[0].saturating_sub(SLATE_BACKGROUND);
        out[i] = NV12_SLATE_Y.saturating_add(((u16::from(level) * u16::from(NV12_GLYPH_Y - NV12_SLATE_Y)) / u16::from(SLATE_GLYPH - SLATE_BACKGROUND)) as u8);
    }
    out[y_len..].fill(128);
    out
}

pub struct FrameConverter {
    out_width: u32,
    out_height: u32,
    format: PixelFormat,
    mirror: bool,
    /// Clockwise degrees: 0, 90, 180 or 270.
    rotation: u16,
    placement: Option<Placement>,
    /// Whether `out` currently holds the neutral pause slate (cleared by `convert` and `dim`).
    holds_slate: bool,
    color: ColorAdjust,
    crop: Crop,
    luts: Option<ColorLuts>,
    nv12_luts: Option<Nv12Luts>,
    /// The output at preview size as BGR, for `render_preview`.
    preview_bgr: Vec<u8>,
    adjusted_y: Vec<u8>,
    adjusted_uv: Vec<u8>,
    src_bgr: Vec<u8>,
    scaled_y: Vec<u8>,
    scaled_uv: Vec<u8>,
    out: Vec<u8>,
    /// Tightly packed copies of padded planes (see `convert`).
    packed_y: Vec<u8>,
    packed_uv: Vec<u8>,
    rotated: Vec<[u8; 3]>,
    /// The NV12 planes turned (and mirrored) as shown, before converting.
    turned_y: Vec<u8>,
    turned_uv: Vec<[u8; 2]>,
    /// The last rows of a picture with bars at its sides (see `convert`).
    tail_bgr: Vec<u8>,
    resizer: Resizer,
}

impl FrameConverter {
    pub fn new(out_width: u32, out_height: u32) -> Self {
        Self::with_format(out_width, out_height, PixelFormat::Bgr24)
    }

    pub fn with_format(out_width: u32, out_height: u32, format: PixelFormat) -> Self {
        assert!(out_width > 0 && out_height > 0);
        if format == PixelFormat::Nv12 {
            assert!(out_width.is_multiple_of(2) && out_height.is_multiple_of(2), "NV12 frames must have even dimensions");
        }
        Self {
            out_width,
            out_height,
            format,
            mirror: false,
            rotation: 0,
            placement: None,
            holds_slate: false,
            color: ColorAdjust::default(),
            crop: Crop::default(),
            luts: None,
            nv12_luts: None,
            preview_bgr: Vec::new(),
            adjusted_y: Vec::new(),
            adjusted_uv: Vec::new(),
            src_bgr: Vec::new(),
            scaled_y: Vec::new(),
            scaled_uv: Vec::new(),
            out: black_frame(FrameShape { width: out_width, height: out_height, format }),
            packed_y: Vec::new(),
            packed_uv: Vec::new(),
            rotated: Vec::new(),
            turned_y: Vec::new(),
            turned_uv: Vec::new(),
            tail_bgr: Vec::new(),
            resizer: Resizer::new(),
        }
    }

    pub fn shape(&self) -> FrameShape {
        FrameShape { width: self.out_width, height: self.out_height, format: self.format }
    }

    pub fn set_output(&mut self, shape: FrameShape) {
        if shape.format == PixelFormat::Nv12 {
            assert!(shape.width.is_multiple_of(2) && shape.height.is_multiple_of(2), "NV12 frames must have even dimensions");
        }
        self.out_width = shape.width;
        self.out_height = shape.height;
        self.format = shape.format;
        self.out = black_frame(shape);
        self.placement = None;
        self.holds_slate = false;
    }

    pub fn set_mirror(&mut self, mirror: bool) {
        self.mirror = mirror;
    }

    /// Clockwise degrees; anything but 90, 180 or 270 means no rotation.
    pub fn set_rotation(&mut self, degrees: u16) {
        self.rotation = if matches!(degrees, 90 | 180 | 270) { degrees } else { 0 };
    }

    pub fn set_color(&mut self, adjust: ColorAdjust) {
        self.color = adjust.clamped();
    }

    /// Sides to cut off, in percent of the picture as shown.
    pub fn set_crop(&mut self, crop: Crop) {
        self.crop = crop.clamped();
    }

    pub(crate) fn has_crop(&self) -> bool {
        !self.crop.is_none()
    }

    /// Shares the picture adjustments with the uncropped preview converter.
    pub(crate) fn copy_adjustments_to(&self, preview: &mut Self) {
        preview.mirror = self.mirror;
        preview.rotation = self.rotation;
        preview.color = self.color;
    }

    /// Where a `w`x`h` picture (before turning) lands in the frame. A cropped one that is
    /// within 1% of the frame's aspect ratio fills it.
    fn place(&self, w: u32, h: u32, cropped: bool) -> Placement {
        let (w, h) = shown_picture((w, h), self.rotation);
        if cropped && fills(w, h, self.out_width, self.out_height) {
            return Placement { width: self.out_width, height: self.out_height, x: 0, y: 0 };
        }
        let mut placement = fit(w, h, self.out_width, self.out_height);
        if self.format == PixelFormat::Nv12 {
            // NV12 chroma comes in 2x2 blocks, so the picture sits on even pixels.
            placement.width = (placement.width & !1).max(2);
            placement.height = (placement.height & !1).max(2);
            placement.x = ((self.out_width - placement.width) / 2) & !1;
            placement.y = ((self.out_height - placement.height) / 2) & !1;
        }
        placement
    }

    /// What a decoder should do to a `width`x`height` picture before `convert`: crop it and
    /// scale it to the size it will have in the frame. Uncropped pictures use the GPU only
    /// when the placed picture is smaller than the source.
    pub fn prescale(&self, width: u32, height: u32) -> Option<Prescale> {
        let (x, y, w, h) = self.crop.in_source(self.rotation, self.mirror).rect(width, height);
        let cropped = (x, y, w, h) != (0, 0, width, height);
        let place = self.place(w, h, cropped);
        let (out_width, out_height) = shown_picture((place.width, place.height), self.rotation);
        if !cropped && u64::from(out_width) * u64::from(out_height) >= u64::from(w) * u64::from(h) {
            return None;
        }
        // NV12 comes in 2x2 blocks.
        if out_width % 2 != 0 || out_height % 2 != 0 {
            return None;
        }
        Some(Prescale { x, y, width: w, height: h, out_width, out_height })
    }

    /// The last output frame (black until the first `convert`).
    pub fn output(&self) -> &[u8] {
        &self.out
    }

    /// Scales the NV12 output down to `width`x`height` and converts only that small picture to
    /// BGR for the preview; read it with `preview_output`. Everything the camera shows (bars,
    /// slate, dimmed picture) is in it.
    pub(crate) fn render_preview(&mut self, width: u32, height: u32) -> Result<(), FrameError> {
        assert_eq!(self.format, PixelFormat::Nv12, "BGR output is its own preview");
        let r = &mut self.resizer;
        let y_len = self.out_width as usize * self.out_height as usize;
        let (y, uv) = self.out.split_at(y_len);
        resize_plane::<U8>(r, y, (self.out_width, self.out_height), (0, 0, self.out_width, self.out_height), &mut self.scaled_y, (width, height))?;
        let (cw, ch) = (self.out_width / 2, self.out_height / 2);
        resize_plane::<U8x2>(r, uv, (cw, ch), (0, 0, cw, ch), &mut self.scaled_uv, (width.div_ceil(2), height.div_ceil(2)))?;
        let image = YuvBiPlanarImage {
            y_plane: &self.scaled_y,
            y_stride: width,
            uv_plane: &self.scaled_uv,
            uv_stride: width.div_ceil(2) * 2,
            width,
            height,
        };
        self.preview_bgr.resize(width as usize * height as usize * 3, 0);
        yuvutils_rs::yuv_nv12_to_bgr(&image, &mut self.preview_bgr, width * 3, YuvRange::Limited, YuvStandardMatrix::Bt709, YuvConversionMode::Balanced)?;
        Ok(())
    }

    pub(crate) fn preview_output(&self) -> &[u8] {
        &self.preview_bgr
    }

    /// Whether `out` currently holds the neutral pause slate.
    pub(crate) fn holds_slate(&self) -> bool {
        self.holds_slate
    }

    /// Darkens the last output frame in place; shown while the phone is disconnected.
    pub fn dim(&mut self) -> &[u8] {
        self.holds_slate = false;
        if self.format == PixelFormat::Bgr24 {
            self.out.iter_mut().for_each(|p| *p /= 3);
        } else {
            let y_len = self.out_width as usize * self.out_height as usize;
            for y in &mut self.out[..y_len] {
                *y = 16 + y.saturating_sub(16) / 3;
            }
            for c in &mut self.out[y_len..] {
                *c = (128 + (i16::from(*c) - 128) / 3) as u8;
            }
        }
        &self.out
    }

    /// Paints the neutral pause slate over the output frame when it is not already there. The
    /// next `convert` repaints the bars, so no slate pixel survives around a resumed picture.
    pub fn show_slate(&mut self) -> &[u8] {
        if !self.holds_slate {
            self.out = slate(self.shape());
            self.placement = None;
            self.holds_slate = true;
        }
        &self.out
    }

    pub fn convert(&mut self, frame: &Nv12Frame) -> Result<&[u8], FrameError> {
        self.holds_slate = false;
        // The part of the picture that is kept; all of it unless cropped (or it already was).
        let (cx, cy, w, h) = if frame.prescaled {
            (0, 0, frame.width, frame.height)
        } else {
            self.crop.in_source(self.rotation, self.mirror).rect(frame.width, frame.height)
        };
        let cropped = (cx, cy, w, h) != (0, 0, frame.width, frame.height);

        let place = self.place(w, h, cropped);
        if self.placement != Some(place) {
            // Bars are only painted when the geometry changes; frames overwrite the picture area.
            fill_black(&mut self.out, self.format);
            self.placement = Some(place);
        }

        // Work at the final size as early as possible: scale the NV12 planes (half the bytes
        // of BGR), convert the colors, and only then rotate the now small picture.
        let (sw, sh) = shown_picture((place.width, place.height), self.rotation);
        let scale = (sw, sh) != (w, h);
        // The scaler reads the kept rectangle straight from the planes, so cropping costs no
        // copy. Its filter also reads a few pixels past the rectangle, so it must stay clear
        // of the padding to the right of a padded picture (rows are the stride wide).
        let padded = frame.y_stride != frame.width || frame.uv_stride != frame.width.div_ceil(2) * 2;
        let reach = (w / sw.max(1)).max(h / sh.max(1)) + 2;
        let in_place = scale
            && (!padded || cx + w + 2 * reach <= frame.width)
            && frame.uv_stride.is_multiple_of(2)
            && frame.y.len() >= frame.y_stride as usize * frame.height as usize
            && frame.uv.len() >= frame.uv_stride as usize * frame.height.div_ceil(2) as usize;
        let (y_plane, uv_plane) = if in_place {
            let r = &mut self.resizer;
            let y_src = (frame.y_stride, frame.height);
            resize_plane::<U8>(r, frame.y, y_src, (cx, cy, w, h), &mut self.scaled_y, (sw, sh))?;
            let uv_src = (frame.uv_stride / 2, frame.height.div_ceil(2));
            let uv_rect = (cx / 2, cy / 2, w.div_ceil(2), h.div_ceil(2));
            let uv_size = (sw.div_ceil(2), sh.div_ceil(2));
            resize_plane::<U8x2>(r, frame.uv, uv_src, uv_rect, &mut self.scaled_uv, uv_size)?;
            (&self.scaled_y[..], &self.scaled_uv[..])
        } else {
            let (y_plane, uv_plane) = if frame.y_stride == w && frame.uv_stride == w && !cropped {
                (frame.y, frame.uv)
            } else {
                // yuvutils-rs 0.8 rejects an interleaved UV plane whose stride is wider than the
                // picture, which is what the decoder gives for 1080-wide video: stride 1088.
                // Only reached when the picture is not scaled (or its planes are odd).
                pack(&mut self.packed_y, frame.y, frame.y_stride, cx, cy, w, h);
                pack(&mut self.packed_uv, frame.uv, frame.uv_stride, cx, cy / 2, w.div_ceil(2) * 2, h.div_ceil(2));
                (&self.packed_y[..], &self.packed_uv[..])
            };
            if scale {
                let r = &mut self.resizer;
                resize_plane::<U8>(r, y_plane, (w, h), (0, 0, w, h), &mut self.scaled_y, (sw, sh))?;
                let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
                let uv_size = (sw.div_ceil(2), sh.div_ceil(2));
                resize_plane::<U8x2>(r, uv_plane, (cw, ch), (0, 0, cw, ch), &mut self.scaled_uv, uv_size)?;
                (&self.scaled_y[..], &self.scaled_uv[..])
            } else {
                (y_plane, uv_plane)
            }
        };

        if self.format == PixelFormat::Nv12 {
            let key = (self.color, frame.color.full_range);
            if self.nv12_luts.as_ref().is_none_or(|l| l.key != key) {
                self.nv12_luts = Some(Nv12Luts::new(key.0, key.1));
            }
            let (y_plane, uv_plane) = if self.rotation != 0 || self.mirror {
                let (sw, sh) = (sw as usize, sh as usize);
                orient(y_plane, sw, sw, sh, self.rotation, self.mirror, &mut self.turned_y);
                orient(uv_plane.as_chunks::<2>().0, sw / 2, sw / 2, sh / 2, self.rotation, self.mirror, &mut self.turned_uv);
                (&self.turned_y[..], self.turned_uv.as_flattened())
            } else {
                (y_plane, uv_plane)
            };
            let luts = self.nv12_luts.as_ref().unwrap();
            write_nv12(&mut self.out, self.out_width, place, (y_plane, uv_plane), luts, !frame.color.bt709);
            return Ok(&self.out);
        }

        // Adjust the colors on the scaled NV12 planes: fewer pixels than the source, and half
        // the bytes of BGR.
        let (y_plane, uv_plane) = if self.color.is_neutral() {
            (y_plane, uv_plane)
        } else {
            let key = (self.color, frame.color.full_range);
            if self.luts.as_ref().is_none_or(|l| l.key != key) {
                self.luts = Some(ColorLuts::new(key.0, key.1));
            }
            let luts = self.luts.as_ref().unwrap();
            let y_plane = match &luts.y {
                Some(lut) => {
                    self.adjusted_y.resize(y_plane.len(), 0);
                    for (dst, &src) in self.adjusted_y.iter_mut().zip(y_plane) {
                        *dst = lut[src as usize];
                    }
                    &self.adjusted_y[..]
                }
                None => y_plane,
            };
            let uv_plane = if luts.chroma_neutral {
                uv_plane
            } else {
                self.adjusted_uv.resize(uv_plane.len(), 0);
                let (dst_pairs, _) = self.adjusted_uv.as_chunks_mut::<2>();
                let (src_pairs, _) = uv_plane.as_chunks::<2>();
                for (dst, src) in dst_pairs.iter_mut().zip(src_pairs) {
                    dst[0] = luts.u[src[0] as usize];
                    dst[1] = luts.v[src[1] as usize];
                }
                &self.adjusted_uv[..]
            };
            (y_plane, uv_plane)
        };

        let yuv = YuvBiPlanarImage {
            y_plane,
            y_stride: sw,
            uv_plane,
            uv_stride: sw.div_ceil(2) * 2,
            width: sw,
            height: sh,
        };
        let range = if frame.color.full_range { YuvRange::Full } else { YuvRange::Limited };
        let matrix = if frame.color.bt709 { YuvStandardMatrix::Bt709 } else { YuvStandardMatrix::Bt601 };
        let row_len = place.width as usize * 3;
        let out_row_len = self.out_width as usize * 3;
        let start = place.y as usize * out_row_len + place.x as usize * 3;

        // A turned picture is turned while it is still NV12, 1.5 bytes a pixel against 3 of BGR,
        // with the mirror folded in; then it converts straight into the frame like an upright one.
        // Chroma comes in 2x2 blocks, so odd sizes turn the BGR picture below instead.
        let turned = (self.rotation != 0 || self.mirror)
            && sw.is_multiple_of(2)
            && sh.is_multiple_of(2)
            && yuv_columns_consistent();
        let direct = if turned {
            let (sw, sh) = (sw as usize, sh as usize);
            orient(y_plane, sw, sw, sh, self.rotation, self.mirror, &mut self.turned_y);
            let (pairs, _) = uv_plane.as_chunks::<2>();
            orient(pairs, sw / 2, sw / 2, sh / 2, self.rotation, self.mirror, &mut self.turned_uv);
            let (width, height) = (place.width, place.height);
            Some((
                YuvBiPlanarImage {
                    y_plane: &self.turned_y,
                    y_stride: width,
                    uv_plane: self.turned_uv.as_flattened(),
                    uv_stride: width,
                    width,
                    height,
                },
                false,
            ))
        } else if self.rotation == 0 {
            Some((yuv.clone(), self.mirror))
        } else {
            None
        };
        if let Some((image, mirror)) = direct {
            // yuvutils wants a whole stride for every pair of rows it writes, and only the
            // remainder for an odd last row. A picture with bars at its sides that reaches the
            // bottom of the frame has no whole stride after its last rows: those go through a
            // small buffer.
            let rows = image.height as usize;
            let len = |rows: usize| if rows.is_multiple_of(2) { out_row_len * rows } else { out_row_len * (rows - 1) + row_len };
            // An odd row count always fits, so a short one is even and at least 2.
            let head = if start + len(rows) <= self.out.len() { rows } else { rows - 2 };
            // yuvutils wants each plane exactly as long as the rows it converts.
            let (ys, uvs) = (image.y_stride as usize, image.uv_stride as usize);
            let rows_of = |from: usize, to: usize| YuvBiPlanarImage {
                y_plane: &image.y_plane[ys * from..ys * to],
                uv_plane: &image.uv_plane[uvs * from / 2..uvs * to.div_ceil(2)],
                height: (to - from) as u32,
                ..image
            };
            if head > 0 {
                let part = rows_of(0, head);
                let dst = &mut self.out[start..start + len(head)];
                yuvutils_rs::yuv_nv12_to_bgr(&part, dst, out_row_len as u32, range, matrix, YuvConversionMode::Balanced)?;
            }
            if head < rows {
                let tail = rows_of(head, rows);
                self.tail_bgr.resize(row_len * (rows - head), 0);
                yuvutils_rs::yuv_nv12_to_bgr(&tail, &mut self.tail_bgr, row_len as u32, range, matrix, YuvConversionMode::Balanced)?;
                for (i, row) in self.tail_bgr.chunks_exact(row_len).enumerate() {
                    let at = start + (head + i) * out_row_len;
                    self.out[at..at + row_len].copy_from_slice(row);
                }
            }
            if mirror {
                for i in 0..rows {
                    let at = start + i * out_row_len;
                    self.out[at..at + row_len].as_chunks_mut::<3>().0.reverse();
                }
            }
            return Ok(&self.out);
        }

        self.src_bgr.resize(sw as usize * sh as usize * 3, 0);
        yuvutils_rs::yuv_nv12_to_bgr(&yuv, &mut self.src_bgr, sw * 3, range, matrix, YuvConversionMode::Balanced)?;

        // Every upright picture returned on the direct path above, so only turned pictures reach here.
        let (pixels, _) = self.src_bgr.as_chunks::<3>();
        rotate(pixels, sw as usize, sw as usize, sh as usize, self.rotation, &mut self.rotated);
        let picture = self.rotated.as_flattened();

        for (row_idx, row) in picture.chunks_exact(row_len).enumerate() {
            let row_start = start + row_idx * out_row_len;
            let dst = &mut self.out[row_start..row_start + row_len];
            if self.mirror {
                let (dst_pixels, _) = dst.as_chunks_mut::<3>();
                let (src_pixels, _) = row.as_chunks::<3>();
                for (d, s) in dst_pixels.iter_mut().zip(src_pixels.iter().rev()) {
                    *d = *s;
                }
            } else {
                dst.copy_from_slice(row);
            }
        }
        Ok(&self.out)
    }

}

/// Writes an oriented, tightly packed NV12 picture into `place` of the NV12 `out` frame through
/// `luts`. A BT.601 source is moved to BT.709 per 2x2 block: the luma shift and the new chroma
/// both come from the block's own chroma, so they stay linear.
fn write_nv12(out: &mut [u8], out_width: u32, place: Placement, (y, uv): (&[u8], &[u8]), luts: &Nv12Luts, bt601: bool) {
    let (ow, pw, ph) = (out_width as usize, place.width as usize, place.height as usize);
    let (x0, y0) = (place.x as usize, place.y as usize);
    let (out_y, out_uv) = out.split_at_mut(out.len() / 3 * 2);
    for b in 0..ph / 2 {
        let (top, bottom) = y[2 * b * pw..(2 * b + 2) * pw].split_at(pw);
        let uv_row = &uv[b * pw..(b + 1) * pw];
        let (first, rest) = out_y[(y0 + 2 * b) * ow + x0..].split_at_mut(ow);
        let (d0, d1) = (&mut first[..pw], &mut rest[..pw]);
        let d_uv = &mut out_uv[(y0 / 2 + b) * ow + x0..][..pw];
        if !bt601 {
            for (d, &s) in d0.iter_mut().zip(top) {
                *d = luts.y[s as usize];
            }
            for (d, &s) in d1.iter_mut().zip(bottom) {
                *d = luts.y[s as usize];
            }
            for (d, c) in d_uv.as_chunks_mut::<2>().0.iter_mut().zip(uv_row.as_chunks::<2>().0) {
                *d = [luts.u[c[0] as usize], luts.v[c[1] as usize]];
            }
            continue;
        }
        for x in 0..pw / 2 {
            let u = i32::from(luts.u[uv_row[2 * x] as usize]) - 128;
            let v = i32::from(luts.v[uv_row[2 * x + 1] as usize]) - 128;
            // BT.709 luma of the same color, as a shift of the BT.601 luma (16.16 fixed point).
            let shift = (BT601_TO_709_Y_U * u + BT601_TO_709_Y_V * v + 32768) >> 16;
            let luma = |s: u8| (i32::from(luts.y[s as usize]) - shift).clamp(16, 235) as u8;
            let at = 2 * x;
            (d0[at], d0[at + 1]) = (luma(top[at]), luma(top[at + 1]));
            (d1[at], d1[at + 1]) = (luma(bottom[at]), luma(bottom[at + 1]));
            let chroma = |c: i32| (128 + ((c + 32768) >> 16)).clamp(16, 240) as u8;
            d_uv[at] = chroma(BT601_TO_709_U_U * u + BT601_TO_709_U_V * v);
            d_uv[at + 1] = chroma(BT601_TO_709_V_V * v + BT601_TO_709_V_U * u);
        }
    }
}

// Limited-range BT.601 YCbCr to limited-range BT.709, in 16.16 fixed point: the BT.601 R, G, B
// of a (Y, U, V) are fed to the BT.709 matrix and the result is linear in U and V.
const BT601_TO_709_Y_U: i32 = 7573;
const BT601_TO_709_Y_V: i32 = 13627;
const BT601_TO_709_U_U: i32 = 66758;
const BT601_TO_709_U_V: i32 = 7511;
const BT601_TO_709_V_V: i32 = 67194;
const BT601_TO_709_V_U: i32 = 4919;

/// Scales the `rect` (x, y, width, height) of a plane of `P` pixels, `src_size` pixels wide
/// (the stride) and high, into `dst` at `dst_size`.
fn resize_plane<P: PixelTrait>(
    resizer: &mut Resizer,
    src: &[u8],
    src_size: (u32, u32),
    rect: (u32, u32, u32, u32),
    dst: &mut Vec<u8>,
    dst_size: (u32, u32),
) -> Result<(), FrameError> {
    let err = |e: &dyn std::fmt::Display| FrameError::Resize(e.to_string());
    dst.resize(dst_size.0 as usize * dst_size.1 as usize * size_of::<P>(), 0);
    let src = TypedImageRef::<P>::from_buffer(src_size.0, src_size.1, src).map_err(|e| err(&e))?;
    let mut dst = TypedImage::<P>::from_buffer(dst_size.0, dst_size.1, dst).map_err(|e| err(&e))?;
    let mut options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear));
    if rect != (0, 0, src_size.0, src_size.1) {
        options = options.crop(rect.0 as f64, rect.1 as f64, rect.2 as f64, rect.3 as f64);
    }
    resizer.resize_typed(&src, &mut dst, &options).map_err(|e| err(&e))
}

/// Rotates a `w`x`h` plane (rows `stride` elements apart) clockwise into a tight buffer.
/// Works in tiles so both the reads and the scattered writes stay in cache.
fn rotate<T: Copy + Default>(src: &[T], stride: usize, w: usize, h: usize, degrees: u16, dst: &mut Vec<T>) {
    const TILE: usize = 32;
    dst.clear();
    if degrees == 180 {
        // Upside down is the same pixels in reverse order: one linear pass.
        for row in src.chunks(stride).take(h).rev() {
            dst.extend(row[..w].iter().rev());
        }
        return;
    }
    dst.resize(w * h, T::default());
    for tile_y in (0..h).step_by(TILE) {
        for tile_x in (0..w).step_by(TILE) {
            for y in tile_y..(tile_y + TILE).min(h) {
                let row = &src[y * stride..y * stride + w];
                for (x, &pixel) in row.iter().enumerate().take((tile_x + TILE).min(w)).skip(tile_x) {
                    let i = if degrees == 90 { x * h + (h - 1 - y) } else { (w - 1 - x) * h + y };
                    dst[i] = pixel;
                }
            }
        }
    }
}

/// Turns a `w`x`h` plane (rows `stride` elements apart) clockwise by `degrees` (0, 90, 180 or
/// 270) into a tight buffer, flipped left to right afterwards when `mirror`. The flip costs
/// nothing: it only changes where each pixel goes.
fn orient<T: Copy + Default>(src: &[T], stride: usize, w: usize, h: usize, degrees: u16, mirror: bool, dst: &mut Vec<T>) {
    dst.clear();
    if matches!(degrees, 0 | 180) {
        // Rows stay rows: in reverse order when upside down, each reversed when it and the
        // mirror do not cancel out.
        let reverse = (degrees == 180) != mirror;
        let mut copy = |row: &[T]| {
            let at = dst.len();
            dst.extend_from_slice(&row[..w]);
            if reverse {
                dst[at..].reverse();
            }
        };
        if degrees == 180 {
            src.chunks(stride).take(h).rev().for_each(&mut copy);
        } else {
            src.chunks(stride).take(h).for_each(&mut copy);
        }
        return;
    }
    // A quarter turn: the turned plane is `h` wide and `w` high. Its column `c` comes from
    // source row `c` or `h - 1 - c`, its row `l` from source column `l` or `w - 1 - l`.
    let flip_cols = (degrees == 90) != mirror;
    let flip_lines = degrees == 270;
    dst.resize(w * h, T::default());
    let src = &src[..stride * (h - 1) + w];
    let src_row = |c: usize| if flip_cols { h - 1 - c } else { c };
    let dst_line = |x: usize| if flip_lines { w - 1 - x } else { x };
    let (bw, bh) = (w / 8 * 8, h / 8 * 8);
    for c0 in (0..bh).step_by(8) {
        let rows: [usize; 8] = std::array::from_fn(|k| src_row(c0 + k) * stride);
        for x0 in (0..bw).step_by(8) {
            let lines: [usize; 8] = std::array::from_fn(|j| dst_line(x0 + j) * h + c0);
            transpose8(src, &rows, x0, dst, &lines);
        }
    }
    // What is left of the edges, a pixel at a time.
    for c in 0..h {
        let row = src_row(c) * stride;
        let from = if c < bh { bw } else { 0 };
        for x in from..w {
            dst[dst_line(x) * h + c] = src[row + x];
        }
    }
}

/// Moves an 8x8 block: element `j` of source row `rows[k]` (from column `x0`) goes to
/// `dst[lines[j] + k]`. With SSE2 for bytes and byte pairs, which is what NV12 planes hold.
#[inline(always)]
fn transpose8<T: Copy>(src: &[T], rows: &[usize; 8], x0: usize, dst: &mut [T], lines: &[usize; 8]) {
    // Every index is checked once here, so the copies below may go without checks.
    assert!(rows.iter().all(|&r| r + x0 + 8 <= src.len()) && lines.iter().all(|&l| l + 8 <= dst.len()));
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::*;
        let s = src.as_ptr();
        let d = dst.as_mut_ptr();
        if size_of::<T>() == 1 {
            let r: [__m128i; 8] = std::array::from_fn(|k| _mm_loadl_epi64(s.add(rows[k] + x0).cast()));
            let t0 = _mm_unpacklo_epi8(r[0], r[1]);
            let t1 = _mm_unpacklo_epi8(r[2], r[3]);
            let t2 = _mm_unpacklo_epi8(r[4], r[5]);
            let t3 = _mm_unpacklo_epi8(r[6], r[7]);
            let u0 = _mm_unpacklo_epi16(t0, t1);
            let u1 = _mm_unpackhi_epi16(t0, t1);
            let u2 = _mm_unpacklo_epi16(t2, t3);
            let u3 = _mm_unpackhi_epi16(t2, t3);
            let v = [
                _mm_unpacklo_epi32(u0, u2),
                _mm_unpackhi_epi32(u0, u2),
                _mm_unpacklo_epi32(u1, u3),
                _mm_unpackhi_epi32(u1, u3),
            ];
            for (i, v) in v.into_iter().enumerate() {
                _mm_storel_epi64(d.add(lines[2 * i]).cast(), v);
                _mm_storel_epi64(d.add(lines[2 * i + 1]).cast(), _mm_srli_si128::<8>(v));
            }
            return;
        }
        if size_of::<T>() == 2 {
            let r: [__m128i; 8] = std::array::from_fn(|k| _mm_loadu_si128(s.add(rows[k] + x0).cast()));
            let t: [__m128i; 8] = std::array::from_fn(|i| {
                let (a, b) = (r[i / 2 * 2], r[i / 2 * 2 + 1]);
                if i % 2 == 0 { _mm_unpacklo_epi16(a, b) } else { _mm_unpackhi_epi16(a, b) }
            });
            let u = [
                _mm_unpacklo_epi32(t[0], t[2]),
                _mm_unpackhi_epi32(t[0], t[2]),
                _mm_unpacklo_epi32(t[1], t[3]),
                _mm_unpackhi_epi32(t[1], t[3]),
                _mm_unpacklo_epi32(t[4], t[6]),
                _mm_unpackhi_epi32(t[4], t[6]),
                _mm_unpacklo_epi32(t[5], t[7]),
                _mm_unpackhi_epi32(t[5], t[7]),
            ];
            for i in 0..4 {
                _mm_storeu_si128(d.add(lines[2 * i]).cast(), _mm_unpacklo_epi64(u[i], u[i + 4]));
                _mm_storeu_si128(d.add(lines[2 * i + 1]).cast(), _mm_unpackhi_epi64(u[i], u[i + 4]));
            }
            return;
        }
    }
    for (k, &row) in rows.iter().enumerate() {
        for (j, &line) in lines.iter().enumerate() {
            dst[line + k] = src[row + x0 + j];
        }
    }
}

/// `yuvutils-rs` 0.8.3's SSE4.1 (non-AVX2) NV12 handler multiplies U by `v_cr_coeff` in its
/// 8-pixel and tail loops (`src/sse/yuv_nv_to_rgba420.rs:221,322`), so moving pixels across
/// columns before conversion changes output bytes on SSE4.1-only x86 CPUs. Drop once fixed upstream.
#[cfg(any(target_arch = "x86", target_arch = "x86_64", test))]
fn yuv_columns_consistent_for_x86(avx2: bool, sse41: bool) -> bool {
    avx2 || !sse41
}

fn yuv_columns_consistent() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        yuv_columns_consistent_for_x86(
            std::arch::is_x86_feature_detected!("avx2"),
            std::arch::is_x86_feature_detected!("sse4.1"),
        )
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        true
    }
}

/// Copies `rows` rows of `row_len` bytes, starting at byte `x` of row `y`, from a plane with
/// `stride` into a tight buffer.
fn pack(dst: &mut Vec<u8>, src: &[u8], stride: u32, x: u32, y: u32, row_len: u32, rows: u32) {
    dst.clear();
    for row in src.chunks(stride as usize).skip(y as usize).take(rows as usize) {
        dst.extend_from_slice(&row[x as usize..(x + row_len) as usize]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Solid NV12 picture of one YUV color.
    fn solid(w: u32, h: u32, yuv: [u8; 3]) -> (Vec<u8>, Vec<u8>) {
        let y = vec![yuv[0]; (w * h) as usize];
        let uv = [yuv[1], yuv[2]].repeat((w * h / 4) as usize);
        (y, uv)
    }

    fn frame<'a>(w: u32, h: u32, y: &'a [u8], uv: &'a [u8]) -> Nv12Frame<'a> {
        Nv12Frame { width: w, height: h, y, y_stride: w, uv, uv_stride: w, color: ColorInfo::default(), prescaled: false }
    }

    fn pixel(buf: &[u8], out_w: u32, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * out_w + x) * 3) as usize;
        [buf[i], buf[i + 1], buf[i + 2]]
    }

    fn close(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(&x, y)| x.abs_diff(y) <= 3)
    }

    #[test]
    fn full_range_bt601_colors() {
        // (Y, U, V) → expected BGR, full-range BT.601 (JPEG) values.
        let cases = [
            ([128, 128, 128], [128, 128, 128]), // gray
            ([255, 128, 128], [255, 255, 255]), // white
            ([0, 128, 128], [0, 0, 0]),         // black
            ([76, 85, 255], [0, 0, 254]),       // red
            ([150, 44, 21], [1, 255, 0]),       // green
            ([29, 255, 107], [255, 0, 0]),      // blue
        ];
        for (yuv, bgr) in cases {
            let (y, uv) = solid(8, 4, yuv);
            let mut conv = FrameConverter::new(8, 4);
            let out = conv.convert(&frame(8, 4, &y, &uv)).unwrap();
            assert!(close(pixel(out, 8, 3, 2), bgr), "{yuv:?} → {:?}, want {bgr:?}", pixel(out, 8, 3, 2));
        }
    }

    #[test]
    fn limited_range_is_expanded() {
        let (y, uv) = solid(8, 4, [235, 128, 128]);
        let mut f = frame(8, 4, &y, &uv);
        f.color.full_range = false;
        let mut conv = FrameConverter::new(8, 4);
        assert!(close(pixel(conv.convert(&f).unwrap(), 8, 0, 0), [255, 255, 255]));
    }

    #[test]
    fn fit_letterbox_and_pillarbox() {
        assert_eq!(fit(1920, 1080, 1920, 1080), Placement { width: 1920, height: 1080, x: 0, y: 0 });
        assert_eq!(fit(1440, 1080, 1920, 1080), Placement { width: 1440, height: 1080, x: 240, y: 0 });
        assert_eq!(fit(1080, 1920, 1920, 1080), Placement { width: 608, height: 1080, x: 656, y: 0 });
        assert_eq!(fit(2560, 1080, 1920, 1080), Placement { width: 1920, height: 810, x: 0, y: 135 });
        assert_eq!(fit(1280, 720, 1920, 1080), Placement { width: 1920, height: 1080, x: 0, y: 0 });
    }

    #[test]
    fn pillarbox_bars_are_black() {
        // 4:3 white picture into a 16:9 frame: 2 px bars left and right of a 12 px picture.
        let (y, uv) = solid(12, 12, [255, 128, 128]);
        let mut conv = FrameConverter::new(16, 12);
        let out = conv.convert(&frame(12, 12, &y, &uv)).unwrap();
        assert_eq!(pixel(out, 16, 0, 6), [0, 0, 0]);
        assert_eq!(pixel(out, 16, 1, 6), [0, 0, 0]);
        assert!(close(pixel(out, 16, 2, 6), [255, 255, 255]));
        assert!(close(pixel(out, 16, 13, 6), [255, 255, 255]));
        assert_eq!(pixel(out, 16, 14, 6), [0, 0, 0]);
    }

    #[test]
    fn scaling_keeps_a_solid_color() {
        let (y, uv) = solid(64, 36, [76, 85, 255]);
        let mut conv = FrameConverter::new(32, 18);
        let out = conv.convert(&frame(64, 36, &y, &uv)).unwrap();
        assert!(close(pixel(out, 32, 16, 9), [0, 0, 254]));
    }

    #[test]
    fn padded_stride_is_handled() {
        // 12x4 picture in planes with stride 16, padding filled with garbage.
        let (w, h, stride) = (12u32, 4u32, 16u32);
        let y: Vec<u8> = (0..stride * h).map(|i| if i % stride < w { 255 } else { 7 }).collect();
        let uv: Vec<u8> = (0..stride * h / 2).map(|i| if i % stride < w { 128 } else { 7 }).collect();
        let f = Nv12Frame { width: w, height: h, y: &y, y_stride: stride, uv: &uv, uv_stride: stride, color: ColorInfo::default(), prescaled: false };
        let mut conv = FrameConverter::new(w, h);
        let out = conv.convert(&f).unwrap();
        for x in 0..w {
            assert!(close(pixel(out, w, x, 3), [255, 255, 255]), "x={x}");
        }
    }

    #[test]
    fn rotate_plane() {
        // 3x2 with stride 4:  1 2 3 .
        //                     4 5 6 .
        let src = [1u8, 2, 3, 0, 4, 5, 6, 0];
        let mut dst = Vec::new();
        rotate(&src, 4, 3, 2, 90, &mut dst);
        assert_eq!(dst, [4, 1, 5, 2, 6, 3]);
        rotate(&src, 4, 3, 2, 180, &mut dst);
        assert_eq!(dst, [6, 5, 4, 3, 2, 1]);
        rotate(&src, 4, 3, 2, 270, &mut dst);
        assert_eq!(dst, [3, 6, 2, 5, 1, 4]);
    }

    #[test]
    fn orient_matches_rotate_then_mirror() {
        // Bytes and byte pairs, sizes with and without whole 8x8 blocks and edges left over,
        // every turn with and without the mirror.
        fn check<T: Copy + Default + PartialEq + std::fmt::Debug>(make: impl Fn(usize) -> T) {
            for (w, h, stride) in [(5usize, 3usize, 6usize), (16, 8, 16), (21, 19, 24), (40, 24, 41)] {
                let src: Vec<T> = (0..stride * h).map(&make).collect();
                for degrees in [0u16, 90, 180, 270] {
                    let mut want = Vec::new();
                    if degrees == 0 {
                        for row in src.chunks(stride) {
                            want.extend_from_slice(&row[..w]);
                        }
                    } else {
                        rotate(&src, stride, w, h, degrees, &mut want);
                    }
                    let width = if matches!(degrees, 0 | 180) { w } else { h };
                    let mut got = Vec::new();
                    orient(&src, stride, w, h, degrees, false, &mut got);
                    assert_eq!(got, want, "{w}x{h} at {degrees}");
                    for row in want.chunks_mut(width) {
                        row.reverse();
                    }
                    orient(&src, stride, w, h, degrees, true, &mut got);
                    assert_eq!(got, want, "{w}x{h} at {degrees} mirrored");
                }
            }
        }
        check(|i| i as u8);
        check(|i| [i as u8, (i >> 8) as u8 ^ 0x5a]);
    }

    #[test]
    fn turning_nv12_matches_turning_bgr() {
        // A picture with detail in both planes, turned on the NV12 path, against the same
        // picture converted upright and then turned and mirrored as BGR.
        let (w, h) = (64u32, 36u32);
        let y: Vec<u8> = (0..w * h).map(|i| ((i % w) * 3 + (i / w) * 5) as u8).collect();
        let uv: Vec<u8> = (0..w * h / 2).map(|i| (i * 7 % 251) as u8).collect();
        for (degrees, mirror) in [(0u16, true), (90, false), (90, true), (180, false), (180, true), (270, false), (270, true)] {
            let (ow, oh) = shown_picture((w, h), degrees);
            let mut a = FrameConverter::new(ow, oh);
            a.set_rotation(degrees);
            a.set_mirror(mirror);
            let got = a.convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
            // The reference: convert upright, then turn and mirror the BGR pixels.
            let mut b = FrameConverter::new(w, h);
            let upright = b.convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
            let (pixels, _) = upright.as_chunks::<3>();
            let mut turned = pixels.to_vec();
            if degrees != 0 {
                rotate(pixels, w as usize, w as usize, h as usize, degrees, &mut turned);
            }
            if mirror {
                for row in turned.chunks_mut(ow as usize) {
                    row.reverse();
                }
            }
            assert_eq!(got, turned.as_flattened(), "{degrees} mirror {mirror}");
        }
    }

    #[test]
    fn pictures_with_bars_at_the_sides_match_an_upright_conversion() {
        // A 64x36 picture with detail, placed between bars down to the bottom of the frame,
        // upright and turned, with and without the mirror.
        let (w, h) = (64u32, 36u32);
        let y: Vec<u8> = (0..w * h).map(|i| ((i % w) * 3 + (i / w) * 5) as u8).collect();
        let uv: Vec<u8> = (0..w * h / 2).map(|i| (i * 7 % 251) as u8).collect();
        let upright = FrameConverter::new(w, h).convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
        for (degrees, mirror) in [(0u16, false), (0, true), (90, false), (270, true)] {
            let (pw, ph) = shown_picture((w, h), degrees);
            let (out_w, out_h) = (pw * 2 + 10, ph);
            let mut conv = FrameConverter::new(out_w, out_h);
            conv.set_rotation(degrees);
            conv.set_mirror(mirror);
            let out = conv.convert(&frame(w, h, &y, &uv)).unwrap();
            let (pixels, _) = upright.as_chunks::<3>();
            let mut want = pixels.to_vec();
            if degrees != 0 {
                rotate(pixels, w as usize, w as usize, h as usize, degrees, &mut want);
            }
            if mirror {
                for row in want.chunks_mut(pw as usize) {
                    row.reverse();
                }
            }
            let x = (out_w - pw) / 2;
            for (row, want_row) in want.chunks(pw as usize).enumerate() {
                let at = (row * out_w as usize + x as usize) * 3;
                assert_eq!(&out[at..at + pw as usize * 3], want_row.as_flattened(), "{degrees} mirror {mirror} row {row}");
            }
        }
    }

    #[test]
    fn yuv_column_consistency_skips_nv12_turn_only_on_sse41_without_avx2() {
        assert!(yuv_columns_consistent_for_x86(true, true));
        assert!(yuv_columns_consistent_for_x86(true, false));
        assert!(yuv_columns_consistent_for_x86(false, false));
        assert!(!yuv_columns_consistent_for_x86(false, true));
    }

    #[test]
    fn odd_rotated_picture_uses_bgr_fallback_and_matches_upright() {
        let (w, h) = (17u32, 11u32);
        let y: Vec<u8> = (0..w * h).map(|i| ((i % w) * 11 + (i / w) * 7) as u8).collect();
        let uv: Vec<u8> = (0..w.div_ceil(2) * 2 * h.div_ceil(2)).map(|i| (80 + i * 5 % 120) as u8).collect();
        let f = Nv12Frame { width: w, height: h, y: &y, y_stride: w, uv: &uv, uv_stride: w.div_ceil(2) * 2, color: ColorInfo::default(), prescaled: false };
        let upright = FrameConverter::new(w, h).convert(&f).unwrap().to_vec();
        for (degrees, mirror) in [(90u16, false), (90, true), (180, false), (270, true)] {
            let (ow, oh) = shown_picture((w, h), degrees);
            let mut conv = FrameConverter::new(ow, oh);
            conv.set_rotation(degrees);
            conv.set_mirror(mirror);
            let got = conv.convert(&f).unwrap().to_vec();
            assert!(!conv.src_bgr.is_empty(), "{degrees} mirror {mirror} should use BGR fallback");
            let (pixels, _) = upright.as_chunks::<3>();
            let mut want = Vec::new();
            rotate(pixels, w as usize, w as usize, h as usize, degrees, &mut want);
            if mirror {
                for row in want.chunks_mut(ow as usize) {
                    row.reverse();
                }
            }
            assert_eq!(got, want.as_flattened(), "{degrees} mirror {mirror}");
        }
    }

    #[test]
    fn rotation_turns_the_picture() {
        // 8x4, left half white: turned 90 degrees clockwise into a 4x8 frame, white is on top.
        let (w, h) = (8u32, 4u32);
        let y: Vec<u8> = (0..w * h).map(|i| if i % w < w / 2 { 255 } else { 0 }).collect();
        let uv = vec![128u8; (w * h / 2) as usize];
        let mut conv = FrameConverter::new(h, w);
        conv.set_rotation(90);
        let out = conv.convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
        assert!(close(pixel(&out, h, 1, 1), [255, 255, 255]));
        assert!(close(pixel(&out, h, 1, 6), [0, 0, 0]));
        conv.set_rotation(270);
        let out = conv.convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
        assert!(close(pixel(&out, h, 1, 1), [0, 0, 0]));
        assert!(close(pixel(&out, h, 1, 6), [255, 255, 255]));

        // 180 keeps the size and moves the white half to the right.
        let mut conv = FrameConverter::new(w, h);
        conv.set_rotation(180);
        let out = conv.convert(&frame(w, h, &y, &uv)).unwrap();
        assert!(close(pixel(out, w, 0, 1), [0, 0, 0]));
        assert!(close(pixel(out, w, 7, 1), [255, 255, 255]));
    }

    #[test]
    fn neutral_adjustments_change_nothing() {
        let (y, uv) = solid(8, 4, [76, 85, 255]);
        let mut conv = FrameConverter::new(8, 4);
        let plain = conv.convert(&frame(8, 4, &y, &uv)).unwrap().to_vec();
        conv.set_color(ColorAdjust { saturation: 30, ..Default::default() });
        assert_ne!(conv.convert(&frame(8, 4, &y, &uv)).unwrap(), plain);
        conv.set_color(ColorAdjust::default());
        assert_eq!(conv.convert(&frame(8, 4, &y, &uv)).unwrap(), plain);
    }

    #[test]
    fn brightness_lifts_mid_tones_but_keeps_black_and_white() {
        let y = ColorLuts::new(ColorAdjust { brightness: 50, ..Default::default() }, true).y.unwrap();
        assert_eq!((y[0], y[255]), (0, 255));
        assert!(y[64] > 90 && y[128] > 150, "{} {}", y[64], y[128]);
        let limited = ColorLuts::new(ColorAdjust { brightness: 50, ..Default::default() }, false).y.unwrap();
        assert_eq!((limited[16], limited[235]), (16, 235));
    }

    #[test]
    fn saturation_and_warmth_move_the_chroma() {
        let gray = ColorLuts::new(ColorAdjust { saturation: -100, ..Default::default() }, true);
        assert!(gray.y.is_none());
        assert_eq!((gray.u[20], gray.v[240]), (128, 128));

        let warm = ColorLuts::new(ColorAdjust { warmth: 100, ..Default::default() }, true);
        assert!(warm.u[128] < 110 && warm.v[128] > 146, "{} {}", warm.u[128], warm.v[128]);
        // A light gray picture made warmer turns orange: more red than blue.
        let (y, uv) = solid(8, 4, [200, 128, 128]);
        let mut conv = FrameConverter::new(8, 4);
        conv.set_color(ColorAdjust { warmth: 100, ..Default::default() });
        let [b, _, r] = pixel(conv.convert(&frame(8, 4, &y, &uv)).unwrap(), 8, 1, 1);
        assert!(r > b + 40, "r {r} b {b}");
    }

    #[test]
    fn odd_color_values_are_clamped_not_rejected() {
        let c: ColorAdjust = serde_json::from_str(r#"{"brightness": 500, "contrast": -1000, "saturation": null, "warmth": 12.6}"#).unwrap();
        assert_eq!(c, ColorAdjust { brightness: 100, contrast: -100, saturation: 0, warmth: 13 });
    }

    #[test]
    fn color_adjust_round_trips_through_bits() {
        let c = ColorAdjust { brightness: -100, contrast: 7, saturation: 100, warmth: -1 };
        assert_eq!(ColorAdjust::from_bits(c.to_bits()), c);
    }

    /// `cargo test --release convert_speed -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn convert_speed() {
        let (w, h) = (1920u32, 1080u32);
        let (y, uv) = solid(w, h, [120, 100, 150]);
        let mut conv = FrameConverter::new(w, h);
        for (deg, mirror) in [(0u16, false), (0, true), (90, false), (180, false), (270, true)] {
            conv.set_rotation(deg);
            conv.set_mirror(mirror);
            let t = std::time::Instant::now();
            for _ in 0..20 {
                conv.convert(&frame(w, h, &y, &uv)).unwrap();
            }
            println!("1080p at {deg}, mirror {mirror}: {:.2} ms per frame", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
        }
        // What the GPU hands over for a phone held upright and cropped: 1080x1920, turned 270.
        let (py, puv) = solid(1080, 1920, [120, 100, 150]);
        let mut portrait = frame(1080, 1920, &py, &puv);
        portrait.prescaled = true;
        for mirror in [false, true] {
            conv.set_rotation(270);
            conv.set_mirror(mirror);
            let t = std::time::Instant::now();
            for _ in 0..20 {
                conv.convert(&portrait).unwrap();
            }
            println!("1080p prescaled portrait at 270, mirror {mirror}: {:.2} ms per frame", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
        }
        conv.set_rotation(0);
        conv.set_mirror(false);
        conv.set_color(ColorAdjust { brightness: 20, contrast: 10, saturation: 10, warmth: 10 });
        let t = std::time::Instant::now();
        for _ in 0..20 {
            conv.convert(&frame(w, h, &y, &uv)).unwrap();
        }
        println!("1080p with color adjustments: {:.2} ms per frame", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
    }

    /// `cargo test --release orient_speed -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn orient_speed() {
        let (w, h) = (1080usize, 1920usize);
        let y: Vec<u8> = (0..w * h).map(|i| i as u8).collect();
        let uv: Vec<[u8; 2]> = (0..w * h / 4).map(|i| [i as u8, 1]).collect();
        let (mut dy, mut duv) = (Vec::new(), Vec::new());
        for round in 0..2 {
            for (degrees, mirror) in [(0u16, true), (90, false), (90, true), (180, false), (270, false), (270, true)] {
                let t = std::time::Instant::now();
                for _ in 0..20 {
                    orient(&y, w, w, h, degrees, mirror, &mut dy);
                    orient(&uv, w / 2, w / 2, h / 2, degrees, mirror, &mut duv);
                }
                println!("round {round}: {degrees} mirror {mirror}: {:.2} ms", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
            }
        }
    }

    /// 16x8 picture of four bands of Y: 0..4 = 40, 4..8 = 80, 8..12 = 160, 12..16 = 240.
    fn bands() -> (Vec<u8>, Vec<u8>) {
        let (w, h) = (16u32, 8u32);
        let y = (0..w * h).map(|i| [40u8, 80, 160, 240][(i % w / 4) as usize]).collect();
        (y, vec![128u8; (w * h / 2) as usize])
    }

    fn gray(out: &[u8], out_w: u32, x: u32, y: u32) -> u8 {
        pixel(out, out_w, x, y)[1]
    }

    #[test]
    fn crop_keeps_only_the_rest_and_fills_the_frame() {
        let (y, uv) = bands();
        // Cut the outer bands off: 8x8 of the two middle ones, scaled to fill an 8x8 frame.
        let mut conv = FrameConverter::new(8, 8);
        conv.set_crop(Crop::percent(25.0, 25.0, 0.0, 0.0));
        let out = conv.convert(&frame(16, 8, &y, &uv)).unwrap().to_vec();
        assert_eq!(conv.placement, Some(Placement { width: 8, height: 8, x: 0, y: 0 }));
        assert!(gray(&out, 8, 0, 4).abs_diff(80) <= 3, "{}", gray(&out, 8, 0, 4));
        assert!(gray(&out, 8, 7, 4).abs_diff(160) <= 3, "{}", gray(&out, 8, 7, 4));

        // The kept part keeps its shape: 8x8 into a 16x8 frame is pillarboxed.
        let mut conv = FrameConverter::new(16, 8);
        conv.set_crop(Crop::percent(25.0, 25.0, 0.0, 0.0));
        conv.convert(&frame(16, 8, &y, &uv)).unwrap();
        assert_eq!(conv.placement, Some(Placement { width: 8, height: 8, x: 4, y: 0 }));
    }

    #[test]
    fn crop_follows_the_picture_as_shown() {
        let (y, uv) = bands();
        // Mirrored, the brightest band is on the left; cropping "left" removes it.
        let mut conv = FrameConverter::new(12, 8);
        conv.set_mirror(true);
        conv.set_crop(Crop::percent(25.0, 0.0, 0.0, 0.0));
        let out = conv.convert(&frame(16, 8, &y, &uv)).unwrap();
        assert!(gray(out, 12, 0, 4).abs_diff(160) <= 3, "{}", gray(out, 12, 0, 4));
        assert!(gray(out, 12, 11, 4).abs_diff(40) <= 3, "{}", gray(out, 12, 11, 4));

        // Turned 90 degrees clockwise, the source's left (darkest) band is on top; cropping "top"
        // removes it, so the top row of the 8x12 frame is the 80 band.
        let mut conv = FrameConverter::new(8, 12);
        conv.set_rotation(90);
        conv.set_crop(Crop::percent(0.0, 0.0, 25.0, 0.0));
        let out = conv.convert(&frame(16, 8, &y, &uv)).unwrap();
        assert!(gray(out, 8, 4, 0).abs_diff(80) <= 3, "{}", gray(out, 8, 4, 0));
        assert!(gray(out, 8, 4, 11).abs_diff(240) <= 3, "{}", gray(out, 8, 4, 11));

        // Turned 270, the source's left band is at the bottom.
        let mut conv = FrameConverter::new(8, 12);
        conv.set_rotation(270);
        conv.set_crop(Crop::percent(0.0, 0.0, 0.0, 25.0));
        let out = conv.convert(&frame(16, 8, &y, &uv)).unwrap();
        assert!(gray(out, 8, 4, 11).abs_diff(80) <= 3, "{}", gray(out, 8, 4, 11));
        assert!(gray(out, 8, 4, 0).abs_diff(240) <= 3, "{}", gray(out, 8, 4, 0));
    }

    #[test]
    fn scaling_a_padded_picture_ignores_the_padding() {
        // 40x4 white in stride-48 planes with dark garbage in the padding, scaled down: whole
        // (copied first) and cropped (straight from the planes, or copied near the padding).
        let (w, h, stride) = (40u32, 4u32, 48u32);
        let y: Vec<u8> = (0..stride * h).map(|i| if i % stride < w { 255 } else { 0 }).collect();
        let uv: Vec<u8> = (0..stride * h / 2).map(|i| if i % stride < w { 128 } else { 0 }).collect();
        let f = Nv12Frame { width: w, height: h, y: &y, y_stride: stride, uv: &uv, uv_stride: stride, color: ColorInfo::default(), prescaled: false };
        let crops = [Crop::default(), Crop::percent(20.0, 0.0, 10.0, 0.0), Crop::percent(0.0, 50.0, 0.0, 0.0)];
        for crop in crops {
            let mut conv = FrameConverter::new(10, 2);
            conv.set_crop(crop);
            let out = conv.convert(&f).unwrap().to_vec();
            let p = conv.placement.unwrap();
            for x in p.x..p.x + p.width {
                assert!(close(pixel(&out, 10, x, p.y), [255, 255, 255]), "{crop:?} x={x}: {:?}", pixel(&out, 10, x, p.y));
            }
        }
    }

    #[test]
    fn prescaled_pictures_are_not_cropped_again() {
        let mut conv = FrameConverter::new(16, 8);
        conv.set_crop(Crop::percent(25.0, 25.0, 0.0, 0.0));
        let p = conv.prescale(32, 16).unwrap();
        assert_eq!(p, Prescale { x: 8, y: 0, width: 16, height: 16, out_width: 8, out_height: 8 });

        // The decoder hands over the middle bands already cropped and scaled: 8x8 of 80 | 160.
        let y: Vec<u8> = (0..64).map(|i| if i % 8 < 4 { 80 } else { 160 }).collect();
        let uv = vec![128u8; 32];
        let f = Nv12Frame { prescaled: true, ..frame(8, 8, &y, &uv) };
        let out = conv.convert(&f).unwrap().to_vec();
        assert_eq!(conv.placement, Some(Placement { width: 8, height: 8, x: 4, y: 0 }));
        assert!(gray(&out, 16, 4, 4).abs_diff(80) <= 3 && gray(&out, 16, 11, 4).abs_diff(160) <= 3);

        // Turned, the prescaled size is before turning.
        conv.set_rotation(90);
        conv.set_crop(Crop::percent(0.0, 0.0, 50.0, 0.0));
        assert_eq!(conv.prescale(32, 16), Some(Prescale { x: 16, y: 0, width: 16, height: 16, out_width: 8, out_height: 8 }));
    }

    #[test]
    fn uncropped_gpu_downscale_matches_cpu_placement() {
        let cases = [
            ((1920, 1080), (1440, 1080), 0, Placement { width: 1440, height: 810, x: 0, y: 135 }),
            ((1080, 2400), (1920, 1080), 0, Placement { width: 486, height: 1080, x: 717, y: 0 }),
            ((1920, 1080), (1280, 704), 90, Placement { width: 396, height: 704, x: 442, y: 0 }),
            ((1920, 1080), (1280, 704), 270, Placement { width: 396, height: 704, x: 442, y: 0 }),
            ((1600, 898), (1280, 720), 0, Placement { width: 1280, height: 718, x: 0, y: 1 }),
        ];
        for ((w, h), (out_w, out_h), rotation, expected) in cases {
            let mut converter = FrameConverter::new(out_w, out_h);
            converter.set_rotation(rotation);
            let p = converter.prescale(w, h).unwrap();
            assert_eq!((p.x, p.y, p.width, p.height), (0, 0, w, h));
            let (pw, ph) = (p.out_width, p.out_height);
            let (y, uv) = solid(pw, ph, [128, 128, 128]);
            converter.convert(&Nv12Frame { prescaled: true, ..frame(pw, ph, &y, &uv) }).unwrap();
            let gpu_placement = converter.placement;
            assert_eq!(gpu_placement, Some(expected));

            let (y, uv) = solid(w, h, [128, 128, 128]);
            converter.convert(&frame(w, h, &y, &uv)).unwrap();
            assert_eq!(converter.placement, gpu_placement, "{w}x{h} to {out_w}x{out_h} at {rotation}°");
        }
    }

    #[test]
    fn uncropped_prescale_skips_upscale_equal_size_and_odd_destinations() {
        let converter = FrameConverter::new(1920, 1080);
        assert_eq!(converter.prescale(1280, 720), None);
        assert_eq!(converter.prescale(1920, 1080), None);
        let mut converter = FrameConverter::new(1280, 722);
        converter.set_rotation(90);
        assert_eq!(converter.prescale(1920, 960), None); // placed width is 361
    }

    #[test]
    fn direct_bgr_matches_tightly_packed_conversion_and_copy() {
        let cases = [
            ((1024, 576), (1024, 576), (0, 0), true),
            ((1080, 608), (1080, 720), (0, 56), true),
            ((1080, 607), (1080, 720), (0, 56), true),
            // Bars at the sides down to the bottom: the last two rows go through a small buffer.
            ((720, 1080), (1080, 1080), (180, 0), true),
            ((720, 1079), (1080, 1079), (180, 0), true),
        ];
        for ((w, h), (out_w, out_h), (x, y), direct) in cases {
            let (w, h): (u32, u32) = (w, h);
            let luma: Vec<_> = (0..w * h).map(|i| (32 + (i % w * 3 + i / w * 7) % 192) as u8).collect();
            let chroma: Vec<_> = (0..w * h.div_ceil(2)).map(|i| (96 + i % 64) as u8).collect();
            let yuv = YuvBiPlanarImage {
                y_plane: &luma,
                y_stride: w,
                uv_plane: &chroma,
                uv_stride: w,
                width: w,
                height: h,
            };
            let mut packed = vec![0; (w * h * 3) as usize];
            yuvutils_rs::yuv_nv12_to_bgr(
                &yuv, &mut packed, w * 3, YuvRange::Full, YuvStandardMatrix::Bt601, YuvConversionMode::Balanced,
            )
            .unwrap();

            let padded = |plane: &[u8]| {
                let mut bytes = vec![255; plane.len() / w as usize * 1088];
                for (src, dst) in plane.chunks_exact(w as usize).zip(bytes.as_chunks_mut::<1088>().0) {
                    dst[..src.len()].copy_from_slice(src);
                }
                bytes
            };
            let (padded_y, padded_uv) = (padded(&luma), padded(&chroma));
            for mirror in [false, true] {
                let mut expected = vec![0; (out_w * out_h * 3) as usize];
                for row in 0..h {
                    for col in 0..w {
                        let src_col = if mirror { w - 1 - col } else { col };
                        let src = ((row * w + src_col) * 3) as usize;
                        let dst = (((y + row) * out_w + x + col) * 3) as usize;
                        expected[dst..dst + 3].copy_from_slice(&packed[src..src + 3]);
                    }
                }
                for prescaled in [false, true] {
                    for (src_y, src_uv, stride) in [(&luma, &chroma, w), (&padded_y, &padded_uv, 1088)] {
                        let input = Nv12Frame {
                            prescaled,
                            y_stride: stride,
                            uv_stride: stride,
                            ..frame(w, h, src_y, src_uv)
                        };
                        let mut converter = FrameConverter::new(out_w, out_h);
                        converter.set_mirror(mirror);
                        let actual = converter.convert(&input).unwrap();
                        assert!(
                            actual == expected,
                            "{w}x{h} to {out_w}x{out_h}, mirror={mirror}, prescaled={prescaled}, stride={stride}",
                        );
                        assert_eq!(converter.src_bgr.is_empty(), direct);
                    }
                }
            }
        }
    }

    #[test]
    fn a_crop_close_to_the_frame_shape_fills_it() {
        let (y, uv) = solid(1920, 1080, [128, 128, 128]);
        let mut conv = FrameConverter::new(1920, 1080);
        // 12.5% off each side is exactly 16:9; 12.4/12.6 is a few pixels off, still filled.
        for crop in [Crop::percent(12.5, 12.5, 12.5, 12.5), Crop::percent(12.4, 12.6, 12.5, 12.5)] {
            conv.set_crop(crop);
            conv.convert(&frame(1920, 1080, &y, &uv)).unwrap();
            assert_eq!(conv.placement, Some(Placement { width: 1920, height: 1080, x: 0, y: 0 }), "{crop:?}");
            assert_eq!(conv.prescale(1920, 1080).map(|p| (p.out_width, p.out_height)), Some((1920, 1080)));
        }
        // A clearly different shape keeps its aspect ratio.
        conv.set_crop(Crop::percent(25.0, 25.0, 0.0, 0.0));
        conv.convert(&frame(1920, 1080, &y, &uv)).unwrap();
        assert_eq!(conv.placement, Some(Placement { width: 960, height: 1080, x: 480, y: 0 }));
    }

    #[test]
    fn crop_source_round_trips_through_every_view() {
        let crop = Crop::percent(3.0, 12.0, 8.0, 26.0);
        for rotation in [0, 90, 180, 270] {
            for mirror in [false, true] {
                assert_eq!(Crop::from_source(crop.in_source(rotation, mirror), rotation, mirror), crop);
            }
        }
    }

    #[test]
    fn crop_fit_obeys_picture_bounds_and_minimum_span() {
        let picture = (1920, 1080);
        let frame = (1080, 1920);
        let tiny_corner = Crop::percent(1.0, 89.0, 1.0, 89.0);
        let fit = tiny_corner.fit_to_aspect(picture, frame);
        assert_eq!(fit.top, 0);
        assert_eq!(fit.left + fit.right, MAX_CROP);
        assert!(fit.fills_frame(picture, frame));

        let large = Crop::percent(1.0, 0.0, 0.0, 0.0);
        let fit = large.fit_to_aspect(picture, frame);
        assert_eq!((fit.top, fit.bottom), (0, 0));
        assert!(fit.fills_frame(picture, frame));
        assert_eq!(large.fit_to_aspect((0, 1080), frame), large);
        assert_eq!(large.fit_to_aspect(picture, (1080, 0)), large);
    }

    #[test]
    fn crop_rect_is_even_and_inside() {
        let c = Crop::percent(10.0, 33.0, 1.0, 0.0);
        assert_eq!(c.rect(1920, 1080), (192, 10, 1094, 1070));
        assert_eq!(Crop::percent(90.0, 0.0, 0.0, 0.0).rect(7, 5), (6, 0, 1, 5));
        assert_eq!(Crop::default().rect(1921, 1081), (0, 0, 1921, 1081));
        let wide = Crop::percent(50.0, 50.0, 80.0, 80.0).clamped();
        assert_eq!(wide, Crop::percent(50.0, 40.0, 80.0, 10.0));
        let odd: Crop = serde_json::from_str(r#"{"left": 120, "right": -3, "top": 12.625, "bottom": null}"#).unwrap();
        assert_eq!(odd, Crop { left: 9000, right: 0, top: 1263, bottom: 0 });
        assert_eq!(serde_json::to_string(&odd).unwrap(), r#"{"left":90.0,"right":0.0,"top":12.63,"bottom":0.0}"#);
        assert_eq!(Crop::from_bits(wide.to_bits()), wide);
        assert_eq!(Crop::from_bits(odd.to_bits()), odd);
    }

    #[test]
    fn mirror_swaps_left_and_right() {
        // Left half white, right half black.
        let (w, h) = (8u32, 4u32);
        let y: Vec<u8> = (0..w * h).map(|i| if i % w < w / 2 { 255 } else { 0 }).collect();
        let uv = vec![128u8; (w * h / 2) as usize];
        let mut conv = FrameConverter::new(w, h);
        let plain = conv.convert(&frame(w, h, &y, &uv)).unwrap().to_vec();
        conv.set_mirror(true);
        let mirrored = conv.convert(&frame(w, h, &y, &uv)).unwrap();
        assert!(close(pixel(&plain, w, 0, 1), [255, 255, 255]));
        assert!(close(pixel(&plain, w, 7, 1), [0, 0, 0]));
        assert!(close(pixel(mirrored, w, 0, 1), [0, 0, 0]));
        assert!(close(pixel(mirrored, w, 7, 1), [255, 255, 255]));
    }

    #[test]
    fn crop_cases_fixture_matches_frontend_readout() {
        #[derive(serde::Deserialize)]
        struct Case {
            name: String,
            crop: Crop,
            source: [u32; 2],
            frame: [u32; 2],
            rotation: u16,
            mirror: bool,
            kept: [u32; 2],
            bars: String,
        }
        let cases: Vec<Case> = serde_json::from_str(include_str!("../../app/src/lib/crop-cases.json")).unwrap();
        assert!(!cases.is_empty());
        for c in cases {
            let (_, _, cw, ch) = c.crop.in_source(c.rotation, c.mirror).rect(c.source[0], c.source[1]);
            let (dw, dh) = if matches!(c.rotation, 90 | 270) { (ch, cw) } else { (cw, ch) };
            assert_eq!([dw, dh], c.kept, "{}: kept pixels", c.name);
            let [fw, fh] = c.frame;
            let (a, b) = (dw as u64 * fh as u64, dh as u64 * fw as u64);
            let bars = if fills(dw, dh, fw, fh) {
                "none"
            } else if a > b {
                "topBottom"
            } else {
                "sides"
            };
            assert_eq!(bars, c.bars, "{}: bars", c.name);
        }
    }

    #[test]
    fn slate_is_neutral_with_centered_glyph() {
        for (w, h) in [(1280, 720), (1920, 1080), (1080, 1920), (1080, 1080), (3840, 2160), (4, 4)] {
            let mut out = vec![0u8; (w * h * 3) as usize];
            paint_slate(&mut out, w, h);
            assert_eq!(out.len(), (w * h * 3) as usize);
            assert!(out.as_chunks::<3>().0.iter().all(|p| p[0] == p[1] && p[1] == p[2]), "{w}x{h} has a colored pixel");
            for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
                assert_eq!(pixel(&out, w, x, y), [SLATE_BACKGROUND; 3], "{w}x{h} corner");
            }
            if w > 4 {
                let center = pixel(&out, w, w / 2, h / 2)[0];
                assert!(center > SLATE_BACKGROUND && center <= SLATE_GLYPH, "{w}x{h} center {center:#x}");
                let glyph = out.as_chunks::<3>().0.iter().filter(|p| p[0] > SLATE_BACKGROUND).count();
                assert!(glyph > 0 && glyph * 20 < (w * h) as usize, "{w}x{h}: {glyph} glyph pixels");
            }
        }
    }

    const RED: [u8; 3] = [76, 85, 255];
    const GREEN: [u8; 3] = [150, 44, 21];
    const BLUE: [u8; 3] = [29, 255, 107];
    const GRAY: [u8; 3] = [128, 128, 128];

    /// A full-range BT.601 picture of four colored quadrants (red, green / blue, gray).
    fn quadrants(w: u32, h: u32) -> (Vec<u8>, Vec<u8>) {
        let color = |x: u32, y: u32| match (x < w / 2, y < h / 2) {
            (true, true) => RED,
            (false, true) => GREEN,
            (true, false) => BLUE,
            (false, false) => GRAY,
        };
        let y_plane = (0..w * h).map(|i| color(i % w, i / w)[0]).collect();
        let uv = (0..w * h / 4).flat_map(|i| {
            let c = color(i % (w / 2) * 2, i / (w / 2) * 2);
            [c[1], c[2]]
        });
        (y_plane, uv.collect())
    }

    fn nv12_converter(w: u32, h: u32) -> FrameConverter {
        FrameConverter::with_format(w, h, PixelFormat::Nv12)
    }

    /// What a player shows for an NV12 virtual camera frame: limited-range BT.709.
    fn decode_nv12(frame: &[u8], w: u32, h: u32) -> Vec<u8> {
        let y_len = (w * h) as usize;
        let image = YuvBiPlanarImage { y_plane: &frame[..y_len], y_stride: w, uv_plane: &frame[y_len..], uv_stride: w, width: w, height: h };
        let mut bgr = vec![0; y_len * 3];
        yuvutils_rs::yuv_nv12_to_bgr(&image, &mut bgr, w * 3, YuvRange::Limited, YuvStandardMatrix::Bt709, YuvConversionMode::Balanced).unwrap();
        bgr
    }

    fn close_to(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
        a.iter().zip(b).all(|(&x, y)| x.abs_diff(y) <= tolerance)
    }

    /// Compares `got` with `want` on the flat parts of the picture, those whose neighbors three
    /// pixels away look the same: at a hard color edge NV12 shifts luma by the block's own
    /// chroma, so the two decodes differ there by design. Returns (compared, differing).
    fn compare_flat(got: &[u8], want: &[u8], (w, h): (u32, u32), tolerance: u8) -> (usize, usize) {
        let at = |buf: &[u8], x: u32, y: u32| pixel(buf, w, x, y);
        let (mut compared, mut off) = (0, 0);
        for y in 3..h - 3 {
            for x in 3..w - 3 {
                let here = at(want, x, y);
                let flat = [(3, 0), (0, 3), (-3, 0), (0, -3)].iter().all(|&(dx, dy)| close_to(here, at(want, (x as i32 + dx) as u32, (y as i32 + dy) as u32), tolerance));
                if flat {
                    compared += 1;
                    off += usize::from(!close_to(at(got, x, y), here, tolerance));
                }
            }
        }
        (compared, off)
    }

    /// Converts `frame` to `out_w`x`out_h` as BGR and as NV12 with the same settings, and checks
    /// the NV12 frame shows the same picture.
    fn assert_nv12_matches_bgr(frame: &Nv12Frame, (out_w, out_h): (u32, u32), setup: impl Fn(&mut FrameConverter), what: &str) {
        let mut bgr = FrameConverter::new(out_w, out_h);
        let mut nv12 = nv12_converter(out_w, out_h);
        setup(&mut bgr);
        setup(&mut nv12);
        let want = bgr.convert(frame).unwrap().to_vec();
        let got = decode_nv12(nv12.convert(frame).unwrap(), out_w, out_h);
        let (compared, off) = compare_flat(&got, &want, (out_w, out_h), 6);
        assert!(compared * 4 >= (out_w * out_h) as usize, "{what}: only {compared} flat pixels");
        assert_eq!(off, 0, "{what}: {off} of {compared} flat pixels differ");
    }

    #[test]
    fn plugcam_output_sizes_are_even() {
        for tier in crate::settings::TIERS {
            for aspect in crate::settings::OUTPUT_ASPECTS {
                let (w, h) = aspect.vcam_size(tier);
                assert!(w % 2 == 0 && h % 2 == 0, "{aspect:?} at {tier}: {w}x{h}");
            }
        }
    }

    #[test]
    fn nv12_matches_bgr_at_every_output_size() {
        let (y, uv) = quadrants(320, 180);
        let picture = frame(320, 180, &y, &uv);
        for tier in crate::settings::TIERS {
            for aspect in crate::settings::OUTPUT_ASPECTS {
                let size = aspect.vcam_size(tier);
                assert_nv12_matches_bgr(&picture, size, |_| {}, &format!("{aspect:?} at {tier}"));
            }
        }
    }

    #[test]
    fn nv12_matches_bgr_for_every_turn_mirror_and_crop() {
        let (y, uv) = quadrants(64, 36);
        let picture = frame(64, 36, &y, &uv);
        for rotation in [0, 90, 180, 270] {
            for mirror in [false, true] {
                for crop in [Crop::default(), Crop::percent(25.0, 0.0, 10.0, 25.0)] {
                    let setup = |c: &mut FrameConverter| {
                        c.set_rotation(rotation);
                        c.set_mirror(mirror);
                        c.set_crop(crop);
                    };
                    assert_nv12_matches_bgr(&picture, (64, 36), setup, &format!("{rotation} mirror {mirror} {crop:?}"));
                }
            }
        }
    }

    #[test]
    fn nv12_matches_bgr_with_picture_adjustments() {
        let (y, uv) = quadrants(64, 36);
        let picture = frame(64, 36, &y, &uv);
        let adjustments = [
            ColorAdjust { brightness: 40, ..Default::default() },
            ColorAdjust { contrast: -30, ..Default::default() },
            ColorAdjust { saturation: -100, ..Default::default() },
            ColorAdjust { saturation: 60, warmth: 50, ..Default::default() },
        ];
        for adjust in adjustments {
            assert_nv12_matches_bgr(&picture, (64, 36), |c| c.set_color(adjust), &format!("{adjust:?}"));
        }
    }

    #[test]
    fn nv12_letterbox_bars_are_black() {
        // A square picture in a 16x12 frame: a 2-pixel bar either side of 12 columns.
        let (y, uv) = solid(12, 12, [255, 128, 128]);
        let mut converter = nv12_converter(16, 12);
        let out = converter.convert(&frame(12, 12, &y, &uv)).unwrap();
        assert_eq!(out.len(), PixelFormat::Nv12.frame_len(16, 12));
        for row in 0..12 {
            let luma = &out[row * 16..(row + 1) * 16];
            assert_eq!((&luma[..2], &luma[14..]), (&[16u8, 16][..], &[16u8, 16][..]));
            assert!(luma[2..14].iter().all(|&v| v == 235), "row {row}");
        }
        for row in 0..6 {
            let chroma = &out[192 + row * 16..192 + (row + 1) * 16];
            assert_eq!((&chroma[..2], &chroma[14..]), (&[128u8, 128][..], &[128u8, 128][..]));
        }
    }

    #[test]
    fn nv12_black_frame_is_limited_range_black() {
        let shape = FrameShape { width: 16, height: 12, format: PixelFormat::Nv12 };
        let black = black_frame(shape);
        assert_eq!(black.len(), 16 * 12 * 3 / 2);
        assert!(black[..192].iter().all(|&v| v == NV12_BLACK.0));
        assert!(black[192..].iter().all(|&v| v == NV12_BLACK.1));
        assert_eq!(nv12_converter(16, 12).output(), black);
        assert_eq!(black_frame(FrameShape { format: PixelFormat::Bgr24, ..shape }), vec![0; 16 * 12 * 3]);
    }

    #[test]
    fn bt601_limited_red_decodes_as_red_in_bt709() {
        let (y, uv) = solid(8, 4, [81, 90, 240]);
        let mut input = frame(8, 4, &y, &uv);
        input.color = ColorInfo { full_range: false, bt709: false };
        let out = nv12_converter(8, 4).convert(&input).unwrap().to_vec();
        let p = pixel(&decode_nv12(&out, 8, 4), 8, 2, 2);
        assert!(close_to(p, [0, 0, 255], 2), "decoded BGR {p:?}");
    }

    #[test]
    fn bt709_limited_input_passes_through_and_full_range_is_folded() {
        let (y, uv) = solid(8, 4, [62, 102, 240]);
        let mut limited = frame(8, 4, &y, &uv);
        limited.color = ColorInfo { full_range: false, bt709: true };
        let out = nv12_converter(8, 4).convert(&limited).unwrap().to_vec();
        assert!(out[..32].iter().all(|&v| v == 62));
        assert_eq!(&out[32..36], &[102, 240, 102, 240]);

        // Full range 0..=255 lands on 16..=235 for Y and 16..=240 for U and V.
        for (full, folded) in [([255, 128, 128], [235, 128, 128]), ([0, 128, 128], [16, 128, 128]), ([128, 0, 255], [126, 16, 240])] {
            let (y, uv) = solid(8, 4, full);
            let mut input = frame(8, 4, &y, &uv);
            input.color = ColorInfo { full_range: true, bt709: true };
            let out = nv12_converter(8, 4).convert(&input).unwrap().to_vec();
            assert_eq!([out[0], out[32], out[33]], folded, "{full:?}");
        }
    }

    #[test]
    fn nv12_slate_has_the_bgr_slate_mask_on_neutral_chroma() {
        let (w, h) = (320, 180);
        let mut bgr = vec![0; (w * h * 3) as usize];
        paint_slate(&mut bgr, w, h);
        let shape = FrameShape { width: w, height: h, format: PixelFormat::Nv12 };
        let nv12 = slate(shape);
        assert_eq!(nv12.len(), shape.format.frame_len(w, h));
        let y_len = (w * h) as usize;
        for (i, px) in bgr.as_chunks::<3>().0.iter().enumerate() {
            assert_eq!(nv12[i] > NV12_SLATE_Y, px[0] > SLATE_BACKGROUND, "pixel {i}");
            assert!((NV12_SLATE_Y..=NV12_GLYPH_Y).contains(&nv12[i]));
        }
        assert_eq!(nv12[..y_len].iter().min(), Some(&NV12_SLATE_Y));
        assert_eq!(nv12[..y_len].iter().max(), Some(&NV12_GLYPH_Y));
        assert!(nv12[y_len..].iter().all(|&c| c == 128));
        assert_eq!(nv12_converter(w, h).show_slate(), nv12);
    }

    #[test]
    fn nv12_dim_darkens_toward_black_and_keeps_black() {
        let mut converter = nv12_converter(8, 4);
        converter.dim();
        assert_eq!(converter.output(), black_frame(converter.shape()));

        let (y, uv) = solid(8, 4, [235, 90, 200]);
        let mut input = frame(8, 4, &y, &uv);
        input.color = ColorInfo { full_range: false, bt709: true };
        converter.convert(&input).unwrap();
        let dimmed = converter.dim();
        assert_eq!((dimmed[0], dimmed[32], dimmed[33]), (16 + 219 / 3, 128 - 38 / 3, 128 + 72 / 3));
    }

    #[test]
    fn set_output_changes_the_shape_and_forgets_the_slate() {
        let mut converter = nv12_converter(8, 4);
        converter.show_slate();
        assert!(converter.holds_slate());
        let shape = FrameShape { width: 16, height: 8, format: PixelFormat::Nv12 };
        converter.set_output(shape);
        assert_eq!(converter.shape(), shape);
        assert!(!converter.holds_slate());
        assert_eq!(converter.output(), black_frame(shape));

        let bgr = FrameShape { width: 4, height: 2, format: PixelFormat::Bgr24 };
        converter.set_output(bgr);
        assert_eq!((converter.shape(), converter.output().len()), (bgr, 24));
    }

    #[test]
    fn nv12_preview_is_a_small_bgr_picture_of_what_the_camera_shows() {
        let (y, uv) = quadrants(320, 180);
        let mut converter = nv12_converter(320, 180);
        converter.convert(&frame(320, 180, &y, &uv)).unwrap();
        converter.render_preview(160, 90).unwrap();
        let preview = converter.preview_output();
        assert_eq!(preview.len(), 160 * 90 * 3);
        assert!(close_to(pixel(preview, 160, 40, 22), [0, 0, 255], 8), "{:?}", pixel(preview, 160, 40, 22));
        assert!(close_to(pixel(preview, 160, 120, 22), [0, 255, 0], 8));

        converter.show_slate();
        converter.render_preview(160, 90).unwrap();
        assert!(close_to(pixel(converter.preview_output(), 160, 2, 2), [42, 42, 42], 2));
    }

    #[test]
    fn convert_after_slate_repaints_bars() {
        let (y, uv) = solid(12, 12, [255, 128, 128]);
        let fresh = FrameConverter::new(16, 12).convert(&frame(12, 12, &y, &uv)).unwrap().to_vec();
        let mut conv = FrameConverter::new(16, 12);
        assert!(!conv.holds_slate());
        conv.convert(&frame(12, 12, &y, &uv)).unwrap();
        assert!(!conv.holds_slate());
        let slate = conv.show_slate().to_vec();
        assert!(conv.holds_slate());
        assert_eq!(pixel(&slate, 16, 0, 6), [SLATE_BACKGROUND; 3]);
        assert_eq!(conv.show_slate(), slate);
        assert!(conv.holds_slate());
        assert_eq!(conv.convert(&frame(12, 12, &y, &uv)).unwrap(), fresh);
        assert!(!conv.holds_slate());
        assert_eq!(pixel(&fresh, 16, 0, 6), [0, 0, 0]);
        conv.show_slate();
        assert!(conv.holds_slate());
        conv.dim();
        assert!(!conv.holds_slate());
        assert_eq!(conv.show_slate(), slate);
        assert!(conv.holds_slate());
    }
}
