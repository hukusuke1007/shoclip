//! 範囲のそばに出す、黒い面。録画中は時間と停止ボタン、止めた後は知らせを出す。

use std::path::PathBuf;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBezierPath, NSCellImagePosition, NSColor, NSEvent, NSFont, NSImage, NSImageScaling,
    NSImageView, NSPopUpMenuWindowLevel, NSScreen, NSTextField, NSView,
};
use objc2_core_foundation::{CGRect, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::NSRect;
use shoclip_core::geometry::{Point, Rect, Size, beside};

use super::grip::{Grip, Moves, within};
use super::handle::{Handle, is_dragged};
use super::parts::{Boxed, Button, Color, Panel, RADIUS, fill, label, png, rect, text};
use super::screen::Screen;

const BAR: f64 = 40.0;
const PADDING: f64 = 12.0;
const THUMBNAIL: f64 = 144.0;
/// 文の幅。言語によって長さが違うので、この間で広げる。
const TEXT: f64 = 236.0;
const WIDEST: f64 = 340.0;
const LINE: f64 = 20.0;
const BUTTON: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Stop,
    /// 撮影範囲をつかんだ
    Grab,
    /// つかんだ所から、これだけ動かした
    Carry(Point),
    Reveal,
    CopyForAgent,
    SaveElsewhere,
}

pub enum Content<'a> {
    Recording {
        time: &'a str,
        shortcut: &'a str,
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
    /// 縮小画像をドラッグしたときに渡すもの
    pub files: &'a [PathBuf],
    /// ドラッグできることの案内
    pub tip: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    /// 最後の行の、補足
    pub more: &'a str,
    /// 進み具合。0 から 1
    pub progress: Option<f64>,
    pub buttons: &'a [(&'a str, Press)],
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
}

struct Made {
    view: Retained<Grip>,
    time: Option<Retained<NSTextField>>,
    progress: Option<(Retained<Boxed>, f64)>,
}

impl Hud {
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        spot: Option<Spot>,
        content: &Content<'_>,
        press: Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Self {
        let Made {
            view,
            time,
            progress,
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
        }
        let panel = Panel::new(place, NSPopUpMenuWindowLevel, false, mtm);
        panel.setHasShadow(true);
        panel.catch_mouse();
        panel.setContentView(Some(&view));
        panel.orderFrontRegardless();
        Self {
            panel,
            view,
            time,
            progress,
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
            bar.setFrameSize(CGSize::new(full * progress.clamp(0.0, 1.0), 6.0));
        }
    }

