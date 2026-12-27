use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use windows::core::{GUID, HSTRING, Interface};
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFSourceReader, MFCreateAttributes, MFCreateMediaType,
    MFCreateSourceReaderFromURL, MFMediaType_Video, MFSTARTUP_LITE, MFShutdown, MFStartup,
    MFVideoFormat_NV12, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS,
    MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
    MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READERF_ENDOFSTREAM,
    MF_SOURCE_READERF_ERROR, MF_VERSION,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Variant::VT_I8;

const VIDEO_STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const ALL_STREAMS: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
const HNS_PER_SECOND: u64 = 10_000_000;

/// Borrowed view of a single decoded NV12 frame valid for the duration of the lock callback.
pub struct VideoFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub y_stride: u32,
    pub uv_stride: u32,
    pub y_plane: &'a [u8],
    pub uv_plane: &'a [u8],
}

#[derive(Debug)]
pub enum VideoError {
    FileNotFound(String),
    Win32(windows::core::Error),
    InvalidFrameSize,
    StreamError,
}

impl fmt::Display for VideoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileNotFound(path) => write!(f, "video file not found: {path}"),
            Self::Win32(err) => write!(f, "Media Foundation error: {err}"),
            Self::InvalidFrameSize => write!(f, "video stream reported invalid zero dimensions"),
            Self::StreamError => write!(f, "Media Foundation reported a stream error while decoding"),
        }
    }
}

impl std::error::Error for VideoError {}

impl From<windows::core::Error> for VideoError {
    fn from(err: windows::core::Error) -> Self {
        Self::Win32(err)
    }
}

/// RAII guard for COM + Media Foundation initialization on the current thread.
struct MfSession {
    com_initialized: bool,
    mf_started: bool,
}

impl MfSession {
    fn start() -> Result<Self, VideoError> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let com_initialized = hr.is_ok();
        // RPC_E_CHANGED_MODE (0x80010106) means COM is already initialized with another
        // apartment model on this thread; we can still use Media Foundation normally.
        if hr.is_err() && hr.0 != -2147417850i32 {
            return Err(VideoError::Win32(windows::core::Error::from_hresult(hr)));
        }

        if let Err(err) = unsafe { MFStartup(MF_VERSION, MFSTARTUP_LITE) } {
            if com_initialized {
                unsafe {
                    CoUninitialize();
                }
            }
            return Err(VideoError::Win32(err));
        }

        Ok(Self {
            com_initialized,
            mf_started: true,
        })
    }
}

