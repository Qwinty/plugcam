//! H.264 → NV12 on Linux. Stub with the same public API as the Windows `decode.rs`, so the
//! rest of the app builds on both; the decoder itself (OpenH264) comes with the decoder slice.

use crate::frame::{Nv12Frame, Prescale};

// Declared for the decoder that replaces this stub; keeps the unused-dependency lint quiet until then.
use openh264 as _;

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("H.264 decoder: {0}")]
    Decoder(String),
}

pub struct H264Decoder {
    size: Option<(u32, u32)>,
}

impl H264Decoder {
    /// `width`/`height` come from the scrcpy session packet; the decoder confirms or corrects them.
    pub fn new(_width: u32, _height: u32) -> Result<Self, DecodeError> {
        unimplemented!("the Linux H.264 decoder is not written yet")
    }

    /// True when pictures are decoded on the GPU.
    pub fn is_hardware(&self) -> bool {
        false
    }

    /// Size of the pictures coming out, once known.
    pub fn picture_size(&self) -> Option<(u32, u32)> {
        self.size
    }

    /// Crop and scale the next pictures before they are handed over; only a GPU decoder can.
    pub fn set_prescale(&mut self, _prescale: Option<Prescale>) {}

    /// Feeds one Annex B access unit (a frame, or SPS/PPS) and calls `on_frame` for every
    /// picture that comes out.
    pub fn decode(&mut self, _data: &[u8], _pts_us: u64, _on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        unimplemented!("the Linux H.264 decoder is not written yet")
    }
}
