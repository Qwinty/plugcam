//! H.264 or H.265 → NV12 with the decoders built into Windows (Media Foundation
//! `CMSH264DecoderMFT` and `CLSID_MSH265DecoderMFT`), in low-latency mode so every access unit
//! comes out as soon as it goes in.
//!
//! The decoder runs on the GPU (DXVA through Direct3D 11) when it can: decoding 1080p on the
//! CPU costs about 25 ms of processor time per frame, most of what streaming costs at all.
//! Decoded pictures are copied back into system memory for the frame converter. Without a
//! usable GPU it decodes on the CPU, and for a while after the GPU decoder failed.
//!
//! COM objects here are bound to the thread that created the decoder.

use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::core::{GUID, Interface};

use crate::frame::{ColorInfo, Nv12Frame, Prescale};
use crate::scrcpy::protocol::Codec;

/// When each codec's GPU decoder last failed. Decoders opened within `GPU_RETRY` of that stay
/// on the CPU for that codec only, so a broken driver costs one reconnect, a passing GPU reset
/// is not for good, and an HEVC failure never forces H.264 onto the CPU.
static GPU_FAILED_AT: Mutex<GpuCooldown> = Mutex::new(GpuCooldown::new());
static HEVC_SUPPORTED: OnceLock<bool> = OnceLock::new();
const GPU_RETRY: Duration = Duration::from_secs(10 * 60);

struct GpuCooldown {
    failed_at: [Option<Instant>; 2],
}

impl GpuCooldown {
    const fn new() -> Self {
        Self { failed_at: [None, None] }
    }

    const fn slot(codec: Codec) -> usize {
        match codec {
            Codec::H264 => 0,
            Codec::H265 => 1,
        }
    }

    fn failed_recently(&self, codec: Codec, now: Instant) -> bool {
        self.failed_at[Self::slot(codec)].is_some_and(|t| now.saturating_duration_since(t) < GPU_RETRY)
    }

    fn record(&mut self, codec: Codec, now: Instant) {
        self.failed_at[Self::slot(codec)] = Some(now);
    }
}

fn gpu_failed_recently(codec: Codec) -> bool {
    GPU_FAILED_AT.lock().unwrap().failed_recently(codec, Instant::now())
}

