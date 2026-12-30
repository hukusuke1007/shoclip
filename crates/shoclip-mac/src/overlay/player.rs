//! 知らせの中での再生。MP4 には、位置を選べるバーを付ける。GIF は、写真を押して再生と一時停止だけができる。

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBezierPath, NSCellImagePosition, NSColor, NSEvent, NSFont, NSFontWeightMedium, NSImage,
    NSImageScaling, NSImageSymbolConfiguration, NSImageView, NSTextField, NSView,
};
use objc2_av_foundation::{AVPlayer, AVPlayerLayer};
use objc2_core_foundation::CGSize;
use objc2_core_media::CMTime;
use objc2_foundation::NSRect;
use objc2_quartz_core::CAAutoresizingMask;
use shoclip_core::geometry::Rect;

use super::glass::{Tone, chip, pane};
use super::hud::Press;
use super::parts::{Boxed, Button, bends, label, name, rect, text};
use crate::clipboard::url;

pub(super) const BAR: f64 = 34.0;
const KNOB: f64 = 10.0;
/// 終わりとみなす、残りの秒数。最後の1枚の時刻は、長さより少し前になる。
const REST: f64 = 0.05;

/// 再生できるもの。
#[derive(Clone, Copy)]
pub struct Film<'a> {
    /// 動画の長さ。`None` なら GIF で、バーを出さない
    pub seconds: Option<f64>,
    /// 「再生」と「一時停止」の名前
    pub play: &'a str,
    pub pause: &'a str,
    /// 「大きくする」と「元の大きさに戻す」の名前
    pub grow: &'a str,
    pub shrink: &'a str,
}

/// 再生の様子を見せる部品。
struct Look {
    /// 写真の真ん中の印
    mark: Retained<Boxed>,
    bar: Option<Bar>,
}

struct Bar {
    button: Retained<Button>,
    slider: Retained<Slider>,
    time: Retained<NSTextField>,
    names: [String; 2],
    seconds: f64,
    size: Retained<Button>,
    sizes: [String; 2],
}

impl Bar {
    fn set_big(&self, is_big: bool) {
        let mark = if is_big { SHRINK } else { GROW };
        self.size.setImage(symbol(mark, 11.0).as_deref());
        let title = &self.sizes[usize::from(is_big)];
        self.size.setToolTip(Some(&text(title)));
        name(&self.size, title);
    }
}

impl Look {
    fn show(&self, is_playing: bool, at: f64) {
        self.mark.setHidden(is_playing || at > 0.0);
        if let Some(bar) = &self.bar {
            let at = at.clamp(0.0, bar.seconds);
            // 終わりに着いた知らせは、止まる直前に届く。
            let is_playing = is_playing && !is_over(at, bar.seconds);
            let mark = if is_playing { PAUSE } else { PLAY };
            bar.button.setImage(symbol(mark, 13.0).as_deref());
            name(&bar.button, &bar.names[usize::from(is_playing)]);
            bar.slider.set(at / bar.seconds);
            bar.time.setStringValue(&text(&times(at, bar.seconds)));
        }
    }
}

enum Reel {
    Video {
        player: Retained<AVPlayer>,
        watch: Retained<AnyObject>,
    },
    Gif(Retained<NSImageView>),
}

/// 片付けると止まる。動画は、初めて押されてから読む。
pub(super) struct Player {
    file: PathBuf,
    /// 写真に重ねる、映す所
    stage: Retained<Boxed>,
    look: Rc<Look>,
    reel: RefCell<Option<Reel>>,
}

impl Player {
    /// `mark` は `mark` で、`bar` は `bar` で作ったもの。
    fn new(file: PathBuf, stage: Retained<Boxed>, look: Look) -> Self {
        look.show(false, 0.0);
        Self {
            file,
            stage,
            look: Rc::new(look),
            reel: RefCell::new(None),
        }
    }

    pub fn toggle(&self) {
        self.load();
        match &*self.reel.borrow() {
            // SAFETY: メインスレッドで動く。
            Some(Reel::Video { player, .. }) => unsafe {
                if player.rate() == 0.0 {
                    if is_over(player.currentTime().seconds(), self.seconds()) {
                        seek(player, 0.0);
                    }
                    player.play();
                } else {
                    player.pause();
                }
            },
            Some(Reel::Gif(view)) => {
                view.setAnimates(!view.animates());
                self.look.show(view.animates(), 0.0);
            }
            None => {}
        }
    }

    /// `to` は、全体の中の 0 から 1。
    pub fn seek(&self, to: f64) {
        self.load();
        if let Some(Reel::Video { player, .. }) = &*self.reel.borrow() {
            let at = self.seconds() * to.clamp(0.0, 1.0);
            seek(player, at);
            // SAFETY: メインスレッドで動く。
            self.look.show(unsafe { player.rate() } != 0.0, at);
        }
    }

    pub fn set_big(&self, is_big: bool) {
        if let Some(bar) = &self.look.bar {
            bar.set_big(is_big);
        }
    }