    /// マウスを載せているか、ドラッグしているか。使っている途中で消さない。
    #[must_use]
    pub fn is_used(&self) -> bool {
        if is_dragged() || self.view.is_held() {
            return true;
        }
        let (at, NSRect { origin, size }) = (NSEvent::mouseLocation(), self.panel.frame());
        (origin.x..=origin.x + size.width).contains(&at.x)
            && (origin.y..=origin.y + size.height).contains(&at.y)
    }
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

fn make(content: &Content<'_>, press: Rc<dyn Fn(Press)>, mtm: MainThreadMarker) -> Made {
    match content {
        Content::Recording {
            time,
            shortcut,
            stop,
            carry,
        } => bar(time, shortcut, (stop, carry), press, mtm),
        Content::Message(message) => card(message, &press, mtm),
    }
}

fn bar(
    time: &str,
    shortcut: &str,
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
    let hint = label(shortcut, &NSFont::systemFontOfSize(13.0), Color::SUB, mtm);
    let size = hint.frame().size;
    put(&hint, size.width, size.height, PADDING);

    let stop = Button::new(
        stop,
        (Color::STOP, Color::STOP_HOVER),
        move || press(Press::Stop),
        mtm,
    );
    stop.setImage(Some(&square()));
    stop.setImagePosition(NSCellImagePosition::ImageLeading);
    stop.setImageHugsTitle(true);
    put(&stop, stop.width() + 4.0, 32.0, 4.0);

    view.setFrameSize(CGSize::new(x, BAR));
    fill(&view, &Color::DARK.ns(), PADDING);
    Made {
        view,
        time: Some(clock),
        progress: None,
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

fn card(message: &Message<'_>, press: &Rc<dyn Fn(Press)>, mtm: MainThreadMarker) -> Made {
    let view = Grip::new(Rect::new(0.0, 0.0, 0.0, 0.0), Moves::Window, mtm);
    let mut x = PADDING;
    let mut height: f64 = 0.0;

    if let Some(image) = message.thumbnail {
        let tall = thumbnail(image, message, x, &view, mtm);
        height = height.max(tall);
        x += THUMBNAIL + PADDING;
    }

    let (plain, strong) = (
        NSFont::systemFontOfSize(13.0),
        NSFont::systemFontOfSize_weight(13.0, 0.3),
    );
    let says = [
        (message.title, &strong, Color::INK),
        (message.text, &plain, Color::INK),
        (message.more, &plain, Color::SUB),
    ];
    let needed = says.iter().map(|(line, font, color)| {
        // 文字の左右の余白は、下で枠を広げて入れる。
        label(line, font, *color, mtm).frame().size.width.ceil() - 4.0
    });
    let wide = needed.fold(TEXT, f64::max).min(WIDEST);
    let lines = says.iter().filter(|(line, ..)| !line.is_empty());
    #[allow(clippy::cast_precision_loss)]
    let count = lines.clone().count() as f64 + if message.progress.is_some() { 1.0 } else { 0.0 };
    let buttons = message.buttons.iter().map(|(title, what)| {
        let (press, what) = (press.clone(), *what);
        Button::new(
            title,
            (Color::CONTROL, Color::CONTROL_HOVER),
            move || press(what),
            mtm,
        )
    });
    let buttons: Vec<_> = buttons.collect();
    #[allow(clippy::cast_precision_loss)]
    let stacked = buttons.len() as f64 * (BUTTON + 8.0) - 8.0;
    height = height.max(count * LINE).max(stacked);

    let mut y = PADDING + (height - count * LINE) / 2.0;
    let mut progress = None;
    for (at, (line, font, color)) in lines.enumerate() {
        let part = label(line, font, *color, mtm);
        part.setFrame(rect(Rect::new(x - 2.0, y + 2.0, wide + 4.0, 17.0)));
        view.addSubview(&part);
        y += LINE;
        if let Some(value) = message.progress.filter(|_| at == 0) {
            let track = Boxed::new(Rect::new(x, y + 7.0, wide, 6.0), mtm);
            fill(&track, &Color::CONTROL.ns(), 3.0);
            let done = Boxed::new(Rect::new(0.0, 0.0, wide * value, 6.0), mtm);
            fill(&done, &Color::INK.ns(), 3.0);
            track.addSubview(&done);
            view.addSubview(&track);
            progress = Some((done, wide));
            y += LINE;
        }
    }
    x += wide + PADDING;

    if let Some(width) = buttons.iter().map(|button| button.width()).reduce(f64::max) {
        let mut y = PADDING + (height - stacked) / 2.0;
        for button in &buttons {
            button.setFrame(rect(Rect::new(x, y, width, BUTTON)));
            view.addSubview(button);
            y += BUTTON + 8.0;
        }
        x += width + PADDING;
    }
    view.setFrameSize(CGSize::new(x, height + PADDING * 2.0));
    fill(&view, &Color::DARK.ns(), PADDING);
    Made {
        view,
        time: None,
        progress,
    }
}

fn thumbnail(
    image: &CGImage,
    message: &Message<'_>,
    x: f64,
    view: &NSView,
    mtm: MainThreadMarker,
) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let ratio = CGImage::height(Some(image)) as f64 / CGImage::width(Some(image)).max(1) as f64;
    // 縦長の範囲では、高さを抑えて中央に置く。
    let tall = (THUMBNAIL * ratio).round().clamp(56.0, 92.0);
    let place = Rect::new(x, PADDING, THUMBNAIL, tall);
    let part = Handle::new(place, message.files.to_vec(), message.tip, mtm);
    let picture = NSImage::initWithCGImage_size(NSImage::alloc(), image, CGSize::new(0.0, 0.0));
    part.setImage(Some(&picture));
    part.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    fill(&part, &NSColor::blackColor(), RADIUS);
    if let Some(layer) = part.layer() {
        layer.setMasksToBounds(true);
    }
    view.addSubview(&part);
    tall
}
