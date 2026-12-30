//! 範囲のそばに出すもの。録画中は時間と停止ボタン、止めた後は知らせ（`card.rs`）を出す。

use std::path::PathBuf;
use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSBezierPath, NSCellImagePosition, NSColor, NSEvent, NSFont, NSImage, NSImageView,
    NSPopUpMenuWindowLevel, NSScreen, NSTextField, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::NSRect;
use shoclip_core::geometry::{Point, Rect, Size, apart, beside};

use super::card::card;
use super::crab::Crab;
use super::grip::{Grip, Moves, within};
use super::handle::is_dragged;
use super::parts::{Boxed, Button, Color, Panel, edge, fill, label, png, rect, text};
use super::player::{Film, Player};
use super::screen::Screen;

const BAR: f64 = 40.0;
const PADDING: f64 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Stop,
    /// 撮影範囲をつかんだ
    Grab,
    /// つかんだ所から、これだけ動かした
    Carry(Point),
    Reveal,
    /// 再生、または一時停止
    Play,
    /// 再生の位置を変える。全体の中の 0 から 1
    Seek(f64),
    SaveElsewhere,
    /// ゴミ箱に入れる
    Trash,
    /// 写真をつかんで、運び始めた
    Taken,
    /// 写真を、ほかのアプリに渡し終えた
    Given,
    /// 渡さずに、カニに返した
    Returned,
}

pub enum Content<'a> {
    Recording {
        time: &'a str,
        /// 停止ボタンの文字
        stop: &'a str,
        /// 範囲を動かす取っ手の案内
        carry: &'a str,
    },
    Message(Message<'a>),
}

/// 止めた後の知らせ。
#[derive(Default)]
pub struct Message<'a> {
    pub thumbnail: Option<&'a CGImage>,
    /// 再生できるもの
    pub film: Option<Film<'a>>,
    /// 写真をドラッグしたときに渡すもの
    pub files: &'a [PathBuf],
    /// ドラッグできることの案内
    pub tip: &'a str,
    /// 写真に載せる札の文。`None` なら、札を出さない
    pub title: Option<&'a str>,
    pub mood: Mood,
    /// 進み具合。0 から 1
    pub progress: Option<f64>,
    /// 「Finder に表示」の名前。`None` なら、ボタンを出さない
    pub reveal: Option<&'a str>,
    /// 「ゴミ箱に入れる」の名前。`None` なら、ボタンを出さない
    pub trash: Option<&'a str>,
    /// カニの右に置くボタン
    pub button: Option<(&'a str, Press)>,
}

/// カニの様子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Done,
    /// 処理中。ハサミを揺らす
    Busy,
    Sad,
}

/// 利用者が動かした窓の場所。次の知らせも、そこに出す。
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    frame: CGRect,
    /// 窓のあったディスプレイの、メニューバーと Dock を除いた所
    area: CGRect,
}

/// つかむと動かせる。片付けると消える。
pub struct Hud {
    panel: Retained<Panel>,
    view: Retained<Grip>,
    time: Option<Retained<NSTextField>>,
    /// 進み具合と、終わったときの幅
    progress: Option<(Retained<Boxed>, f64)>,
    /// 処理中のカニ
    crab: Option<Retained<Crab>>,
    player: Option<Player>,
}

pub(super) struct Made {
    pub view: Retained<Grip>,
    pub time: Option<Retained<NSTextField>>,
    pub progress: Option<(Retained<Boxed>, f64)>,
    pub crab: Option<Retained<Crab>>,
    pub player: Option<Player>,
}