fn gpu_failed(codec: Codec) {
    GPU_FAILED_AT.lock().unwrap().record(codec, Instant::now());
}

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("Media Foundation: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("decoder produced no NV12 output type")]
    NoNv12,
    #[error("the decoder rejected the {codec} input type: {source}")]
    BadInput { codec: &'static str, source: windows::core::Error },
    #[error("decoded buffer is {got} bytes, expected at least {want}")]
    ShortBuffer { got: u32, want: usize },
}

/// Output geometry negotiated with the decoder.
#[derive(Debug, Clone, Copy)]
struct OutputFormat {
    /// Coded size (height may be padded to a multiple of 16, e.g. 1088).
    coded_height: u32,
    stride: u32,
    /// Visible picture (display aperture).
    width: u32,
    height: u32,
    color: ColorInfo,
    buffer_size: u32,
    /// The decoder hands out its own samples (always so on the GPU).
    provides_samples: bool,
}

pub struct VideoDecoder {
    // Field order matters: COM objects must be released before `_runtime` shuts MF down.
    mft: IMFTransform,
    gpu: Option<Gpu>,
    output: Option<OutputFormat>,
    out_sample: Option<IMFSample>,
    prescale: Option<Prescale>,
    codec: Codec,
    _runtime: MfRuntime,
}

impl VideoDecoder {
    /// `width`/`height` come from the scrcpy session packet; the decoder confirms or corrects them.
    /// Uses the GPU unless it failed recently or `PLUGCAM_SOFTWARE_DECODE` is set.
    pub fn new(codec: Codec, width: u32, height: u32) -> Result<Self, DecodeError> {
        let software = gpu_failed_recently(codec) || std::env::var_os("PLUGCAM_SOFTWARE_DECODE").is_some();
        if !software {
            match Self::open(codec, width, height, true) {
                // Without a usable device `open` already fell back to the CPU.
                Ok(d) => return Ok(d),
                Err(e) => {
                    log::warn!("GPU {} decoder: {e}; decoding on the CPU", codec.as_str());
                    gpu_failed(codec);
                }
            }
        }
        Self::open(codec, width, height, false)
    }

    /// True when Media Foundation has a decoder for `codec` on this PC (probed once).
    pub fn supports(codec: Codec) -> bool {
        match codec {
            Codec::H264 => true,
            Codec::H265 => *HEVC_SUPPORTED.get_or_init(|| {
                let Ok(runtime) = MfRuntime::start() else { return false };
                let ok = create_mft(Codec::H265).is_ok();
                drop(runtime);
                ok
            }),
        }
    }

    /// True when pictures are decoded on the GPU.
    pub fn is_hardware(&self) -> bool {
        self.gpu.is_some()
    }

    /// Size of the pictures coming out, once known.
    pub fn picture_size(&self) -> Option<(u32, u32)> {
        self.output.map(|f| (f.width, f.height))
    }

    /// Crop and scale the next pictures on the GPU before they are read back; such pictures
    /// come out with `prescaled` set. Ignored when decoding on the CPU (the frame converter
    /// does it then) or when the GPU cannot.
    pub fn set_prescale(&mut self, prescale: Option<Prescale>) {
        self.prescale = prescale;
    }

    fn open(codec: Codec, width: u32, height: u32, use_gpu: bool) -> Result<Self, DecodeError> {
        let runtime = MfRuntime::start()?;
        unsafe {
            let mft = create_mft(codec)?;
            if let Ok(attrs) = mft.GetAttributes() {
                // Without this the decoder holds frames back for B-frame reordering.
                attrs.SetUINT32(&CODECAPI_AVLowLatencyMode, 1)?;
            }
            // The device manager has to be set before the media types.
            let gpu = if use_gpu {
                match Gpu::attach(&mft) {
                    Ok(gpu) => Some(gpu),
                    Err(e) => {
                        log::info!("no GPU decoding: {e}");
                        None
                    }
                }
            } else {
                None
            };

            // The byte stream from the phone is Annex B; both subtypes accept it, but which
            // one a decoder takes varies.
            let mut last_err = None;
            for subtype in input_subtypes(codec) {
                let input = MFCreateMediaType()?;
                input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                input.SetGUID(&MF_MT_SUBTYPE, subtype)?;
                input.SetUINT64(&MF_MT_FRAME_SIZE, (width as u64) << 32 | height as u64)?;
                input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                match mft.SetInputType(0, &input, 0) {
                    Ok(()) => {
                        last_err = None;
                        break;
                    }
                    Err(e) => last_err = Some(e),
                }
            }
            if let Some(source) = last_err {
                return Err(DecodeError::BadInput { codec: codec.as_str(), source });
            }

            let mut decoder = Self { mft, gpu, output: None, out_sample: None, prescale: None, codec, _runtime: runtime };
            decoder.negotiate_output()?;
            decoder.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            decoder.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
            log::info!("decoding on the {}", if decoder.gpu.is_some() { "GPU" } else { "CPU" });
            Ok(decoder)
        }
    }

    /// Feeds one Annex B access unit (a frame, or SPS/PPS) and calls `on_frame` for every
    /// picture that comes out. With low-latency mode that is normally the frame just fed.
    pub fn decode(&mut self, data: &[u8], pts_us: u64, on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        let result = self.feed(data, pts_us, on_frame);
        if result.is_err() && self.gpu.is_some() {
            log::warn!(
                "GPU {} decoder failed; the next {} sessions decode on the CPU for a while",
                self.codec.as_str(),
                self.codec.as_str()
            );
            gpu_failed(self.codec);
        }
        result
    }

    fn feed(&mut self, data: &[u8], pts_us: u64, on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        let sample = input_sample(data, pts_us)?;
        loop {
            match unsafe { self.mft.ProcessInput(0, &sample, 0) } {
                Ok(()) => break,
                // Its queue is full: take pictures out, then retry.
                Err(e) if e.code() == MF_E_NOTACCEPTING => self.drain(on_frame)?,
                Err(e) => return Err(e.into()),
            }
        }
        self.drain(on_frame)
    }

    fn drain(&mut self, on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        loop {
            let fmt = self.output.ok_or(DecodeError::NoNv12)?;
            let out_sample = if fmt.provides_samples {
                None
            } else {
                Some(match &self.out_sample {
                    Some(s) => {
                        // A reused buffer must look empty, or the decoder fails with
                        // "CopyDecodedFrame failed" on the second picture.
                        unsafe { s.GetBufferByIndex(0)?.SetCurrentLength(0)? };
                        s.clone()
                    }
                    None => {
                        let s = unsafe { MFCreateSample()? };
                        unsafe { s.AddBuffer(&MFCreateMemoryBuffer(fmt.buffer_size)?)? };
                        self.out_sample = Some(s.clone());
                        s
                    }
                })
            };
            let mut buffers = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: 0,
                pSample: ManuallyDrop::new(out_sample),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut status = 0u32;
            let result = unsafe { self.mft.ProcessOutput(0, &mut buffers, &mut status) };
            let sample = unsafe { ManuallyDrop::take(&mut buffers[0].pSample) };
            drop(unsafe { ManuallyDrop::take(&mut buffers[0].pEvents) });

            log::trace!("ProcessOutput: {:?} status {status} sample {}", result.as_ref().map_err(|e| e.code()), sample.is_some());
            match result {
                Ok(()) => {
                    if let Some(sample) = sample {
                        self.emit(&sample, on_frame)?;
                    }
                }
                Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    log::debug!("decoder stream change");
                    self.negotiate_output()?;
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn emit(&mut self, sample: &IMFSample, on_frame: &mut dyn FnMut(&Nv12Frame)) -> Result<(), DecodeError> {
        let fmt = self.output.ok_or(DecodeError::NoNv12)?;
        let buffer = unsafe { sample.GetBufferByIndex(0)? };
        if let (Some(gpu), Ok(surface)) = (self.gpu.as_mut(), buffer.cast::<IMFDXGIBuffer>()) {
            return gpu.read_back(&surface, fmt, self.prescale, on_frame);
        }

        // The UV plane starts after the coded (padded) height, but converters want planes
        // that are exactly as tall as the visible picture.
        let stride = fmt.stride as usize;
        let uv_start = stride * fmt.coded_height as usize;
        let y_len = stride * fmt.height as usize;
        let uv_len = stride * (fmt.height as usize).div_ceil(2);
        let want = uv_start + uv_len;
        unsafe {
            let buffer = sample.ConvertToContiguousBuffer()?;
            let mut ptr = std::ptr::null_mut();
            let mut len = 0u32;
            buffer.Lock(&mut ptr, None, Some(&mut len))?;
            if (len as usize) < want {
                buffer.Unlock()?;
                return Err(DecodeError::ShortBuffer { got: len, want });
            }
            let data = std::slice::from_raw_parts(ptr, len as usize);
            on_frame(&Nv12Frame {
                width: fmt.width,
                height: fmt.height,
                y: &data[..y_len],
                y_stride: fmt.stride,
                uv: &data[uv_start..uv_start + uv_len],
                uv_stride: fmt.stride,
                color: fmt.color,
                prescaled: false,
            });
            buffer.Unlock()?;
        }
        Ok(())
    }

    /// Picks NV12 among the decoder's output types and reads its geometry and colorimetry.
    fn negotiate_output(&mut self) -> Result<(), DecodeError> {
        self.out_sample = None;
        for i in 0.. {
            let Ok(t) = (unsafe { self.mft.GetOutputAvailableType(0, i) }) else { break };
            if unsafe { t.GetGUID(&MF_MT_SUBTYPE)? } != MFVideoFormat_NV12 {
                continue;
            }
            unsafe { self.mft.SetOutputType(0, &t, 0)? };
            let size = unsafe { t.GetUINT64(&MF_MT_FRAME_SIZE)? };
            let (coded_width, coded_height) = ((size >> 32) as u32, size as u32);
            let stride = unsafe { t.GetUINT32(&MF_MT_DEFAULT_STRIDE) }
                .map(|s| (s as i32).unsigned_abs())
                .unwrap_or(coded_width);

            let mut area = MFVideoArea::default();
            let aperture = unsafe {
                let bytes = std::slice::from_raw_parts_mut(&mut area as *mut _ as *mut u8, size_of::<MFVideoArea>());
                t.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, bytes, None)
            };
            let (width, height) = match aperture {
                Ok(()) if area.Area.cx > 0 && area.Area.cy > 0 => (area.Area.cx as u32, area.Area.cy as u32),
                _ => (coded_width, coded_height),
            };

            let full_range = unsafe { t.GetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE) } != Ok(MFNominalRange_16_235.0 as u32);
            let bt709 = is_bt709(self.codec, height, unsafe { t.GetUINT32(&MF_MT_YUV_MATRIX) }.ok());
            let info = unsafe { self.mft.GetOutputStreamInfo(0)? };
            log::debug!("output stream info: flags {:#x}, size {}, alignment {}", info.dwFlags, info.cbSize, info.cbAlignment);
            let provides_samples = info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;

            let fmt = OutputFormat {
                coded_height,
                stride,
                width,
                height,
                color: ColorInfo { full_range, bt709 },
                buffer_size: info.cbSize,
                provides_samples,
            };
            log::info!(
                "decoder output: {width}x{height} (coded {coded_width}x{coded_height}, stride {stride}, buffer {}), {:?}",
                fmt.buffer_size,
                fmt.color
            );
            self.output = Some(fmt);
            return Ok(());
        }
        Err(DecodeError::NoNv12)
    }
}

/// The Direct3D 11 device the decoder works on, and a texture to read pictures back through.
struct Gpu {
    context: ID3D11DeviceContext,
    staging: Option<(ID3D11Texture2D, D3D11_TEXTURE2D_DESC)>,
    /// Crops and scales pictures before they are read back; made on first use.
    scaler: Option<Scaler>,
    /// The video processor failed once; do not try again with this decoder.
    scaler_failed: bool,
    device: ID3D11Device,
    _manager: IMFDXGIDeviceManager,
}

impl Gpu {
    fn attach(mft: &IMFTransform) -> windows::core::Result<Self> {
        unsafe {
            let aware = mft.GetAttributes()?.GetUINT32(&MF_SA_D3D11_AWARE).unwrap_or(0);
            if aware == 0 {
                return Err(windows::core::Error::new(windows::Win32::Foundation::E_NOTIMPL, "decoder is not D3D11-aware"));
            }
            let (mut device, mut context) = (None, None);
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let (device, context) = (device.unwrap(), context.unwrap());
            // The decoder uses the device from its own threads too.
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);

            let (mut token, mut manager) = (0u32, None);
            MFCreateDXGIDeviceManager(&mut token, &mut manager)?;
            let manager = manager.unwrap();
            manager.ResetDevice(&device, token)?;
            mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, manager.as_raw() as usize)?;
            Ok(Self { context, staging: None, scaler: None, scaler_failed: false, device, _manager: manager })
        }
    }

    /// Copies a decoded picture into system memory and hands it to `on_frame`, cropped and
    /// scaled first when `prescale` asks for it.
    fn read_back(
        &mut self,
        surface: &IMFDXGIBuffer,
        mut fmt: OutputFormat,
        prescale: Option<Prescale>,
        on_frame: &mut dyn FnMut(&Nv12Frame),
    ) -> Result<(), DecodeError> {
        unsafe {
            let mut texture: Option<ID3D11Texture2D> = None;
            surface.GetResource(&ID3D11Texture2D::IID, &mut texture as *mut _ as *mut *mut c_void)?;
            let mut texture = texture.ok_or(DecodeError::NoNv12)?;
            let mut index = surface.GetSubresourceIndex()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);

            let fits = |p: &Prescale| p.x + p.width <= fmt.width && p.y + p.height <= fmt.height;
            let mut prescaled = false;
            if let Some(p) = prescale.filter(fits).filter(|_| !self.scaler_failed) {
                match self.scale(&texture, index, &desc, fmt.color, p) {
                    Ok(scaled) => {
                        texture = scaled;
                        index = 0;
                        texture.GetDesc(&mut desc);
                        (fmt.width, fmt.height) = (p.out_width, p.out_height);
                        prescaled = true;
                    }
                    Err(e) => {
                        // The frame converter crops on the CPU instead.
                        log::warn!("GPU video processor: {e}; cropping on the CPU");
                        self.scaler_failed = true;
                        self.scaler = None;
                    }
                }
            }

            let reuse = self.staging.as_ref().is_some_and(|(_, d)| (d.Width, d.Height, d.Format) == (desc.Width, desc.Height, desc.Format));
            if !reuse {
                let staging_desc = D3D11_TEXTURE2D_DESC {
                    MipLevels: 1,
                    ArraySize: 1,
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                    ..desc
                };
                let mut staging = None;
                self.device.CreateTexture2D(&staging_desc, None, Some(&mut staging))?;
                log::debug!("GPU picture: {}x{} {:?}", desc.Width, desc.Height, desc.Format);
                self.staging = Some((staging.unwrap(), staging_desc));
            }
            let (staging, staging_desc) = self.staging.as_ref().unwrap();

            self.context.CopySubresourceRegion(staging, 0, 0, 0, 0, &texture, index, None);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            // The picture must fit the texture, or the slices below would reach past the mapping.
            let fits = fmt.width <= staging_desc.Width && fmt.height <= staging_desc.Height && mapped.RowPitch >= fmt.width;
            if !fits || mapped.pData.is_null() {
                self.context.Unmap(staging, 0);
                let texture_bytes = mapped.RowPitch * staging_desc.Height * 3 / 2;
                return Err(DecodeError::ShortBuffer { got: texture_bytes, want: fmt.width as usize * fmt.height as usize * 3 / 2 });
            }
            // NV12 in one mapping: the Y rows of the whole texture, then the UV rows.
            let pitch = mapped.RowPitch as usize;
            let uv_start = pitch * staging_desc.Height as usize;
            let y_len = pitch * fmt.height as usize;
            let uv_len = pitch * (fmt.height as usize).div_ceil(2);
            let data = std::slice::from_raw_parts(mapped.pData as *const u8, uv_start + uv_len);
            on_frame(&Nv12Frame {
                width: fmt.width,
                height: fmt.height,
                y: &data[..y_len],
                y_stride: pitch as u32,
                uv: &data[uv_start..],
                uv_stride: pitch as u32,
                color: fmt.color,
                prescaled,
            });
            self.context.Unmap(staging, 0);
        }
        Ok(())
    }
}

