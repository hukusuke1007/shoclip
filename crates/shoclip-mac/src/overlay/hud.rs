//! 範囲のそばに出すもの。録画中は時間と停止ボタン、止めた後は知らせ（`card.rs`）を出す。

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSBezierPath, NSCellImagePosition, NSColor, NSCursor, NSEvent, NSFont, NSImage, NSImageView,
    NSPopUpMenuWindowLevel, NSScreen, NSTextField, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::NSRect;
use objc2_quartz_core::CATransaction;
use shoclip_core::clock::room;
use shoclip_core::geometry::{Point, Rect, Side, Size, apart, beside, opposite};

use super::card::card;
use super::crab::Crab;
use super::cursor;
use super::grip::{Grip, Moves, within};
use super::handle::is_dragged;
use super::parts::{
    Boxed, Button, Color, Paint, Panel, RADIUS, edge, fill, label, name, png, rect, text,
};
use super::player::{Film, Player};
use super::screen::Screen;
use crate::glyph::{CROSS, glyph};

const BAR: f64 = 40.0;
const PADDING: f64 = 12.0;
/// 写真を大きくしたときの幅。
const BIG: f64 = 720.0;
/// そのときに、画面の幅と高さに占める割合の上限。
const MOST: f64 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Stop,
    /// 録画を中断し、撮った分を捨てる
    Cancel,
    /// 撮影範囲、または知らせの写真の角をつかんだ
    Grab,
    /// つかんだ所から、これだけ動かした
    Carry(Point),
    /// 撮影範囲の端を、つかんだ所から、これだけ動かした
    Stretch(Side, Point),
    /// 写真の辺か角を、つかんだ所から、これだけ動かした
    Size(Side, Point),
    /// つかんでいた端か角を放した
    Release,
    /// 写真の大きさを、これだけの割合で変える。0 なら、そのまま
    Zoom(f64),
    /// 写真を大きくする、または元の大きさに戻す
    Grow,
    /// マウスが載った、または離れた
    Over,
    Close,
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
    /// 録画を中断するボタン。停止ボタンと押し間違えないように、別の窓で、範囲の反対の端に出す
    Cancel {
        /// ボタンの文字
        title: &'a str,
        /// 案内
        tip: &'a str,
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
    /// 閉じるボタンの名前。`None` なら、ボタンを出さない
    pub close: Option<&'a str>,
    /// 保存できていて、閉じてもファイルが残るか
    pub is_saved: bool,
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

/// 出す所。
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// 範囲の右端。利用者が動かした先があれば、そこ
    Beside(Option<Spot>),
    /// 渡した停止ボタンと同じ高さの、範囲の左端
    Opposite(&'a Hud),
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
    shape: Option<Shape>,
}

pub(super) struct Made {
    pub view: Retained<Grip>,
    pub time: Option<Retained<NSTextField>>,
    pub progress: Option<(Retained<Boxed>, f64)>,
    pub crab: Option<Retained<Crab>>,
    pub player: Option<Player>,
    /// 写真の大きさを変えられるときだけある
    pub shape: Option<Shape>,
}

/// 写真の大きさを変えたときの、知らせの大きさの決め方。幅は、写真の幅と同じ。
#[derive(Clone, Copy)]
pub(super) struct Shape {
    /// 写真の大きさ
    pub photo: Size,
    /// 写真のまわりのガラスの、両側を合わせた幅。写真を大きくしても変わらない
    pub around: f64,
    /// 写真の上と下にあるものの高さ
    pub rest: f64,
    /// いちばん小さい幅
    pub least: f64,
}

impl Shape {
    /// 元より大きいか。
    fn is_big(&self, width: f64) -> bool {
        width > self.photo.width + 1.0
    }

    /// 幅が1増えると、高さが増える分。
    fn slope(&self) -> f64 {
        (self.photo.height - self.around) / (self.photo.width - self.around)
    }

    /// 幅を `width` に近づけたときの大きさ。`area` に収まる。
    fn size(&self, width: f64, area: CGSize) -> CGSize {
        let slope = self.slope();
        let tallest = (area.height - self.rest - self.around) / slope + self.around;
        let most = area.width.min(tallest).floor().max(self.least);
        let width = width.round().clamp(self.least, most);
        let photo = (width - self.around).mul_add(slope, self.around);
        CGSize::new(width, photo.round() + self.rest)
    }
}

impl Hud {
    /// `region` のそばの、`at` に出す。利用者が動かした先でなければ、`others` と重ならない所にずらす。
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        at: Place<'_>,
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
            shape,
        } = make(content, press.clone(), mtm);
        let size = view.frame().size;
        let size = Size {
            width: size.width,
            height: size.height,
        };
        let (Point { x, y }, spot) = match at {
            Place::Beside(spot) => (beside(region, size, screen.area), spot),
            Place::Opposite(bar) => {
                let bar = screen.locate(bar.panel.frame());
                let place = Rect::new(0.0, bar.y, size.width, size.height);
                let x = opposite(region, place, bar, screen.area);
                (Point { x, y: bar.y }, None)
            }
        };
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
        view.watch(Some(press.clone()));
        let panel = Panel::new(place, NSPopUpMenuWindowLevel, false, mtm);
        // 知らせの透明な所では、下のアプリを操作できる。窓の影は、カニの影のまわりに線を引くので付けない。
        if !matches!(content, Content::Message(_)) {
            panel.catch_mouse();
            panel.setHasShadow(true);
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
            shape,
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

    /// `from` から `down` だけ下げ、横は `region` の左端に揃え直す。`bar` とは離す。
    pub fn follow(&self, screen: &Screen, region: Rect, bar: &Self, from: Spot, down: f64) {
        let mut frame = from.frame;
        frame.origin.y -= down;
        frame.origin = within(frame, from.area);
        let (place, bar) = (screen.locate(frame), screen.locate(bar.panel.frame()));
        let x = opposite(region, place, bar, screen.area);
        self.panel
            .setFrameOrigin(screen.place(Rect { x, ..place }).origin);
    }

    /// 写真の `side` の辺か角を、`from` のときから `by` だけ動かした大きさにする。向かい側は動かさない。
    pub fn size(&self, from: Spot, side: Side, by: Point) {
        let Some(shape) = &self.shape else { return };
        let (CGRect { origin, size }, area) = (from.frame, from.area);
        let slope = shape.slope();
        let (x, y) = (f64::from(side.x) * by.x, f64::from(side.y) * by.y);
        let wider = match side {
            Side { y: 0, .. } => x,
            Side { x: 0, .. } => y / slope,
            // 縦と横のどちらに動かしても、対角線の上を動いた分にする。
            _ => (x + y * slope) / slope.mul_add(slope, 1.0),
        };
        let new = shape.size(size.width + wider, area.size);
        let x = match side.x {
            ..0 => size.width - new.width,
            0 => (size.width - new.width) / 2.0,
            1.. => 0.0,
        };
        // 横の辺なら、上の端を揃える。
        let y = if side.y < 0 {
            0.0
        } else {
            size.height - new.height
        };
        self.fit(CGPoint::new(origin.x + x, origin.y + y), new, area);
    }

    /// 写真の大きさを、真ん中から `by` の割合だけ変える。
    pub fn zoom(&self, by: f64) {
        let (Some(shape), Some(spot)) = (&self.shape, self.spot()) else {
            return;
        };
        let CGRect { origin, size } = spot.frame;
        let new = shape.size(size.width * (1.0 + by), spot.area.size);
        let x = origin.x + (size.width - new.width) / 2.0;
        let y = origin.y + (size.height - new.height) / 2.0;
        self.fit(CGPoint::new(x, y), new, spot.area);
    }

    /// 写真を大きくする。大きければ、元の大きさに戻す。続けて押せるように、右下の角は動かさない。
    pub fn grow(&self) {
        let (Some(shape), Some(spot)) = (&self.shape, self.spot()) else {
            return;
        };
        let CGRect { origin, size } = spot.frame;
        let area = spot.area.size;
        let width = if shape.is_big(size.width) {
            shape.photo.width
        } else {
            BIG
        };
        let new = shape.size(width, CGSize::new(area.width * MOST, area.height * MOST));
        let x = origin.x + size.width - new.width;
        self.fit(CGPoint::new(x, origin.y), new, spot.area);
    }

    fn fit(&self, origin: CGPoint, size: CGSize, area: CGRect) {
        let mut frame = CGRect::new(origin, size);
        frame.origin = within(frame, area);
        // 映している動画が、遅れて付いてこないようにする。
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.panel.setFrame_display(frame, true);
        CATransaction::commit();
        // 縮小画像のままでは、大きくするとぼやける。
        if let (Some(player), Some(shape)) = (&self.player, &self.shape) {
            player.load();
            player.set_big(shape.is_big(size.width));
        }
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

    /// マウスを載せているか、ドラッグしているか。使っている途中で消さない。
    #[must_use]
    pub fn is_used(&self) -> bool {
        is_dragged() || self.view.is_held() || self.has_mouse()
    }

    /// マウスが載っていれば、最後に動いてからの長さ。載せたまま、別のアプリを使っていることもある。
    #[must_use]
    pub fn since_pointed(&self) -> Option<Duration> {
        self.view.since_pointed().filter(|_| self.has_mouse())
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
        if self.view.since_pointed().is_some() {
            cursor::reset();
        }
    }
}

/// 画面に出さずに描く。見た目の確認に使う。
#[must_use]
pub fn draw(content: &Content<'_>, mtm: MainThreadMarker) -> Option<Vec<u8>> {
    png(&make(content, Rc::new(|_| ()), mtm).view)
}

/// `x` と `y`（左上から）にマウスを載せたときのカーソル。見た目の確認に使う。
#[must_use]
pub fn cursor_at(
    content: &Content<'_>,
    x: f64,
    y: f64,
    mtm: MainThreadMarker,
) -> Option<Retained<NSCursor>> {
    let view = make(content, Rc::new(|_| ()), mtm).view;
    view.cursor_at(CGPoint::new(x, view.frame().size.height - y))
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
        Content::Cancel { title, tip } => cancel(title, tip, press, mtm),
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
    // 1時間までの幅を取り、桁が増えても停止ボタンを動かさない。
    let clock = label(room(time), &font, Color::INK, mtm);
    let size = clock.frame().size;
    clock.setStringValue(&text(time));
    put(&clock, size.width, size.height, PADDING);

    let stop = Button::new(
        stop,
        Paint {
            face: Color::STOP.ns(),
            hover: Color::STOP_HOVER.ns(),
            ink: Color::INK,
            radius: RADIUS,
        },
        move || press(Press::Stop),
        mtm,
    );
    stop.setImage(Some(&square()));
    stop.setImagePosition(NSCellImagePosition::ImageLeading);
    stop.setImageHugsTitle(true);
    put(&stop, stop.width() + 4.0, 32.0, 4.0);

    view.setFrameSize(CGSize::new(x, BAR));
    fill(&view, &Color::DARK.ns(), PADDING);
    edge(&view, &Color::RIM.ns(), 1.0);
    Made {
        view,
        time: Some(clock),
        progress: None,
        crab: None,
        player: None,
        shape: None,
    }
}

fn cancel(title: &str, tip: &str, press: Rc<dyn Fn(Press)>, mtm: MainThreadMarker) -> Made {
    let button = Button::new(
        title,
        Paint {
            face: Color::DARK.ns(),
            hover: Color::HOVER.ns(),
            ink: Color::INK,
            radius: PADDING,
        },
        move || press(Press::Cancel),
        mtm,
    );
    button.setImage(Some(&glyph(CROSS, 15.0, 4.0, Color::SUB.ns())));
    button.setImagePosition(NSCellImagePosition::ImageLeading);
    button.setImageHugsTitle(true);
    button.setToolTip(Some(&text(tip)));
    name(&button, tip);
    let place = Rect::new(0.0, 0.0, button.width(), BAR);
    button.setFrame(rect(place));
    let view = Grip::new(place, Moves::Window, mtm);
    view.addSubview(&button);
    fill(&view, &Color::DARK.ns(), PADDING);
    edge(&view, &Color::RIM.ns(), 1.0);
    Made {
        view,
        time: None,
        progress: None,
        crab: None,
        player: None,
        shape: None,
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