impl Hud {
    /// `region` のそばに出す。`spot` があればそこに、なければ `others` と重ならない所に置く。
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        spot: Option<Spot>,
        others: &[&Self],
        content: &Content<'_>,
        press: Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Self {
        let Made {
            view,
            time,
            progress,
            crab,
            player,
        } = make(content, press, mtm);
        let size = view.frame().size;
        let size = Size {
            width: size.width,
            height: size.height,
        };
        let Point { x, y } = beside(region, size, screen.area);
        let mut place = screen.place(Rect::new(x, y, size.width, size.height));
        // 動かした先のディスプレイが、抜かれていることがある。
        let has = |area| {
            NSScreen::screens(mtm)
                .iter()
                .any(|one| one.visibleFrame() == area)
        };
        if let Some(Spot { frame, area }) = spot.filter(|spot| has(spot.area)) {
            // 大きさが違っても、右上の角を揃える。
            place.origin.x = frame.origin.x + frame.size.width - place.size.width;
            place.origin.y = frame.origin.y + frame.size.height - place.size.height;
            place.origin = within(place, area);
        } else {
            let others: Vec<_> = others.iter().map(|one| flat(one.panel.frame())).collect();
            let Point { x, y } = apart(flat(place), &others, flat(screen.place(screen.area)));
            place.origin = CGPoint::new(x, y);
        }
        let panel = Panel::new(place, NSPopUpMenuWindowLevel, false, mtm);
        panel.setHasShadow(true);
        // 知らせの透明な所では、下のアプリを操作できる。
        if matches!(content, Content::Recording { .. }) {
            panel.catch_mouse();
        }
        panel.setContentView(Some(&view));
        panel.orderFrontRegardless();
        Self {
            panel,
            view,
            time,
            progress,
            crab,
            player,
        }
    }

    /// 今の場所。
    #[must_use]
    pub fn spot(&self) -> Option<Spot> {
        Some(Spot {
            frame: self.panel.frame(),
            area: self.panel.screen()?.visibleFrame(),
        })
    }

    /// 利用者が動かしていれば、その場所。
    #[must_use]
    pub fn chosen_spot(&self) -> Option<Spot> {
        self.spot().filter(|_| self.view.has_moved())
    }

    /// `from` から `by` だけ離れた所へ動かす。画面の外には出さない。
    pub fn carry(&self, from: Spot, by: Point) {
        let mut frame = from.frame;
        frame.origin.x += by.x;
        frame.origin.y -= by.y;
        self.panel.setFrameOrigin(within(frame, from.area));
    }

    pub fn set_time(&self, time: &str) {
        if let Some(label) = &self.time {
            label.setStringValue(&text(time));
        }
    }

    pub fn set_progress(&self, progress: f64) {
        if let Some((bar, full)) = &self.progress {
            bar.setFrameSize(CGSize::new(full * progress.clamp(0.0, 1.0), 4.0));
        }
    }

    /// 処理中のカニのハサミを揺らす。`at` は、1回りの中の 0 から 1。
    pub fn nip(&self, at: f64) {
        if let Some(crab) = &self.crab {
            crab.nip(at);
        }
    }

    /// 再生する、または一時停止する。
    pub fn play(&self) {
        if let Some(player) = &self.player {
            player.toggle();
        }
    }

    pub fn pause(&self) {
        if let Some(player) = &self.player {
            player.pause();
        }
    }

    pub fn seek(&self, to: f64) {
        if let Some(player) = &self.player {
            player.seek(to);
        }
    }

    /// 再生しているか、マウスを載せているか、ドラッグしているか。使っている途中で消さない。
    #[must_use]
    pub fn is_used(&self) -> bool {
        let is_playing = self.player.as_ref().is_some_and(Player::is_playing);
        is_playing || is_dragged() || self.view.is_held() || self.has_mouse()
    }

    /// マウスが載っているか。
    #[must_use]
    pub fn has_mouse(&self) -> bool {
        let (at, NSRect { origin, size }) = (NSEvent::mouseLocation(), self.panel.frame());
        (origin.x..=origin.x + size.width).contains(&at.x)
            && (origin.y..=origin.y + size.height).contains(&at.y)
    }
}

/// 重なりを調べるための形。上下の向きは変えない。
const fn flat(frame: CGRect) -> Rect {
    let CGRect { origin, size } = frame;
    Rect::new(origin.x, origin.y, size.width, size.height)
}

