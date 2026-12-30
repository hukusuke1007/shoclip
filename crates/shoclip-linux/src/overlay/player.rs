//! 知らせの中での再生。

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gstreamer::prelude::*;
use gstreamer::{ClockTime, Pipeline, SeekFlags, State};
use gstreamer_app::AppSink;
use gtk::cairo::ImageSurface;
use gtk::glib::{self, ControlFlow, SourceId};
use shoclip_core::trouble::Trouble;

use crate::picture::{CAPS, Picture, failed};
use crate::sheet::surface;
use crate::source::ready;

/// 終わりとみなす、残りの秒数。最後の1枚の時刻は、長さより少し前になる。
const REST: f64 = 0.05;
/// 次の1枚が来ているかを見る間隔。
const LOOK: Duration = Duration::from_millis(16);
/// 再生していないときに、頼んだ1枚を待つ回数。
const PATIENCE: u32 = 120;

struct Reel {
    pipeline: Pipeline,
    sink: AppSink,
}

impl Reel {
    fn open(file: &Path, (width, height): (i32, i32)) -> Result<Self, Trouble> {
        ready()?;
        let text = format!(
            "filesrc name=file ! decodebin ! videoconvert ! videoscale \
             ! appsink name=sink max-buffers=1 drop=true caps={CAPS},width={width},height={height}"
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
        pipeline.set_state(State::Paused).map_err(failed)?;
        Ok(Self { pipeline, sink })
    }

    fn turn(&self, plays: bool) {
        let to = if plays { State::Playing } else { State::Paused };
        let _ = self.pipeline.set_state(to);
    }

    fn seek(&self, seconds: f64) {
        let how = SeekFlags::FLUSH | SeekFlags::ACCURATE;
        let _ = self
            .pipeline
            .seek_simple(how, ClockTime::from_seconds_f64(seconds.max(0.0)));
    }

    /// 届いていれば、新しい1枚。
    fn next(&self) -> Option<ImageSurface> {
        let none = ClockTime::ZERO;
        let sample = self.sink.try_pull_sample(none);
        let sample = sample.or_else(|| self.sink.try_pull_preroll(none))?;
        surface(&Picture::new(sample)?.image().ok()?).ok()
    }
}

impl Drop for Reel {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(State::Null);
    }
}

/// 片付けると止まる。動画は、初めて押されてから読む。
pub(super) struct Player {
    file: PathBuf,
    pub seconds: f64,
    /// 映す大きさ（ピクセル）
    size: (i32, i32),
    reel: RefCell<Option<Reel>>,
    /// 映している1枚
    pub shown: RefCell<Option<ImageSurface>>,
    pub is_playing: Cell<bool>,
    /// 再生の位置（秒）
    pub at: Cell<f64>,
    looking: RefCell<Option<SourceId>>,
    waited: Cell<u32>,
}

impl Player {
    pub fn new(file: PathBuf, seconds: f64, size: (i32, i32)) -> Rc<Self> {
        Rc::new(Self {
            file,
            seconds: seconds.max(REST),
            size,
            reel: RefCell::new(None),
            shown: RefCell::new(None),
            is_playing: Cell::new(false),
            at: Cell::new(0.0),
            looking: RefCell::new(None),
            waited: Cell::new(0),
        })
    }

    /// ファイルを読んで、止まったまま映す。`redraw` は、映すものが変わるたびに呼ぶ。
    pub fn load(self: &Rc<Self>, redraw: &Rc<dyn Fn()>) {
        if self.reel.borrow().is_none() {
            match Reel::open(&self.file, self.size) {
                Ok(reel) => {
                    self.reel.replace(Some(reel));
                    self.look(redraw);
                }
                Err(error) => eprintln!("再生できませんでした: {error:?}"),
            }
        }
    }

    pub fn toggle(self: &Rc<Self>, redraw: &Rc<dyn Fn()>) {
        self.load(redraw);
        let plays = !self.is_playing.get();
        if let Some(reel) = &*self.reel.borrow() {
            if plays && self.is_over() {
                reel.seek(0.0);
                self.at.set(0.0);
            }
            reel.turn(plays);
            self.is_playing.set(plays);
        }
        self.look(redraw);
        redraw();
    }

    pub fn pause(&self) {
        if let Some(reel) = &*self.reel.borrow() {
            reel.turn(false);
        }
        self.is_playing.set(false);
    }

    /// `to` は、全体の中の 0 から 1。
    pub fn seek(self: &Rc<Self>, to: f64, redraw: &Rc<dyn Fn()>) {
        self.load(redraw);
        let at = self.seconds * to.clamp(0.0, 1.0);
        if let Some(reel) = &*self.reel.borrow() {
            reel.seek(at.min(self.seconds - REST));
            self.at.set(at);
        }
        self.look(redraw);
        redraw();
    }

    pub fn is_over(&self) -> bool {
        is_over(self.at.get(), self.seconds)
    }

    /// 次の1枚が届くたびに映す。止めている間は、頼んだ1枚が届くまで続ける。
    fn look(self: &Rc<Self>, redraw: &Rc<dyn Fn()>) {
        self.waited.set(0);
        if self.looking.borrow().is_some() {
            return;
        }
        let (player, redraw) = (Rc::downgrade(self), redraw.clone());
        let look = move || {
            let Some(player) = player.upgrade() else {
                return ControlFlow::Break;
            };
            let (has_new, goes_on) = player.step();
            if has_new || !goes_on {
                redraw();
            }
            if !goes_on {
                player.looking.replace(None);
                return ControlFlow::Break;
            }
            ControlFlow::Continue
        };
        self.looking
            .replace(Some(glib::timeout_add_local(LOOK, look)));
    }

    /// 新しい1枚が届いたかと、まだ待つか。
    fn step(&self) -> (bool, bool) {
        let reel = self.reel.borrow();
        let Some(reel) = &*reel else {
            return (false, false);
        };
        let next = reel.next();
        let has_new = next.is_some();
        if has_new {
            self.shown.replace(next);
        }
        if self.is_playing.get() {
            if let Some(at) = reel.pipeline.query_position::<ClockTime>() {
                self.at.set(at.seconds_f64().min(self.seconds));
            }
            if reel.sink.is_eos() {
                reel.turn(false);
                self.is_playing.set(false);
                self.at.set(self.seconds);
                return (true, false);
            }
            return (true, true);
        }
        self.waited.set(self.waited.get() + 1);
        (has_new, !has_new && self.waited.get() < PATIENCE)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(looking) = self.looking.take() {
            looking.remove();
        }
    }
}

fn is_over(at: f64, seconds: f64) -> bool {
    seconds - at < REST
}

pub(super) fn times(at: f64, seconds: f64) -> String {
    let all = clock(seconds.round().max(1.0));
    if is_over(at, seconds) {
        return format!("{all} / {all}");
    }
    format!("{} / {all}", clock(at.floor()))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn clock(seconds: f64) -> String {
    shoclip_core::clock::clock(seconds as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_does_not_run_ahead_and_reaches_the_length() {
        assert_eq!(times(0.0, 6.4), "0:00 / 0:06");
        assert_eq!(times(5.9, 6.4), "0:05 / 0:06");
        assert_eq!(times(75.0, 600.0), "1:15 / 10:00");
        assert_eq!(times(0.1, 0.2), "0:00 / 0:01");
        assert_eq!(times(75.0, 3725.0), "1:15 / 1:02:05");
        assert_eq!(times(6.97, 7.0), "0:07 / 0:07");
    }
}