impl Drop for MfSession {
    fn drop(&mut self) {
        if self.mf_started {
            unsafe {
                let _ = MFShutdown();
            }
        }
        if self.com_initialized {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

/// Hardware-accelerated Media Foundation MP4 decoder outputting NV12 frames.
pub struct VideoDecoder {
    reader: IMFSourceReader,
    // Keep session alive strictly longer than `reader`.
    _session: MfSession,
    width: u32,
    height: u32,
    stride: u32,
    fps_num: u32,
    fps_den: u32,
    speed: f32,
    pts_origin_100ns: Option<i64>,
    wall_origin: Instant,
    next_frame_due: Instant,
}

impl VideoDecoder {
    /// Opens a local video file with Media Foundation hardware transforms enabled.
    pub fn open(path: &Path) -> Result<Self, VideoError> {
        if !path.is_file() {
            return Err(VideoError::FileNotFound(path.display().to_string()));
        }

        let session = MfSession::start()?;

        let mut attrs = None;
        unsafe {
            MFCreateAttributes(&mut attrs, 1)?;
        }
        let attrs = attrs.ok_or(VideoError::StreamError)?;
        unsafe {
            attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        }

        let url = HSTRING::from(path.as_os_str());
        let reader = unsafe { MFCreateSourceReaderFromURL(&url, &attrs)? };

        // Decode only the primary video stream so audio doesn't consume CPU/RAM.
        unsafe {
            reader.SetStreamSelection(ALL_STREAMS, false)?;
            reader.SetStreamSelection(VIDEO_STREAM, true)?;
        }

        // Request native hardware-friendly NV12 output.
        let target_type = unsafe { MFCreateMediaType()? };
        unsafe {
            target_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            target_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
            reader.SetCurrentMediaType(VIDEO_STREAM, None, &target_type)?;
        }

        let (width, height, stride, fps_num, fps_den) = read_video_format(&reader)?;
        let now = Instant::now();

        Ok(Self {
            reader,
            _session: session,
            width,
            height,
            stride,
            fps_num,
            fps_den,
            speed: 1.0,
            pts_origin_100ns: None,
            wall_origin: now,
            next_frame_due: now,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn fps(&self) -> f32 {
        if self.fps_den == 0 {
            30.0
        } else {
            self.fps_num as f32 / self.fps_den as f32
        }
    }

    /// Returns when the next decoded frame should be presented.
    pub fn next_frame_due(&self) -> Instant {
        self.next_frame_due
    }

    /// Updates playback speed multiplier (clamped to `0.1..=4.0`) and resets pacing smoothly.
    pub fn set_speed(&mut self, speed: f32) {
        let clamped = speed.clamp(0.1, 4.0);
        if (self.speed - clamped).abs() > 0.001 {
            self.speed = clamped;
            self.pts_origin_100ns = None;
            self.wall_origin = Instant::now();
            self.next_frame_due = self.wall_origin;
        }
    }

    /// Reads the next NV12 frame, invoking `on_frame` while the Media Foundation buffer
    /// is locked (zero intermediate CPU copy). Automatically loops at end-of-stream.
    pub fn read_next_frame<F>(&mut self, mut on_frame: F) -> Result<bool, VideoError>
    where
        F: FnMut(VideoFrame<'_>),
    {
        let mut looped_once = false;

        for _ in 0..8 {
            let mut flags = 0u32;
            let mut timestamp_100ns = 0i64;
            let mut sample = None;

            unsafe {
                self.reader.ReadSample(
                    VIDEO_STREAM,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut timestamp_100ns),
                    Some(&mut sample),
                )?;
            }

            if (flags & MF_SOURCE_READERF_ERROR.0 as u32) != 0 {
                return Err(VideoError::StreamError);
            }

            if (flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32) != 0 {
                let (w, h, s, num, den) = read_video_format(&self.reader)?;
                self.width = w;
                self.height = h;
                self.stride = s;
                self.fps_num = num;
                self.fps_den = den;
            }

            if (flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                if looped_once {
                    return Ok(false);
                }
                looped_once = true;
                self.seek_to_start()?;
                continue;
            }

            let Some(sample) = sample else {
                continue;
            };

            self.update_frame_pacing(timestamp_100ns);

            let width = self.width;
            let height = self.height;
            let default_stride = self.stride;

            // Prefer IMF2DBuffer::Lock2D for exact hardware decoder pitch; fall back to
            // contiguous buffer lock when the sample isn't backed by a 2D surface.
            let delivered = unsafe {
                if let Ok(buffer) = sample.GetBufferByIndex(0) {
                    if let Ok(buf2d) = buffer.cast::<IMF2DBuffer>() {
                        let mut scanline0 = std::ptr::null_mut();
                        let mut pitch = 0i32;
                        if buf2d.Lock2D(&mut scanline0, &mut pitch).is_ok()
                            && !scanline0.is_null()
                            && pitch > 0
                        {
                            let stride = (pitch as u32).max(width);
                            let y_len = (stride as usize) * (height as usize);
                            let uv_h = height.div_ceil(2);
                            let uv_len = (stride as usize) * (uv_h as usize);
                            let max_len = buf2d
                                .GetContiguousLength()
                                .unwrap_or((y_len + uv_len) as u32) as usize;
                            let uv_offset = compute_uv_offset(stride, height, max_len);

                            if uv_offset + uv_len <= max_len {
                                let y_plane = std::slice::from_raw_parts(scanline0, y_len);
                                let uv_plane =
                                    std::slice::from_raw_parts(scanline0.add(uv_offset), uv_len);
                                on_frame(VideoFrame {
                                    width,
                                    height,
                                    y_stride: stride,
                                    uv_stride: stride,
                                    y_plane,
                                    uv_plane,
                                });
                                let _ = buf2d.Unlock2D();
                                true
                            } else {
                                let _ = buf2d.Unlock2D();
                                false
                            }
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                }
            };

            if delivered {
                return Ok(true);
            }

            let buffer = unsafe { sample.ConvertToContiguousBuffer()? };
            unsafe {
                let mut ptr = std::ptr::null_mut();
                let mut cur_len = 0u32;
                buffer.Lock(&mut ptr, None, Some(&mut cur_len))?;

                if !ptr.is_null() {
                    let cur_len = cur_len as usize;
                    let stride = default_stride.max(width);
                    let y_len = (stride as usize) * (height as usize);
                    let uv_h = height.div_ceil(2);
                    let uv_len = (stride as usize) * (uv_h as usize);
                    let uv_offset = compute_uv_offset(stride, height, cur_len);

                    if uv_offset + uv_len <= cur_len {
                        let y_plane = std::slice::from_raw_parts(ptr, y_len);
                        let uv_plane = std::slice::from_raw_parts(ptr.add(uv_offset), uv_len);
                        on_frame(VideoFrame {
                            width,
                            height,
                            y_stride: stride,
                            uv_stride: stride,
                            y_plane,
                            uv_plane,
                        });
                    }
                }

                let _ = buffer.Unlock();
            }

            return Ok(true);
        }

        Ok(false)
    }

    fn seek_to_start(&mut self) -> Result<(), VideoError> {
        let zero = PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                    vt: VT_I8,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: PROPVARIANT_0_0_0 { hVal: 0 },
                }),
            },
        };
        let time_format = GUID::zeroed();
        unsafe {
            self.reader.SetCurrentPosition(&time_format, &zero)?;
        }
        // Reset pacing anchors so the new loop plays smoothly from frame 0.
        self.pts_origin_100ns = None;
        self.wall_origin = Instant::now();
        self.next_frame_due = self.wall_origin;
        Ok(())
    }

    fn update_frame_pacing(&mut self, timestamp_100ns: i64) {
        let now = Instant::now();
        let origin = match self.pts_origin_100ns {
            Some(pts) => pts,
            None => {
                self.pts_origin_100ns = Some(timestamp_100ns);
                self.wall_origin = now;
                timestamp_100ns
            }
        };

        let delta_100ns = timestamp_100ns.saturating_sub(origin).max(0) as f64;
        let scaled_ns = (delta_100ns * 100.0) / (self.speed.max(0.1) as f64);
        let target = self.wall_origin + Duration::from_nanos(scaled_ns as u64);

        // Guard against drift if the process was suspended or a frame arrived late.
        let frame_interval = self.default_frame_interval();
        if target + frame_interval < now {
            self.pts_origin_100ns = Some(timestamp_100ns);
            self.wall_origin = now;
            self.next_frame_due = now + frame_interval;
        } else {
            self.next_frame_due = target + frame_interval;
        }
    }

    fn default_frame_interval(&self) -> Duration {
        let base_ns = if self.fps_num == 0 || self.fps_den == 0 {
            HNS_PER_SECOND * 100 / 30
        } else {
            (1_000_000_000u64).saturating_mul(self.fps_den as u64) / (self.fps_num as u64)
        };
        let scaled = (base_ns as f64) / (self.speed.max(0.1) as f64);
        Duration::from_nanos((scaled as u64).max(4_000_000))
    }
}

fn read_video_format(reader: &IMFSourceReader) -> Result<(u32, u32, u32, u32, u32), VideoError> {
    let media_type = unsafe { reader.GetCurrentMediaType(VIDEO_STREAM)? };

    let frame_size = unsafe { media_type.GetUINT64(&MF_MT_FRAME_SIZE)? };
    let width = (frame_size >> 32) as u32;
    let height = (frame_size & 0xFFFF_FFFF) as u32;
    if width == 0 || height == 0 {
        return Err(VideoError::InvalidFrameSize);
    }

    let stride = unsafe { media_type.GetUINT32(&MF_MT_DEFAULT_STRIDE) }
        .map(|s| (s as i32).unsigned_abs())
        .unwrap_or(width)
        .max(width);

    let (fps_num, fps_den) = unsafe { media_type.GetUINT64(&MF_MT_FRAME_RATE) }
        .map(|rate| {
            let num = (rate >> 32) as u32;
            let den = (rate & 0xFFFF_FFFF) as u32;
            if num == 0 || den == 0 {
                (30, 1)
            } else {
                (num, den)
            }
        })
        .unwrap_or((30, 1));

    Ok((width, height, stride, fps_num, fps_den))
}

/// Computes the byte offset of the NV12 UV plane, handling 16-pixel macroblock-aligned
/// decoder surfaces (e.g. 1080p streams padded internally to 1088 rows).
fn compute_uv_offset(stride: u32, height: u32, buf_len: usize) -> usize {
    let aligned_h = (height + 15) & !15;
    let aligned_total = (stride as usize) * (aligned_h as usize) * 3 / 2;
    if aligned_h != height && buf_len == aligned_total {
        (stride as usize) * (aligned_h as usize)
    } else {
        (stride as usize) * (height as usize)
    }
}
