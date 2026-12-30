//! 画面の映像を、1枚ずつ受け取る。

use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gstreamer::prelude::*;
use gstreamer::{ClockTime, MessageType, Pipeline, State};
use gstreamer_app::AppSink;
use gtk::glib::object::Cast as _;
use shoclip_core::geometry::Rect;
use shoclip_core::trouble::Trouble;

use crate::cast::{Cast, Cursor};
use crate::monitors::{self, Monitor};
use crate::picture::{CAPS, Picture, failed};
use crate::pixels::{Part, View};

/// 撮り始めてから、最初の1枚が届くまで待つ長さ。
pub(crate) const FIRST_LIMIT: Duration = Duration::from_secs(10);

pub(crate) struct Source {
    pipeline: Pipeline,
    sink: AppSink,
    monitor: Monitor,
    /// 片付ける順に置く。映像を止めてから、受け取る口を閉じる
    _remote: OwnedFd,
    _cast: Cast,
}

/// GStreamer を使えるようにする。
pub(crate) fn ready() -> Result<(), Trouble> {
    static READY: OnceLock<Result<(), Trouble>> = OnceLock::new();
    READY
        .get_or_init(|| gstreamer::init().map_err(|error| Trouble::Os(error.to_string())))
        .clone()
}

impl Source {
    pub fn open(display: u32, cursor: Cursor) -> Result<Self, Trouble> {
        ready()?;
        let monitor = monitors::find(display).ok_or(Trouble::NoScreen)?;
        let (cast, stream) = Cast::of(&monitor, cursor)?;
        let remote = cast.remote()?;
        // 動いた範囲を撮り直せるように、最後の1枚を持ち続ける。その分、受け皿を多めに頼む。
        let text = format!(
            "pipewiresrc fd={} path={} min-buffers=8 do-timestamp=true on-disconnect=eos \
             ! videoconvert ! appsink name=sink sync=false max-buffers=1 drop=true caps={CAPS}",
            remote.as_raw_fd(),
            stream.node,
        );
        let pipeline = gstreamer::parse::launch(&text)
            .map_err(failed)?
            .downcast::<Pipeline>()
            .map_err(|_| Trouble::Unsupported)?;
        let sink = pipeline
            .by_name("sink")
            .and_then(|sink| sink.downcast::<AppSink>().ok())
            .ok_or(Trouble::Unsupported)?;
        let source = Self {
            pipeline,
            sink,
            monitor,
            _remote: remote,
            _cast: cast,
        };
        source.pipeline.set_state(State::Playing).map_err(failed)?;
        Ok(source)
    }

    /// `wait` の間に届いた、いちばん新しい1枚。
    pub fn next(&self, wait: Duration) -> Option<Picture> {
        let wait = ClockTime::try_from(wait).ok()?;
        Picture::new(self.sink.try_pull_sample(wait)?)
    }

    /// 最初の1枚が届くまで待つ。
    pub fn first(&self) -> Result<Picture, Trouble> {
        let until = Instant::now() + FIRST_LIMIT;
        while Instant::now() < until {
            if let Some(picture) = self.next(Duration::from_millis(100)) {
                return Ok(picture);
            }
            if self.is_over() {
                break;
            }
        }
        Err(Trouble::NoPicture)
    }

    /// `picture` の、`region`（ディスプレイの中のポイント）に当たる所を見せる。
    pub fn show<T>(
        &self,
        picture: &Picture,
        region: Rect,
        look: impl FnOnce(View<'_>) -> T,
    ) -> Result<T, Trouble> {
        picture.show(|view| {
            let size = (view.width, view.height);
            look(view.cut(part(region, self.monitor.place, size)))
        })
    }

    /// 映像が終わったか。上のバーの共有の印から止めたときや、ディスプレイを抜いたときに終わる。
    pub fn is_over(&self) -> bool {
        let bus = self.pipeline.bus();
        let ended = bus.and_then(|bus| bus.pop_filtered(&[MessageType::Eos, MessageType::Error]));
        if let Some(ended) = &ended {
            eprintln!("画面の映像が終わりました: {:?}", ended.view());
        }
        ended.is_some()
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(State::Null);
    }
}

/// 拡大率は GTK と映像とで違うことがある。割合で直せば、どちらでも合う。
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn part(region: Rect, monitor: Rect, (width, height): (usize, usize)) -> Part {
    let place = |at: f64, long: f64, pixels: usize| (at / long * pixels as f64).round() as usize;
    let (x, right) = (
        place(region.x, monitor.width, width),
        place(region.right(), monitor.width, width),
    );
    let (y, bottom) = (
        place(region.y, monitor.height, height),
        place(region.bottom(), monitor.height, height),
    );
    Part {
        x,
        y,
        width: right.saturating_sub(x),
        height: bottom.saturating_sub(y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_is_turned_into_pixels_of_the_stream() {
        let monitor = Rect::new(1536.0, 0.0, 1536.0, 864.0);
        let region = Rect::new(100.0, 50.0, 200.0, 100.0);
        let expected = Part {
            x: 125,
            y: 63,
            width: 250,
            height: 125,
        };
        // 125% に拡大した 1920×1080 の画面。
        assert_eq!(part(region, monitor, (1920, 1080)), expected);
        let whole = Rect::new(0.0, 0.0, 1536.0, 864.0);
        let all = part(whole, monitor, (3072, 1728));
        assert_eq!((all.x, all.y, all.width, all.height), (0, 0, 3072, 1728));
    }
}
