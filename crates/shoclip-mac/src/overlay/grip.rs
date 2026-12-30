//! つかんで動かせる面。停止ボタンや知らせの面は自分の窓を動かし、取っ手と、赤い枠の中は、撮影範囲を動かす。
//! 載せた部品も含めて、マウスを載せたときのカーソルを決める。

use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSCursor, NSEvent, NSTrackingAreaOptions, NSView};
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::NSPoint;
use shoclip_core::geometry::{Point, Rect};

use super::crab::Crab;
use super::cursor;
use super::handle::Handle;
use super::hud::Press;
use super::parts::{Button, rect, track};
use super::player::Slider;

/// これより長く止まっていたマウスが動いたら、載ったことを知らせ直す。
const REST: Duration = Duration::from_millis(150);

/// つかんだときに動かすもの。
pub(super) enum Moves {
    /// この面のある窓
    Window,
    /// 撮影範囲。動かすのは、知らせを受けた側
    Region(Rc<dyn Fn(Press)>),
}

pub(super) struct GripState {
    moves: Moves,
    /// つかんだときの、マウスと窓の位置（macOS の座標）
    from: Cell<Option<(CGPoint, CGPoint)>>,
    has_moved: Cell<bool>,
    /// 載っているマウスが、最後に動いた時刻
    pointed: Cell<Option<Instant>>,
    /// マウスが載ったことと、離れたことを知らせる先
    tell: OnceCell<Rc<dyn Fn(Press)>>,
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipGrip"]
    #[ivars = GripState]
    pub(super) struct Grip;

    unsafe impl NSObjectProtocol for Grip {}

    impl Grip {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// ほかのアプリを使っている間も、1回目のドラッグでつかめる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        /// 文字や絵の上でもつかめるようにする。自分で操作を受ける部品には渡す。
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, at: NSPoint) -> Option<Retained<NSView>> {
            // SAFETY: `NSView` の決まった処理を呼ぶだけ。
            let hit: Option<Retained<NSView>> = unsafe { msg_send![super(self), hitTest: at] };
            hit.map(|view| {
                let takes_mouse = view.isKindOfClass(Button::class())
                    || view.isKindOfClass(Self::class())
                    || view.isKindOfClass(Handle::class())
                    || view.isKindOfClass(Slider::class());
                if takes_mouse { view } else { self.retain_view() }
            })
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            self.point();
        }

        #[unsafe(method(mouseMoved:))]
        fn moved(&self, _event: &NSEvent) {
            self.point();
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            self.ivars().pointed.set(None);
            // つかんでいる間は、速く動かすと一瞬離れる。
            if NSEvent::pressedMouseButtons() == 0 {
                cursor::reset();
            }
            if let Some(tell) = self.ivars().tell.get() {
                tell(Press::Over);
            }
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, _event: &NSEvent) {
            let window = self.window().map(|window| window.frame().origin);
            let at = NSEvent::mouseLocation();
            self.ivars().from.set(Some((at, window.unwrap_or(at))));
            cursor::show(&NSCursor::closedHandCursor());
            if let Moves::Region(tell) = &self.ivars().moves {
                tell(Press::Grab);
            }
        }

        /// 窓が動いても狂わないように、画面でのマウスの位置から測る。
        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, _event: &NSEvent) {
            let Some((from, window)) = self.ivars().from.get() else { return };
            let now = NSEvent::mouseLocation();
            let (x, y) = (now.x - from.x, now.y - from.y);
            match &self.ivars().moves {
                Moves::Window => {
                    if let Some(panel) = self.window() {
                        panel.setFrameOrigin(CGPoint::new(window.x + x, window.y + y));
                        self.ivars().has_moved.set(true);
                    }
                }
                Moves::Region(tell) => tell(Press::Carry(Point { x, y: -y })),
            }
        }

        #[unsafe(method(mouseUp:))]
        fn released(&self, _event: &NSEvent) {
            self.ivars().from.set(None);
            cursor::show(&NSCursor::openHandCursor());
        }
    }
);

impl Grip {
    pub fn new(place: Rect, moves: Moves, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(GripState {
            moves,
            from: Cell::new(None),
            has_moved: Cell::new(false),
            pointed: Cell::new(None),
            tell: OnceCell::new(),
        });
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        unsafe { msg_send![super(this), initWithFrame: rect(place)] }
    }

