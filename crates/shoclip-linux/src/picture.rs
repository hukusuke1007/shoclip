//! GStreamer から届いた1枚の画像。

use gstreamer::{ClockTime, Sample};
use gstreamer_video::{VideoFormat, VideoFrameExt, VideoFrameRef, VideoInfo};
use shoclip_core::trouble::Trouble;

use crate::pixels::{Image, View};

/// 受け取る画像の形。
pub(crate) const CAPS: &str = "video/x-raw,format=BGRx";

pub(crate) struct Picture {
    sample: Sample,
    info: VideoInfo,
}

pub(crate) fn failed(error: impl ToString) -> Trouble {
    Trouble::Os(error.to_string())
}

impl Picture {
    pub fn new(sample: Sample) -> Option<Self> {
        let info = VideoInfo::from_caps(sample.caps()?).ok()?;
        (info.format() == VideoFormat::Bgrx).then_some(Self { sample, info })
    }

    /// 出す時刻（秒）。
    pub fn seconds(&self) -> f64 {
        let at = self.sample.buffer().and_then(|buffer| buffer.pts());
        at.unwrap_or(ClockTime::ZERO).seconds_f64()
    }

    /// 写さずに見せる。
    pub fn show<T>(&self, look: impl FnOnce(View<'_>) -> T) -> Result<T, Trouble> {
        let buffer = self.sample.buffer().ok_or(Trouble::NoPicture)?;
        let frame = VideoFrameRef::from_buffer_ref_readable(buffer, &self.info).map_err(failed)?;
        Ok(look(View {
            pixels: frame.plane_data(0).map_err(failed)?,
            stride: usize::try_from(frame.plane_stride()[0]).map_err(failed)?,
            width: frame.width() as usize,
            height: frame.height() as usize,
        }))
    }

    pub fn image(&self) -> Result<Image, Trouble> {
        self.show(|view| view.scaled(view.width, view.height))
    }
}
