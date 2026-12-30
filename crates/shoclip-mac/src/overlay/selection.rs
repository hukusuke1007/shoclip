//! 範囲を選ぶ画面。ディスプレイごとに、全体を覆う透明な窓を1枚ずつ出す。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObjectProtocol};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBezierPath, NSColor, NSCursor, NSEvent, NSFont, NSImage, NSScreenSaverWindowLevel,
    NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_core_graphics::CGMutablePath;
use objc2_foundation::NSRect;
use objc2_quartz_core::{CAShapeLayer, CATransaction, kCAFillRuleEvenOdd};
use shoclip_core::geometry::{Point, Rect, Size, near_pointer};

use super::parts::{Boxed, Color, Panel, RADIUS, fill, label, png, rect, track};
use super::screen::Screen;

const DIM: Color = Color(0x0a_0e12);
const ESCAPE: u16 = 53;

#[derive(Debug, Clone, Copy)]
pub enum Choice {
    Region(Screen, Rect),
    Cancel,
}

type Choose = Rc<dyn Fn(Choice)>;

/// 片付けると消える。
pub struct Selection(Vec<Retained<Panel>>);

impl Selection {
    /// すべてのディスプレイに出す。`hint` は、離すと何が起きるかと、取り消し方。`choose` は1回だけ呼ぶ。
    #[must_use]
    pub fn show(hint: &[&str], choose: impl Fn(Choice) + 'static, mtm: MainThreadMarker) -> Self {
        let is_done = Cell::new(false);
        let choose: Choose = Rc::new(move |choice| {
            if !is_done.replace(true) {
                choose(choice);
            }
        });
        let panels: Vec<_> = Screen::all(mtm)
            .into_iter()
            .map(|screen| {
                let place = screen.place(screen.whole());
                let panel = Panel::new(place, NSScreenSaverWindowLevel, true, mtm);
                let view = Area::new(screen, hint, choose.clone(), mtm);
                panel.setContentView(Some(&view));
                panel.setAcceptsMouseMovedEvents(true);
                panel.makeFirstResponder(Some(&view));
                panel.orderFrontRegardless();
                panel
            })
            .collect();
        let selection = Self(panels);
        selection.focus();
        selection
    }

    /// マウスのある画面で、案内を出し、Esc を受け取る。
    fn focus(&self) {
        let at = NSEvent::mouseLocation();
        let has_pointer = |panel: &&Retained<Panel>| {
            let NSRect { origin, size } = panel.frame();
            (origin.x..origin.x + size.width).contains(&at.x)
                && (origin.y..origin.y + size.height).contains(&at.y)
        };
        if let Some(panel) = self.0.iter().find(has_pointer).or(self.0.first()) {
            panel.makeKeyWindow();
            if let Some(view) = panel
                .contentView()
                .and_then(|view| view.downcast::<Area>().ok())
            {
                let at =
                    view.convertPoint_fromView(panel.mouseLocationOutsideOfEventStream(), None);
                view.point(Point { x: at.x, y: at.y });
            }
        }
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        for panel in &self.0 {
            panel.orderOut(None);
        }
    }
}

struct AreaState {
    screen: Screen,
    choose: Choose,
    shade: Retained<CAShapeLayer>,
    line: Retained<CAShapeLayer>,
    hint: Tag,
    size: RefCell<Tag>,
    from: Cell<Option<Point>>,
}

/// カーソルのそばに出す札。
struct Tag {
    view: Retained<Boxed>,
    size: Size,
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipArea"]
    #[ivars = AreaState]
    struct Area;

    unsafe impl NSObjectProtocol for Area {}

    impl Area {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_keys(&self) -> bool {
            true
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(resetCursorRects))]
        fn reset_cursor(&self) {
            self.addCursorRect_cursor(self.bounds(), &cross());
        }

        /// 別の画面に移ったら、その画面でキーを受け取り、十字にする。
        #[unsafe(method(mouseEntered:))]
        fn entered(&self, event: &NSEvent) {
            if self.ivars().from.get().is_none()
                && let Some(window) = self.window()
            {
                window.makeKeyWindow();
                cross().set();
                self.point(self.at(event));
            }
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            self.ivars().hint.view.setHidden(true);
        }