    /// 窓の一番下の面に使う。載せた部品の分も、ここでカーソルを決める。
    pub fn watch(&self, tell: Option<Rc<dyn Fn(Press)>>) {
        if let Some(tell) = tell {
            let _ = self.ivars().tell.set(tell);
        }
        track(
            self,
            NSTrackingAreaOptions::MouseEnteredAndExited
                | NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::ActiveAlways
                | NSTrackingAreaOptions::InVisibleRect,
        );
    }

    fn point(&self) {
        let last = self.ivars().pointed.replace(Some(Instant::now()));
        if last.is_none_or(|at| at.elapsed() > REST)
            && let Some(tell) = self.ivars().tell.get()
        {
            tell(Press::Over);
        }
        let Some(window) = self.window() else { return };
        let at = window.convertPointFromScreen(NSEvent::mouseLocation());
        // SAFETY: 親を読むだけ。
        let parent = unsafe { self.superview() };
        let at = parent.map_or(at, |parent| parent.convertPoint_fromView(at, None));
        match self.cursor_at(at) {
            Some(cursor) => cursor::show(&cursor),
            None => cursor::reset(),
        }
    }

    /// `at`（親の座標）に載せたときのカーソル。何もできない所なら `None`。
    pub fn cursor_at(&self, at: CGPoint) -> Option<Retained<NSCursor>> {
        // SAFETY: `NSView` の決まった処理を呼ぶだけ。
        let part: Option<Retained<NSView>> = unsafe { msg_send![super(self), hitTest: at] };
        let part = part?;
        if part.isKindOfClass(Button::class()) || part.isKindOfClass(Slider::class()) {
            return Some(NSCursor::pointingHandCursor());
        }
        // SAFETY: 親を読むだけ。
        let parent = unsafe { self.superview() };
        let at = self.convertPoint_fromView(at, parent.as_deref());
        if let Some(handle) = part.downcast_ref::<Handle>() {
            return handle.cursor_at(handle.convertPoint_fromView(at, Some(self)));
        }
        // カニのまわりは透明で、クリックは下のアプリに通る。
        let crab = self
            .subviews()
            .iter()
            .find_map(|view| Some(view.downcast_ref::<Crab>()?.body()));
        let is_part = !std::ptr::eq::<NSView>(&*part, &**self);
        let is_solid = is_part || crab.is_none_or(|body| holds(body, at));
        is_solid.then(NSCursor::openHandCursor)
    }

    /// マウスが載っていれば、最後に動いてからの長さ。
    pub fn since_pointed(&self) -> Option<Duration> {
        Some(self.ivars().pointed.get()?.elapsed())
    }

    fn retain_view(&self) -> Retained<NSView> {
        objc2::Message::retain(self).into_super()
    }

    /// 利用者が窓を動かしたか。
    pub fn has_moved(&self) -> bool {
        self.ivars().has_moved.get()
    }

    pub fn is_held(&self) -> bool {
        self.ivars().from.get().is_some()
    }
}

fn holds(area: CGRect, at: CGPoint) -> bool {
    let (x, y) = (at.x - area.origin.x, at.y - area.origin.y);
    (0.0..area.size.width).contains(&x) && (0.0..area.size.height).contains(&y)
}

/// `frame` を `area` に収めたときの、左下の位置。
pub(super) fn within(frame: CGRect, area: CGRect) -> CGPoint {
    let place = |at: f64, side: f64, start: f64, long: f64| at.min(start + long - side).max(start);
    let (origin, size) = (area.origin, area.size);
    CGPoint::new(
        place(frame.origin.x, frame.size.width, origin.x, size.width),
        place(frame.origin.y, frame.size.height, origin.y, size.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_pushed_back_onto_the_display() {
        let area = rect(Rect::new(-1440.0, 50.0, 1440.0, 800.0));
        let put = |x, y| {
            let at = within(rect(Rect::new(x, y, 500.0, 100.0)), area);
            (at.x, at.y)
        };

        assert_eq!(put(-1000.0, 300.0), (-1000.0, 300.0));
        assert_eq!(put(-1500.0, 0.0), (-1440.0, 50.0));
        assert_eq!(put(0.0, 900.0), (-500.0, 750.0));
    }
}