impl Drop for Hud {
    fn drop(&mut self) {
        self.panel.orderOut(None);
    }
}

/// 画面に出さずに描く。見た目の確認に使う。
#[must_use]
pub fn draw(content: &Content<'_>, mtm: MainThreadMarker) -> Option<Vec<u8>> {
    png(&make(content, Rc::new(|_| ()), mtm).view)
}

/// `x` と `y`（左上から）を押すと受け取る部品の、クラス名。見た目の確認に使う。
#[must_use]
pub fn part_at(content: &Content<'_>, x: f64, y: f64, mtm: MainThreadMarker) -> String {
    let view = make(content, Rc::new(|_| ()), mtm).view;
    // 親の座標で渡す。親がなければ、左下が原点になる。
    let part = view.hitTest(CGPoint::new(x, view.frame().size.height - y));
    part.map(|part| part.class().name().to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn make(content: &Content<'_>, press: Rc<dyn Fn(Press)>, mtm: MainThreadMarker) -> Made {
    match content {
        Content::Recording { time, stop, carry } => bar(time, (stop, carry), press, mtm),
        Content::Message(message) => card(message, &press, mtm),
    }
}

fn bar(
    time: &str,
    (stop, carry): (&str, &str),
    press: Rc<dyn Fn(Press)>,
    mtm: MainThreadMarker,
) -> Made {
    let view = Grip::new(Rect::new(0.0, 0.0, 0.0, BAR), Moves::Window, mtm);
    let mut x = 4.0;
    let mut put = |part: &NSView, width: f64, height: f64, gap: f64| {
        part.setFrame(rect(Rect::new(x, (BAR - height) / 2.0, width, height)));
        view.addSubview(part);
        x += width + gap;
    };

    let place = Rect::new(0.0, 0.0, 28.0, 32.0);
    let grip = Grip::new(place, Moves::Region(press.clone()), mtm);
    grip.setToolTip(Some(&text(carry)));
    if let Some(picture) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &text("arrow.up.and.down.and.arrow.left.and.right"),
        Some(&text(carry)),
    ) {
        let picture = NSImageView::imageViewWithImage(&picture, mtm);
        picture.setContentTintColor(Some(&Color::SUB.ns()));
        picture.setFrame(rect(Rect::new(6.0, 8.0, 16.0, 16.0)));
        grip.addSubview(&picture);
    }
    put(&grip, 28.0, 32.0, 4.0);

    let font = NSFont::monospacedDigitSystemFontOfSize_weight(17.0, 0.3);
    // 10分までの幅を取り、桁が増えても停止ボタンを動かさない。
    let clock = label("00:00", &font, Color::INK, mtm);
    let size = clock.frame().size;
    clock.setStringValue(&text(time));
    put(&clock, size.width, size.height, PADDING);

    let stop = Button::new(
        stop,
        (Color::STOP, Color::STOP_HOVER, Color::INK),
        move || press(Press::Stop),
        mtm,
    );
    stop.setImage(Some(&square()));
    stop.setImagePosition(NSCellImagePosition::ImageLeading);
    stop.setImageHugsTitle(true);
    put(&stop, stop.width() + 4.0, 32.0, 4.0);

    view.setFrameSize(CGSize::new(x, BAR));
    fill(&view, &Color::DARK.ns(), PADDING);
    edge(&view, Color::RIM, 1.0);
    Made {
        view,
        time: Some(clock),
        progress: None,
        crab: None,
        player: None,
    }
}

/// 停止の印。右側に、文字との間を含む。
fn square() -> Retained<NSImage> {
    let draw = block2::RcBlock::new(|_: NSRect| {
        NSColor::whiteColor().setFill();
        let area = rect(Rect::new(0.0, 0.0, 12.0, 12.0));
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, 2.0, 2.0).fill();
        objc2::runtime::Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(CGSize::new(16.0, 12.0), true, &draw)
}