        #[unsafe(method(mouseMoved:))]
        fn moved(&self, event: &NSEvent) {
            self.point(self.at(event));
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, event: &NSEvent) {
            self.ivars().from.set(Some(self.at(event)));
            self.ivars().hint.view.setHidden(true);
        }

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, event: &NSEvent) {
            if let Some(from) = self.ivars().from.get() {
                self.drag(from, self.at(event));
            }
        }

        #[unsafe(method(mouseUp:))]
        fn released(&self, event: &NSEvent) {
            let Some(from) = self.ivars().from.take() else { return };
            let to = self.at(event);
            let region = Rect::dragged(from, to, self.ivars().screen.size);
            if region.is_click() {
                // 押しただけなら、選び直せるように初めの状態へ戻す。
                self.outline(None);
                self.ivars().size.borrow().view.setHidden(true);
                self.point(to);
            } else {
                (self.ivars().choose)(Choice::Region(self.ivars().screen, region));
            }
        }

        #[unsafe(method(rightMouseDown:))]
        fn cancelled(&self, _event: &NSEvent) {
            (self.ivars().choose)(Choice::Cancel);
        }

        /// Esc のほかのキーは、警告音を鳴らさずに捨てる。
        #[unsafe(method(keyDown:))]
        fn key(&self, event: &NSEvent) {
            if event.keyCode() == ESCAPE {
                (self.ivars().choose)(Choice::Cancel);
            }
        }
    }
);

impl Area {
    fn new(screen: Screen, hint: &[&str], choose: Choose, mtm: MainThreadMarker) -> Retained<Self> {
        let shade = CAShapeLayer::new();
        shade.setFillColor(Some(&DIM.fade(0.42).CGColor()));
        // SAFETY: QuartzCore が持つ定数。
        shade.setFillRule(unsafe { kCAFillRuleEvenOdd });
        let line = CAShapeLayer::new();
        line.setFillColor(None);
        line.setStrokeColor(Some(&NSColor::whiteColor().CGColor()));
        line.setLineWidth(1.5);

        let this = Self::alloc(mtm).set_ivars(AreaState {
            screen,
            choose,
            shade: shade.clone(),
            line: line.clone(),
            hint: Tag::new(hint, mtm),
            size: RefCell::new(Tag::new(&["0 × 0"], mtm)),
            from: Cell::new(None),
        });
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        let view: Retained<Self> =
            unsafe { msg_send![super(this), initWithFrame: rect(screen.whole())] };
        view.setWantsLayer(true);
        if let Some(layer) = view.layer() {
            layer.addSublayer(&shade);
            layer.addSublayer(&line);
        }
        view.addSubview(&view.ivars().hint.view);
        view.addSubview(&view.ivars().size.borrow().view);
        view.outline(None);
        track(
            &view,
            NSTrackingAreaOptions::MouseEnteredAndExited
                | NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::ActiveAlways
                | NSTrackingAreaOptions::InVisibleRect,
        );
        view
    }

    fn at(&self, event: &NSEvent) -> Point {
        let at = self.convertPoint_fromView(event.locationInWindow(), None);
        Point { x: at.x, y: at.y }
    }

    /// 引く前の案内を、カーソルに付ける。
    fn point(&self, at: Point) {
        if self.ivars().from.get().is_none() {
            self.ivars().hint.show(at, self.ivars().screen.size);
        }
    }

    fn drag(&self, from: Point, to: Point) {
        let region = Rect::dragged(from, to, self.ivars().screen.size);
        self.outline(Some(region));
        let tag = Tag::new(&[&region.label()], MainThreadMarker::from(self));
        self.addSubview(&tag.view);
        tag.show(to, self.ivars().screen.size);
        self.ivars().size.replace(tag).view.removeFromSuperview();
    }

