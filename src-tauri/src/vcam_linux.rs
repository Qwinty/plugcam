//! "Plugcam Camera" on Linux: a v4l2loopback device. Stub with the same public API as the
//! Windows `vcam.rs`, so the rest of the app builds on both; the device itself comes with the
//! virtual camera slice.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum VcamError {
    #[error("width and height must be positive multiples of 4, got {0}x{1}")]
    BadSize(u32, u32),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Busy(String),
    #[error("{0}")]
    NotLoopback(String),
    #[error("camera device: {0}")]
    Io(#[from] std::io::Error),
}

/// A live virtual camera. Frames are 24-bit BGR, rows top to bottom, no padding.
/// The camera disappears for client apps when this is dropped.
pub struct VirtualCamera {
    width: u32,
    height: u32,
}

impl VirtualCamera {
    /// Creates the camera with a fixed size; `device` is what `locate` found.
    pub fn create(_device: &Path, width: u32, height: u32) -> Result<Self, VcamError> {
        if width == 0 || height == 0 || width % 4 != 0 || height % 4 != 0 {
            return Err(VcamError::BadSize(width, height));
        }
        unimplemented!("the Linux virtual camera is not written yet")
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Byte length `send_frame` expects.
    pub fn frame_len(&self) -> usize {
        self.width as usize * self.height as usize * 3
    }

    /// Publishes one BGR frame. Panics if the buffer size does not match the camera.
    pub fn send_frame(&self, bgr: &[u8]) {
        assert_eq!(bgr.len(), self.frame_len(), "frame size does not match the camera");
        unimplemented!("the Linux virtual camera is not written yet")
    }

    /// True while some application has the camera open.
    pub fn is_connected(&self) -> bool {
        unimplemented!("the Linux virtual camera is not written yet")
    }
}

/// The camera device to open.
pub fn locate() -> Result<PathBuf, VcamError> {
    Err(VcamError::NotFound("the Linux virtual camera is not written yet".into()))
}

/// The camera device, if the camera is installed.
pub fn installed() -> Option<String> {
    None
}

/// Sets the camera up (loads v4l2loopback), asking for administrator rights.
pub fn install() -> Result<(), String> {
    unimplemented!("the Linux virtual camera is not written yet")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_sizes_the_camera_cannot_handle() {
        for (w, h) in [(0, 1080), (1920, 0), (1922, 1080), (1920, 1082)] {
            let err = VirtualCamera::create(Path::new("/dev/video0"), w, h).err().unwrap();
            assert!(matches!(err, VcamError::BadSize(..)), "{w}x{h}: {err}");
        }
    }
}
