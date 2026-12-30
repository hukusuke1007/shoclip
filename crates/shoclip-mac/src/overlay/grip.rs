//! つかんで動かせる面。停止ボタンや知らせの面は自分の窓を動かし、取っ手と、赤い枠の中は、撮影範囲を動かす。

use std::cell::Cell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSCursor, NSEvent, NSTrackingAreaOptions, NSView};
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::NSPoint;
use shoclip_core::geometry::{Point, Rect};

use super::hud::Press;
use super::parts::{Button, rect, track};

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
                    || view.isKindOfClass(super::handle::Handle::class())
                    || view.isKindOfClass(super::player::Slider::class());
                if takes_mouse { view } else { self.retain_view() }
            })
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            if self.ivars().from.get().is_none() {
                NSCursor::openHandCursor().set();
            }
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            if self.ivars().from.get().is_none() {
                NSCursor::arrowCursor().set();
            }
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, _event: &NSEvent) {
            let window = self.window().map(|window| window.frame().origin);
            let at = NSEvent::mouseLocation();
            self.ivars().from.set(Some((at, window.unwrap_or(at))));
            if let Moves::Region(tell) = &self.ivars().moves {
                NSCursor::closedHandCursor().set();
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
            if matches!(self.ivars().moves, Moves::Region(_)) {
                NSCursor::openHandCursor().set();
            }
        }
    }
);

impl Grip {
    pub fn new(place: Rect, moves: Moves, mtm: MainThreadMarker) -> Retained<Self> {
        let shows_hand = matches!(moves, Moves::Region(_));
        let this = Self::alloc(mtm).set_ivars(GripState {
            moves,
            from: Cell::new(None),
            has_moved: Cell::new(false),
        });
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        let grip: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: rect(place)] };
        if shows_hand {
            track(
                &grip,
                NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
            );
        }
        grip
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