    pub fn pause(&self) {
        match &*self.reel.borrow() {
            // SAFETY: メインスレッドで動く。
            Some(Reel::Video { player, .. }) => unsafe { player.pause() },
            Some(Reel::Gif(view)) => view.setAnimates(false),
            None => {}
        }
    }

    fn seconds(&self) -> f64 {
        self.look.bar.as_ref().map_or(0.0, |bar| bar.seconds)
    }

    /// ファイルを読んで、止まったまま映す。
    pub fn load(&self) {
        let mut reel = self.reel.borrow_mut();
        if reel.is_none() {
            *reel = if self.look.bar.is_some() {
                self.video()
            } else {
                self.gif()
            };
        }
    }

    fn video(&self) -> Option<Reel> {
        let mtm = self.stage.mtm();
        // SAFETY: どれもメインスレッドで呼ぶ。知らせもメインスレッドに届き、片付けるときに外す。
        unsafe {
            let player = AVPlayer::playerWithURL(&*url(&self.file)?, mtm);
            let screen = AVPlayerLayer::playerLayerWithPlayer(Some(&player));
            screen.setFrame(self.stage.bounds());
            screen.setAutoresizingMask(
                CAAutoresizingMask::LayerWidthSizable | CAAutoresizingMask::LayerHeightSizable,
            );
            self.stage.setWantsLayer(true);
            self.stage.layer()?.addSublayer(&screen);
            let (look, watched) = (self.look.clone(), player.clone());
            let tell = RcBlock::new(move |at: CMTime| {
                look.show(watched.rate() != 0.0, at.seconds());
            });
            let every = CMTime::with_seconds(1.0 / 30.0, 600);
            let watch =
                player.addPeriodicTimeObserverForInterval_queue_usingBlock(every, None, &tell);
            Some(Reel::Video { player, watch })
        }
    }

    fn gif(&self) -> Option<Reel> {
        let image = NSImage::initWithContentsOfURL(NSImage::alloc(), &*url(&self.file)?)?;
        let view = NSImageView::imageViewWithImage(&image, self.stage.mtm());
        view.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        view.setFrame(self.stage.bounds());
        bends::fill(&view);
        view.setAnimates(false);
        self.stage.addSubview(&view);
        Some(Reel::Gif(view))
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if let Some(Reel::Video { player, watch }) = self.reel.get_mut() {
            // SAFETY: `watch` は、この `player` が返したもの。
            unsafe {
                player.pause();
                player.removeTimeObserver(watch);
            }
        }
    }
}

fn seek(player: &AVPlayer, seconds: f64) {
    // SAFETY: メインスレッドで動く。ずれを許さないので、つまみを置いた所の1枚が出る。
    unsafe {
        let exactly = CMTime::new(0, 1);
        player.seekToTime_toleranceBefore_toleranceAfter(
            CMTime::with_seconds(seconds, 60_000),
            exactly,
            exactly,
        );
    }
}

/// 再生に要る部品を作り、印を写真に、バーを `view` の `place` に置く。
pub(super) fn player(
    film: Film<'_>,
    file: PathBuf,
    (photo, stage): (&NSView, Retained<Boxed>),
    (view, place): (&NSView, Rect),
    (tone, press): (Tone, &Rc<dyn Fn(Press)>),
    mtm: MainThreadMarker,
) -> Player {
    let mark = mark(photo, tone, mtm);
    let bar = film.seconds.map(|seconds| {
        let (bar, all) = bar(film, seconds, place, (tone, press), mtm);
        view.addSubview(&all);
        bar
    });
    Player::new(file, stage, Look { mark, bar })
}

/// 写真の真ん中の印。押すのは写真が受けるので、これは絵だけ。カニのハサミを避けて、少し上に置く。
fn mark(photo: &NSView, tone: Tone, mtm: MainThreadMarker) -> Retained<Boxed> {
    const SIDE: f64 = 36.0;
    let CGSize { width, height } = photo.frame().size;
    let height = height - 32.0;
    let above = Boxed::new(Rect::new(0.0, 0.0, width, height), mtm);
    bends::fill(&above);
    photo.addSubview(&above);
    let place = Rect::new((width - SIDE) / 2.0, (height - SIDE) / 2.0, SIDE, SIDE);
    let mark = chip(place, SIDE / 2.0, tone, mtm);
    if let Some(image) = symbol(PLAY, 13.0) {
        let image = NSImageView::imageViewWithImage(&image, mtm);
        image.setContentTintColor(Some(&tone.ink().ns()));
        // 三角形は、真ん中に置くと左に寄って見える。
        image.setFrame(rect(Rect::new(11.0, 10.0, 16.0, 16.0)));
        mark.addSubview(&image);
    }
    bends::middle(&mark);
    above.addSubview(&mark);
    mark
}