    /// 選んだ範囲だけを明るく残す。
    fn outline(&self, region: Option<Rect>) {
        let shade = CGMutablePath::new();
        let line = CGMutablePath::new();
        // SAFETY: 変換は省略でき、パスはどちらも今作ったもの。
        unsafe {
            let whole = rect(self.ivars().screen.whole());
            CGMutablePath::add_rect(Some(&shade), std::ptr::null(), whole);
            if let Some(region) = region {
                CGMutablePath::add_rect(Some(&shade), std::ptr::null(), rect(region));
                // 線は範囲の外側に引く。
                let Rect {
                    x,
                    y,
                    width,
                    height,
                } = region;
                let out = Rect::new(x - 0.75, y - 0.75, width + 1.5, height + 1.5);
                CGMutablePath::add_rect(Some(&line), std::ptr::null(), rect(out));
            }
        }
        // 線がカーソルから遅れて付いてくるのを防ぐ。
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.ivars().shade.setPath(Some(&shade));
        self.ivars().line.setPath(Some(&line));
        CATransaction::commit();
    }
}

impl Tag {
    /// 2行目は、補足の色にする。
    fn new(lines: &[&str], mtm: MainThreadMarker) -> Self {
        let is_size = lines.len() == 1;
        let font = if is_size {
            NSFont::monospacedDigitSystemFontOfSize_weight(13.0, 0.3)
        } else {
            NSFont::systemFontOfSize(13.0)
        };
        let (side, top) = if is_size { (8.0, 4.0) } else { (12.0, 8.0) };
        let view = Boxed::new(Rect::new(0.0, 0.0, 0.0, 0.0), mtm);
        let (mut width, mut y): (f64, f64) = (0.0, top);
        for (at, line) in lines.iter().enumerate() {
            let color = if at == 0 { Color::INK } else { Color::SUB };
            let part = label(line, &font, color, mtm);
            let size = part.frame().size;
            part.setFrameOrigin(CGPoint::new(side - 2.0, y));
            view.addSubview(&part);
            width = width.max(size.width - 4.0);
            y += size.height;
        }
        let size = Size {
            width: (width + side * 2.0).ceil(),
            height: (y + top).ceil(),
        };
        view.setFrameSize(CGSize::new(size.width, size.height));
        view.setHidden(true);
        fill(&view, &Color::DARK.ns(), if is_size { RADIUS } else { 8.0 });
        Self { view, size }
    }

    fn show(&self, pointer: Point, screen: Size) {
        let at = near_pointer(pointer, self.size, screen);
        self.view
            .setFrameOrigin(CGPoint::new(at.x.round(), at.y.round()));
        self.view.setHidden(false);
    }
}

/// 明るい所でも暗い所でも見える十字。
fn cross() -> Retained<NSCursor> {
    const SIDE: f64 = 29.0;
    let draw = block2::RcBlock::new(|_: NSRect| {
        let middle = SIDE / 2.0;
        for (width, color) in [(3.0, NSColor::blackColor()), (1.0, NSColor::whiteColor())] {
            color.setFill();
            let half = width / 2.0;
            let end = if width > 1.0 { 0.0 } else { 1.0 };
            let long = SIDE - end * 2.0;
            for area in [
                Rect::new(end, middle - half, long, width),
                Rect::new(middle - half, end, width, long),
            ] {
                NSBezierPath::fillRect(rect(area));
            }
        }
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(CGSize::new(SIDE, SIDE), true, &draw);
    NSCursor::initWithImage_hotSpot(
        NSCursor::alloc(),
        &image,
        CGPoint::new(SIDE / 2.0, SIDE / 2.0),
    )
}

/// 画面に出さずに描く。見た目の確認に使う。`drag` がなければ、引く前の画面。
#[must_use]
pub fn draw(
    screen: Screen,
    hint: &[&str],
    drag: Option<(Point, Point)>,
    mtm: MainThreadMarker,
) -> Option<Vec<u8>> {
    let view = Area::new(screen, hint, Rc::new(|_| ()), mtm);
    match drag {
        Some((from, to)) => view.drag(from, to),
        None => view.point(Point {
            x: screen.size.width / 2.0,
            y: screen.size.height / 2.0,
        }),
    }
    png(&view)
}