/// The Direct3D 11 video processor set up for one input size, crop and output size.
struct Scaler {
    key: (u32, u32, DXGI_FORMAT, Prescale, ColorInfo),
    video: ID3D11VideoContext,
    processor: ID3D11VideoProcessor,
    enumerator: ID3D11VideoProcessorEnumerator,
    output: ID3D11Texture2D,
    output_view: ID3D11VideoProcessorOutputView,
    /// Input views of the decoder's surfaces it has seen: the decoder cycles through a small
    /// pool, so after the first few frames no view is made per frame.
    inputs: Vec<(ID3D11Texture2D, u32, ID3D11VideoProcessorInputView)>,
}

impl Gpu {
    /// Crops and scales subresource `index` of `texture` into the scaler's output texture
    /// on the GPU's video engine.
    unsafe fn scale(
        &mut self,
        texture: &ID3D11Texture2D,
        index: u32,
        desc: &D3D11_TEXTURE2D_DESC,
        color: ColorInfo,
        p: Prescale,
    ) -> windows::core::Result<ID3D11Texture2D> {
        unsafe {
            let key = (desc.Width, desc.Height, desc.Format, p, color);
            if self.scaler.as_ref().is_none_or(|s| s.key != key) {
                self.scaler = None;
                self.scaler = Some(self.new_scaler(key)?);
            }
            let s = self.scaler.as_mut().unwrap();
            let cached = s.inputs.iter().find(|(t, i, _)| t == texture && *i == index).map(|(_, _, v)| v.clone());
            let input = match cached {
                Some(v) => v,
                None => {
                    let view_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                        FourCC: 0,
                        ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                        Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPIV { MipSlice: 0, ArraySlice: index } },
                    };
                    let video_device: ID3D11VideoDevice = self.device.cast()?;
                    let mut view = None;
                    video_device.CreateVideoProcessorInputView(texture, &s.enumerator, &view_desc, Some(&mut view))?;
                    let view = view.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_POINTER))?;
                    if s.inputs.len() >= 64 {
                        s.inputs.clear(); // the decoder moved on to new surfaces
                    }
                    s.inputs.push((texture.clone(), index, view.clone()));
                    view
                }
            };
            let input = Some(input);
            let stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                pInputSurface: ManuallyDrop::new(input),
                ..Default::default()
            };
            let mut streams = [stream];
            let result = s.video.VideoProcessorBlt(&s.processor, &s.output_view, 0, &streams);
            drop(ManuallyDrop::take(&mut streams[0].pInputSurface));
            result?;
            Ok(s.output.clone())
        }
    }

    unsafe fn new_scaler(&self, key: (u32, u32, DXGI_FORMAT, Prescale, ColorInfo)) -> windows::core::Result<Scaler> {
        let (in_width, in_height, format, p, color) = key;
        unsafe {
            let video_device: ID3D11VideoDevice = self.device.cast()?;
            let video: ID3D11VideoContext = self.context.cast()?;
            let content = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputWidth: in_width,
                InputHeight: in_height,
                OutputWidth: p.out_width,
                OutputHeight: p.out_height,
                Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
                ..Default::default()
            };
            let enumerator = video_device.CreateVideoProcessorEnumerator(&content)?;
            let processor = video_device.CreateVideoProcessor(&enumerator, 0)?;

            let out_desc = D3D11_TEXTURE2D_DESC {
                Width: p.out_width,
                Height: p.out_height,
                MipLevels: 1,
                ArraySize: 1,
                Format: format,
                SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut output = None;
            self.device.CreateTexture2D(&out_desc, None, Some(&mut output))?;
            let output = output.unwrap();
            let view_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 } },
            };
            let mut output_view = None;
            video_device.CreateVideoProcessorOutputView(&output, &enumerator, &view_desc, Some(&mut output_view))?;

            // Same YUV in and out, so the video processor only crops and scales; no
            // deinterlacing, denoising or other "enhancements".
            // D3D11_VIDEO_PROCESSOR_COLOR_SPACE bits: Usage, RGB_Range, YCbCr_Matrix (1 = BT.709),
            // YCbCr_xvYCC, Nominal_Range (2 bits: 1 = 16-235, 2 = 0-255).
            let space = D3D11_VIDEO_PROCESSOR_COLOR_SPACE {
                _bitfield: (color.bt709 as u32) << 2 | (if color.full_range { 2 } else { 1 }) << 4,
            };
            video.VideoProcessorSetStreamFrameFormat(&processor, 0, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
            video.VideoProcessorSetStreamColorSpace(&processor, 0, &space);
            video.VideoProcessorSetOutputColorSpace(&processor, &space);
            video.VideoProcessorSetStreamAutoProcessingMode(&processor, 0, false);
            let source = RECT { left: p.x as i32, top: p.y as i32, right: (p.x + p.width) as i32, bottom: (p.y + p.height) as i32 };
            let dest = RECT { left: 0, top: 0, right: p.out_width as i32, bottom: p.out_height as i32 };
            video.VideoProcessorSetStreamSourceRect(&processor, 0, true, Some(&source));
            video.VideoProcessorSetStreamDestRect(&processor, 0, true, Some(&dest));
            video.VideoProcessorSetOutputTargetRect(&processor, true, Some(&dest));
            log::info!("GPU crop: {}x{} at {},{} of {in_width}x{in_height} -> {}x{}", p.width, p.height, p.x, p.y, p.out_width, p.out_height);
            Ok(Scaler { key, video, processor, enumerator, output, output_view: output_view.unwrap(), inputs: Vec::new() })
        }
    }
}

