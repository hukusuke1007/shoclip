//! 撮った動画を、1枚ずつ取り出す。

use std::path::Path;

use gstreamer::prelude::*;
use gstreamer::{ClockTime, MessageType, Pipeline, SeekFlags, State};
use gstreamer_app::AppSink;
use shoclip_core::trouble::Trouble;

use crate::picture::{CAPS, Picture, failed};
use crate::pixels::Image;
use crate::source::ready;

/// 1枚を取り出すのを待つ長さ。
const LIMIT: ClockTime = ClockTime::from_seconds(20);

pub(crate) struct Film {
    pipeline: Pipeline,
    sink: AppSink,
    /// 全体の長さ
    pub seconds: f64,
}

impl Film {
    pub fn open(file: &Path) -> Result<Self, Trouble> {
        ready()?;
        let text = format!(
            "filesrc name=file ! decodebin ! videoconvert n-threads=2 \
             ! appsink name=sink sync=false max-buffers=2 caps={CAPS}"
        );
        let pipeline = gstreamer::parse::launch(&text)
            .map_err(failed)?
            .downcast::<Pipeline>()
            .map_err(|_| Trouble::Unsupported)?;
        let find = |name| pipeline.by_name(name).ok_or(Trouble::Unsupported);
        find("file")?.set_property("location", file);
        let sink = find("sink")?
            .downcast::<AppSink>()
            .map_err(|_| Trouble::Unsupported)?;
        let mut film = Self {
            pipeline,
            sink,
            seconds: 0.0,
        };
        // 1枚目まで読んだら、長さが分かる。
        film.pipeline.set_state(State::Paused).map_err(failed)?;
        film.settle()?;
        let long = film.pipeline.query_duration::<ClockTime>();
        film.seconds = long.ok_or(Trouble::Unsupported)?.seconds_f64();
        film.pipeline.set_state(State::Playing).map_err(failed)?;
        Ok(film)
    }

    /// 読み始めるか、飛び終わるのを待つ。
    fn settle(&self) -> Result<(), Trouble> {
        let ended = self.pipeline.bus().and_then(|bus| {
            bus.timed_pop_filtered(LIMIT, &[MessageType::AsyncDone, MessageType::Error])
        });
        match ended {
            Some(ended) if ended.type_() == MessageType::AsyncDone => Ok(()),
            _ => Err(Trouble::Os("撮った動画を読めませんでした".into())),
        }
    }

    /// 次に取り出すのを、`seconds` に出ている1枚にする。
    pub fn seek(&self, seconds: f64) -> Result<(), Trouble> {
        // 端数の丸めで、1つ前の画像になるのを避ける。
        let at = ClockTime::from_seconds_f64((seconds + 0.001).clamp(0.0, self.seconds));
        self.pipeline
            .seek_simple(SeekFlags::FLUSH | SeekFlags::ACCURATE, at)
            .map_err(failed)
    }

    /// 次の1枚。最後まで取り出したら `None`。
    pub fn next(&self) -> Result<Option<Picture>, Trouble> {
        if let Some(sample) = self.sink.try_pull_sample(LIMIT) {
            return Ok(Picture::new(sample));
        }
        if self.sink.is_eos() {
            Ok(None)
        } else {
            Err(Trouble::Os("撮った動画を最後まで読めませんでした".into()))
        }
    }

    /// `seconds` に出ている1枚。
    pub fn at(&self, seconds: f64) -> Result<Option<Image>, Trouble> {
        self.seek(seconds)?;
        self.next()?.map(|picture| picture.image()).transpose()
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(State::Null);
    }
}
