//! 録画中の赤い枠の、つかめる所。ドラッグすると、撮影範囲の大きさを変えられる。

use std::cell::Cell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSEvent, NSTrackingAreaOptions, NSView};
use objc2_core_foundation::{CGPoint, CGRect};
use shoclip_core::geometry::{Point, Rect, Side};

use super::cursor::{self, Pointed};
use super::hud::Press;
use super::parts::{arrow_for, rect, side_at, track};

/// 角から、縦と横の両方をつかめる長さ。
const CORNER: f64 = 20.0;

pub(super) struct EdgeState {
    /// 撮影範囲（macOS の座標）
    region: Rc<Cell<CGRect>>,
    tell: Rc<dyn Fn(Press)>,
    /// 枠の4辺で共有する
    pointed: Rc<Pointed>,
    /// つかんだ所と端
    held: Cell<Option<(CGPoint, Side)>>,
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipEdge"]
    #[ivars = EdgeState]
    pub(super) struct Edge;

    unsafe impl NSObjectProtocol for Edge {}

    impl Edge {
        /// ほかのアプリを使っている間も、1回目のドラッグでつかめる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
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
            if self.ivars().held.get().is_none() {
                cursor::reset();
                self.ivars().pointed.leave();
                (self.ivars().tell)(Press::Over);
            }
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, _event: &NSEvent) {
            let at = NSEvent::mouseLocation();
            self.ivars().held.set(Some((at, self.side(at))));
            (self.ivars().tell)(Press::Grab);
        }

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, _event: &NSEvent) {
            let Some((from, side)) = self.ivars().held.get() else { return };
            let now = NSEvent::mouseLocation();
            let by = Point { x: now.x - from.x, y: from.y - now.y };
            (self.ivars().tell)(Press::Stretch(side, by));
        }

        #[unsafe(method(mouseUp:))]
        fn released(&self, _event: &NSEvent) {
            if self.ivars().held.take().is_some() {
                (self.ivars().tell)(Press::Release);
            }
        }
    }
);

impl Edge {
    pub fn new(
        region: Rc<Cell<CGRect>>,
        pointed: Rc<Pointed>,
        tell: Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(EdgeState {
            region,
            tell,
            pointed,
            held: Cell::new(None),
        });
        let place = rect(Rect::new(0.0, 0.0, 0.0, 0.0));
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        let edge: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: place] };
        track(
            &edge,
            NSTrackingAreaOptions::MouseEnteredAndExited
                | NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::ActiveAlways
                | NSTrackingAreaOptions::InVisibleRect,
        );
        edge
    }

    fn side(&self, at: CGPoint) -> Side {
        side_at(self.ivars().region.get(), at, CORNER)
    }

    fn point(&self) {
        if self.ivars().held.get().is_none() {
            cursor::show(&arrow_for(self.side(NSEvent::mouseLocation())));
            if self.ivars().pointed.touch() {
                (self.ivars().tell)(Press::Over);
            }
        }
    }
}