/// The Media Foundation decoder for `codec`.
fn create_mft(codec: Codec) -> windows::core::Result<IMFTransform> {
    unsafe {
        match codec {
            Codec::H264 => CoCreateInstance(&CMSH264DecoderMFT, None, CLSCTX_INPROC_SERVER),
            // The HEVC decoder (the "HEVC video extensions") registers per machine and version,
            // so first try the known CLSID, then ask Media Foundation for one that eats HEVC.
            Codec::H265 => CoCreateInstance(&CLSID_MSH265DecoderMFT, None, CLSCTX_INPROC_SERVER)
                .or_else(|_| find_decoder(MFVideoFormat_HEVC))
                .or_else(|_| find_decoder(MFVideoFormat_HEVC_ES)),
        }
    }
}

/// The first registered video decoder MFT that accepts `subtype`, whatever its CLSID.
unsafe fn find_decoder(subtype: GUID) -> windows::core::Result<IMFTransform> {
    unsafe {
        let input = MFT_REGISTER_TYPE_INFO { guidMajorType: MFMediaType_Video, guidSubtype: subtype };
        let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        // Synchronous and local MFTs only: the ProcessInput/ProcessOutput loop cannot drive an
        // async or hardware MFT. Sorted so the preferred one comes first.
        let flags = MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_LOCALMFT | MFT_ENUM_FLAG_SORTANDFILTER;
        MFTEnumEx(MFT_CATEGORY_VIDEO_DECODER, flags, Some(&input), None, &mut activates, &mut count)?;
        let mut found = Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "no decoder for this codec"));
        for i in 0..count {
            // Take every activation, so the ones not tried are released too.
            let activate = (*activates.add(i as usize)).take();
            if found.is_err()
                && let Some(a) = activate
            {
                found = a.ActivateObject::<IMFTransform>();
            }
        }
        CoTaskMemFree(Some(activates as *const c_void));
        found
    }
}