fn bar(
    film: Film<'_>,
    seconds: f64,
    place: Rect,
    (tone, press): (Tone, &Rc<dyn Fn(Press)>),
    mtm: MainThreadMarker,
) -> (Bar, Retained<Boxed>) {
    let seconds = seconds.max(REST);
    let all = pane(place, BAR / 2.0, tone, mtm);
    bends::along_bottom(&all);

    let side = BAR - 8.0;
    let put = |what: Press, x: f64| {
        let tell = press.clone();
        let button = Button::new("", tone.button(side / 2.0), move || tell(what), mtm);
        button.setImagePosition(NSCellImagePosition::ImageOnly);
        button.setContentTintColor(Some(&tone.ink().ns()));
        button.setFrame(rect(Rect::new(x, 4.0, side, side)));
        all.addSubview(&button);
        button
    };
    let button = put(Press::Play, 4.0);
    let size = put(Press::Grow, place.width - 4.0 - side);
    bends::right(&size);

    let font = NSFont::monospacedDigitSystemFontOfSize_weight(11.0, 0.0);
    let time = label(&times(seconds, seconds), &font, tone.ink(), mtm);
    let CGSize { width, height } = time.frame().size;
    let right = size.frame().origin.x - 2.0 - width;
    time.setFrame(rect(Rect::new(right, (BAR - height) / 2.0, width, height)));
    bends::right(&time);
    all.addSubview(&time);

    let left = 4.0 + side + 5.0 - KNOB / 2.0;
    let place = Rect::new(left, 0.0, right - 7.0 + KNOB / 2.0 - left, BAR);
    let slider = Slider::new(place, tone, press.clone(), mtm);
    bends::across(&slider);
    all.addSubview(&slider);
    let bar = Bar {
        button,
        slider,
        time,
        names: [film.play.into(), film.pause.into()],
        seconds,
        size,
        sizes: [film.grow.into(), film.shrink.into()],
    };
    bar.set_big(false);
    (bar, all)
}

const PLAY: &str = "play.fill";
const PAUSE: &str = "pause.fill";
const GROW: &str = "arrow.up.left.and.arrow.down.right";
const SHRINK: &str = "arrow.down.right.and.arrow.up.left";

fn symbol(name: &str, size: f64) -> Option<Retained<NSImage>> {
    // SAFETY: macOS が持つ定数を読むだけ。
    let weight = unsafe { NSFontWeightMedium };
    let look = NSImageSymbolConfiguration::configurationWithPointSize_weight(size, weight);
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&text(name), None)?
        .imageWithSymbolConfiguration(&look)
}

fn is_over(at: f64, seconds: f64) -> bool {
    seconds - at < REST
}

fn times(at: f64, seconds: f64) -> String {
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

pub(super) struct SliderState {
    value: Cell<f64>,
    tone: Tone,
    press: Rc<dyn Fn(Press)>,
}

define_class!(
    /// 再生の位置。押した所へ飛び、つまみを動かせる。
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipSlider"]
    #[ivars = SliderState]
    pub(super) struct Slider;

    unsafe impl NSObjectProtocol for Slider {}

    impl Slider {
        /// ほかのアプリを使っている間も、1回目で動かせる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, event: &NSEvent) {
            self.jump(event);
        }

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, event: &NSEvent) {
            self.jump(event);
        }

        #[unsafe(method(drawRect:))]
        fn draw(&self, _dirty: NSRect) {
            self.paint();
        }
    }
);

impl Slider {
    fn new(
        place: Rect,
        tone: Tone,
        press: Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SliderState {
            value: Cell::new(0.0),
            tone,
            press,
        });
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        unsafe { msg_send![super(this), initWithFrame: rect(place)] }
    }

    fn set(&self, value: f64) {
        self.ivars().value.set(value);
        self.setNeedsDisplay(true);
    }

    fn jump(&self, event: &NSEvent) {
        let at = self.convertPoint_fromView(event.locationInWindow(), None);
        let long = self.bounds().size.width - KNOB;
        let to = ((at.x - KNOB / 2.0) / long).clamp(0.0, 1.0);
        (self.ivars().press)(Press::Seek(to));
    }

    fn paint(&self) {
        let CGSize { width, height } = self.bounds().size;
        let line = |color: &NSColor, long: f64| {
            color.setFill();
            let place = rect(Rect::new(KNOB / 2.0, height / 2.0 - 2.0, long, 4.0));
            NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(place, 2.0, 2.0).fill();
        };
        let long = width - KNOB;
        let SliderState { value, tone, .. } = self.ivars();
        let done = long * value.get();
        line(&tone.track(), long);
        line(&tone.ink().ns(), done);
        let knob = Rect::new(done, (height - KNOB) / 2.0, KNOB, KNOB);
        NSBezierPath::bezierPathWithOvalInRect(rect(knob)).fill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_does_not_run_ahead() {
        assert_eq!(times(0.0, 6.4), "0:00 / 0:06");
        assert_eq!(times(5.9, 6.4), "0:05 / 0:06");
        assert_eq!(times(75.0, 600.0), "1:15 / 10:00");
        assert_eq!(times(0.1, 0.2), "0:00 / 0:01");
        assert_eq!(times(75.0, 3725.0), "1:15 / 1:02:05");
    }

    #[test]
    fn the_time_reaches_the_length() {
        assert_eq!(times(6.97, 7.0), "0:07 / 0:07");
        assert_eq!(times(6.4, 6.4), "0:06 / 0:06");
    }
}