/// Resolves the YUV matrix from `MF_MT_YUV_MATRIX`. The Microsoft HEVC decoder omits the
/// attribute (or reports `Unknown`), where HD HEVC is filmed in BT.709; H.264 keeps BT.601.
fn is_bt709(codec: Codec, height: u32, matrix: Option<u32>) -> bool {
    match matrix {
        Some(m) if m == MFVideoTransferMatrix_BT709.0 as u32 => true,
        Some(m) if m != MFVideoTransferMatrix_Unknown.0 as u32 => false,
        _ => codec == Codec::H265 && height >= 720,
    }
}

/// Input subtypes to try for `codec`, in order: the stream is Annex B either way.
fn input_subtypes(codec: Codec) -> &'static [GUID] {
    match codec {
        Codec::H264 => &[MFVideoFormat_H264],
        Codec::H265 => &[MFVideoFormat_HEVC, MFVideoFormat_HEVC_ES],
    }
}

fn input_sample(data: &[u8], pts_us: u64) -> windows::core::Result<IMFSample> {
    unsafe {
        let buffer = MFCreateMemoryBuffer(data.len() as u32)?;
        let mut ptr = std::ptr::null_mut();
        buffer.Lock(&mut ptr, None, None)?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(data.len() as u32)?;
        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime(pts_us as i64 * 10)?; // 100 ns units
        Ok(sample)
    }
}

/// COM + Media Foundation for the lifetime of a decoder.
struct MfRuntime {
    com: bool,
}

impl MfRuntime {
    fn start() -> windows::core::Result<Self> {
        // S_FALSE (already initialized) still needs a matching CoUninitialize;
        // RPC_E_CHANGED_MODE (thread is STA) does not, and MF works there too.
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        if let Err(e) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_LITE) } {
            if com {
                unsafe { CoUninitialize() };
            }
            return Err(e);
        }
        Ok(Self { com })
    }
}

impl Drop for MfRuntime {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            if self.com {
                CoUninitialize();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_cooldown_is_scoped_per_codec_and_expires() {
        let mut cooldown = GpuCooldown::new();
        let t0 = Instant::now();
        cooldown.record(Codec::H265, t0);
        assert!(cooldown.failed_recently(Codec::H265, t0 + Duration::from_secs(1)));
        assert!(!cooldown.failed_recently(Codec::H264, t0 + Duration::from_secs(1)));
        assert!(!cooldown.failed_recently(Codec::H265, t0 + GPU_RETRY));
    }

    #[test]
    fn untagged_bt709_fallback_applies_only_to_hd_hevc() {
        let bt709 = Some(MFVideoTransferMatrix_BT709.0 as u32);
        let bt601 = Some(MFVideoTransferMatrix_BT601.0 as u32);
        let unknown = Some(MFVideoTransferMatrix_Unknown.0 as u32);
        let smpte240 = Some(MFVideoTransferMatrix_SMPTE240M.0 as u32);
        assert!(is_bt709(Codec::H265, 1080, None));
        assert!(is_bt709(Codec::H265, 720, unknown));
        assert!(!is_bt709(Codec::H265, 480, None));
        assert!(!is_bt709(Codec::H265, 1080, bt601));
        assert!(!is_bt709(Codec::H265, 1080, smpte240));
        assert!(is_bt709(Codec::H264, 480, bt709));
        assert!(!is_bt709(Codec::H264, 1080, None));
        assert!(!is_bt709(Codec::H264, 1080, unknown));
    }

    /// Not run by default: it probes this PC's decoders. Run with `cargo test -- --ignored`.
    #[test]
    #[ignore = "probes the decoders of this PC"]
    fn reports_which_codecs_this_pc_decodes() {
        println!("h264: {}", VideoDecoder::supports(Codec::H264));
        println!("h265: {}", VideoDecoder::supports(Codec::H265));
    }
}
