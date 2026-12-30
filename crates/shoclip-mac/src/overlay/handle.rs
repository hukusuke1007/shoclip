//! 知らせの写真。つかむと、ファイルをほかのアプリへドラッグできる。動画なら、辺や角をつかむと大きさを変えられる。

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObjectProtocol, ProtocolObject};
use objc2::{
    AnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class,
    msg_send,
};
use objc2_app_kit::{
    NSAnimationContext, NSBezierPath, NSCursor, NSDragOperation, NSDraggingContext,
    NSDraggingDestination, NSDraggingInfo, NSDraggingItem, NSDraggingItemEnumerationOptions,
    NSDraggingSession, NSDraggingSource, NSEvent, NSImage, NSPasteboardTypeFileURL,
    NSPopUpMenuWindowLevel, NSScreenSaverWindowLevel, NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSURL};
use shoclip_core::geometry::{Point, Rect, Side};

use super::crab::Crab;
use super::cursor;
use super::hud::Press;
use super::parts::{Boxed, Button, Color, Panel, arrow_for, name, png, rect, track};
use crate::clipboard::url;

/// マウスを載せると浮く高さ。部品の一番上に、この分を空けておく。
pub(super) const LIFT: f64 = 3.0;

thread_local! {
    /// ドラッグしている間、知らせを片付けても残しておく。
    static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

struct Held {
    _handle: Retained<Handle>,
    /// 知らせに重ねる、見えない窓。写真を戻したときに、下のアプリに落とさせない
    net: Retained<Panel>,
    /// 運んでいる写真より手前に出すカニ。戻すときに、写真がカニの後ろへ入る
    front: Retained<Panel>,
    /// カニが受け取ったか
    is_back: Rc<Cell<bool>>,
}

impl Drop for Held {
    fn drop(&mut self) {
        self.net.orderOut(None);
        self.front.orderOut(None);
    }
}

/// 戻せる範囲が、知らせの外に広がる幅。
const AROUND: f64 = 14.0;

/// 押したまま、これより動かしたらドラッグとみなす。
const SLIP: f64 = 3.0;

/// 角から、縦と横の両方をつかめる長さ。
const CORNER: f64 = 18.0;

/// 辺から、大きさを変えられる幅。ガラスのふちより少し広い。
const EDGE: f64 = 8.0;

/// 運んでいる写真の、幅の上限。
const WIDEST: f64 = 216.0;

/// カニに戻すときの操作。写すことにすると、カーソルに「＋」が付く。
const BACK: NSDragOperation = NSDragOperation::Generic;

/// どこかへドラッグしている途中か。
pub(super) fn is_dragged() -> bool {
    HELD.with_borrow(Option::is_some)
}

pub(super) struct Offer {
    pub files: Vec<PathBuf>,
    pub image: Option<Retained<NSImage>>,
    /// 写真と、その上に載せるもの
    pub photo: Retained<Boxed>,
    /// 写真を差し出しているカニ
    pub crab: Retained<Crab>,
    pub tell: Rc<dyn Fn(Press)>,
    /// 押すと再生でき、大きさを変えられるか
    pub can_play: bool,
}

pub(super) struct HandleState {
    offer: Offer,
    /// 押した所。ドラッグを始めたら消す
    from: Cell<Option<CGPoint>>,
    /// 大きさを変えるためにつかんだ所と角
    pulled: Cell<Option<(CGPoint, Side)>>,
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipHandle"]
    #[ivars = HandleState]
    pub(super) struct Handle;

    unsafe impl NSObjectProtocol for Handle {}

    impl Handle {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// 載せた札の上でもつかめるようにする。閉じるボタンだけは、そのまま渡す。
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, at: NSPoint) -> Option<Retained<NSView>> {
            // SAFETY: `NSView` の決まった処理を呼ぶだけ。
            let part: Option<Retained<NSView>> = unsafe { msg_send![super(self), hitTest: at] };
            part.map(|part| {
                if part.isKindOfClass(Button::class()) {
                    part
                } else {
                    self.retain().into_super()
                }
            })
        }

        /// ほかのアプリを使っている間も、1回目のドラッグでつかめる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            self.lift(true);
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            self.lift(false);
        }

        #[unsafe(method(mouseDown:))]
        fn pressed(&self, _event: &NSEvent) {
            let at = NSEvent::mouseLocation();
            let place = self.window().map(|window| {
                self.convertPoint_fromView(window.convertPointFromScreen(at), None)
            });
            if let Some(side) = place.and_then(|place| self.side(place)) {
                self.ivars().pulled.set(Some((at, side)));
                (self.offer().tell)(Press::Grab);
            } else {
                self.ivars().from.set(Some(at));
            }
        }

        /// 押しただけのつもりでも、少しは動く。`SLIP` を超えたら運び始める。
        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, event: &NSEvent) {
            let now = NSEvent::mouseLocation();
            if let Some((from, side)) = self.ivars().pulled.get() {
                let by = Point { x: now.x - from.x, y: from.y - now.y };
                return (self.offer().tell)(Press::Size(side, by));
            }
            let has_left =
                |from: CGPoint| (now.x - from.x).hypot(now.y - from.y) > SLIP;
            if self.ivars().from.get().is_some_and(has_left) && !is_dragged() {
                self.ivars().from.set(None);
                self.carry(event);
            }
        }

        #[unsafe(method(mouseUp:))]
        fn released(&self, _event: &NSEvent) {
            if self.ivars().pulled.take().is_some() {
                return (self.offer().tell)(Press::Release);
            }
            let is_click = self.ivars().from.take().is_some();
            if is_click && self.offer().can_play {
                (self.offer().tell)(Press::Play);
            }
        }
    }

    impl Handle {
        /// トラックパッドのピンチ。
        #[unsafe(method(magnifyWithEvent:))]
        fn pinched(&self, event: &NSEvent) {
            if self.offer().can_play {
                (self.offer().tell)(Press::Zoom(event.magnification()));
            }
        }
    }

    unsafe impl NSDraggingSource for Handle {
        /// ほかのアプリには、写すだけにする。移すのを許すと、Finder に落としたときに元のファイルが動く。
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn allowed(&self, _: &NSDraggingSession, context: NSDraggingContext) -> NSDragOperation {
            if context == NSDraggingContext::WithinApplication {
                BACK
            } else {
                NSDragOperation::Copy
            }
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn ended(&self, _: &NSDraggingSession, _: CGPoint, done: NSDragOperation) {
            self.offer().crab.setHidden(false);
            let is_back = HELD.with_borrow(|held| held.as_ref().is_some_and(|held| held.is_back.get()));
            if is_back || done == NSDragOperation::None {
                self.let_go(false);
                (self.offer().tell)(Press::Returned);
            } else {
                (self.offer().tell)(Press::Given);
            }
            // 知らせが先に片付いていると、ここで自分も消える。最後に呼ぶ。
            HELD.set(None);
        }
    }
);

define_class!(
    /// 戻した写真を受け取る面。断ると、macOS が写真を膨らませて消す。
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipNet"]
    #[ivars = Catch]
    struct Net;

    unsafe impl NSObjectProtocol for Net {}

    impl Net {
        #[unsafe(method(drawRect:))]
        fn draw(&self, _dirty: NSRect) {
            if self.ivars().is_over.get() {
                self.paint();
            }
        }
    }

    unsafe impl NSDraggingDestination for Net {
        #[unsafe(method(draggingEntered:))]
        fn entered(&self, _: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            self.turn(true);
            BACK
        }

        /// カニの手元にすぐ写真を出すので、運んでいた絵は動かさずに消す。
        #[unsafe(method(prepareForDragOperation:))]
        fn prepare(&self, drag: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            self.clear(drag);
            true
        }

        #[unsafe(method(performDragOperation:))]
        fn perform(&self, _: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            self.ivars().is_back.set(true);
            true
        }

        #[unsafe(method(draggingExited:))]
        fn exited(&self, _: Option<&ProtocolObject<dyn NSDraggingInfo>>) {
            self.turn(false);
        }
    }
);

struct Catch {
    /// 写真が、戻せる範囲に入っているか
    is_over: Cell<bool>,
    is_back: Rc<Cell<bool>>,
    crab: Retained<Crab>,
}

impl Net {
    fn new(size: CGSize, crab: Retained<Crab>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Catch {
            is_over: Cell::new(false),
            is_back: Rc::default(),
            crab,
        });
        let place = CGRect::new(CGPoint::ZERO, size);
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        unsafe { msg_send![super(this), initWithFrame: place] }
    }

    /// 運んでいる絵を空にする。
    fn clear(&self, drag: &ProtocolObject<dyn NSDraggingInfo>) {
        let clear = RcBlock::new(
            |item: NonNull<NSDraggingItem>, _: isize, _: NonNull<Bool>| {
                // SAFETY: 呼ばれている間は有効。`None` を渡すと、絵がなくなる。
                unsafe { item.as_ref().setImageComponentsProvider(None) };
            },
        );
        // SAFETY: 読むのは URL だけで、追加の条件はない。
        unsafe {
            drag.enumerateDraggingItemsWithOptions_forView_classes_searchOptions_usingBlock(
                NSDraggingItemEnumerationOptions::empty(),
                Some(self),
                &NSArray::from_slice(&[NSURL::class()]),
                &NSDictionary::new(),
                &clear,
            );
        }
    }

    /// 範囲に入ったら、囲みを出し、カニのハサミを閉じる。
    fn turn(&self, is_over: bool) {
        self.ivars().is_over.set(is_over);
        self.ivars().crab.open(!is_over);
        self.setNeedsDisplay(true);
    }

    /// 戻せる範囲を囲む。どの背景でも見えるように、中は灰色、線は白に暗い縁を付ける。
    fn paint(&self) {
        let CGSize { width, height } = self.bounds().size;
        let area = Rect::new(3.0, 3.0, width - 6.0, height - 6.0);
        let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect(area), 26.0, 26.0);
        Color::RIM.fade(0.16).setFill();
        path.fill();
        for (color, width) in [(Color::DARK, 4.0), (Color::WHITE, 2.0)] {
            color.ns().setStroke();
            path.setLineWidth(width);
            path.stroke();
        }
    }
}

/// 戻せる範囲の囲みを、画面に出さずに描く。`size` は知らせの大きさ。見た目の確認に使う。
#[must_use]
pub fn draw_catch(width: f64, height: f64, mtm: MainThreadMarker) -> Option<Vec<u8>> {
    let size = CGSize::new(width + AROUND * 2.0, height + AROUND * 2.0);
    let net = Net::new(size, Crab::new(0.0, 0.0, false, mtm), mtm);
    net.turn(true);
    png(&net)
}

/// 写真を運んでいる間、知らせの場所を覆う。透明な所も受け取らないと、写真のあった所から下のアプリに落ちる。
fn net(
    notice: CGRect,
    crab: Retained<Crab>,
    mtm: MainThreadMarker,
) -> (Retained<Panel>, Rc<Cell<bool>>) {
    let over = CGRect::new(
        CGPoint::new(notice.origin.x - AROUND, notice.origin.y - AROUND),
        CGSize::new(
            notice.size.width + AROUND * 2.0,
            notice.size.height + AROUND * 2.0,
        ),
    );
    let panel = Panel::new(over, NSPopUpMenuWindowLevel + 1, false, mtm);
    let view = Net::new(over.size, crab, mtm);
    // SAFETY: macOS が持つ定数を読むだけ。
    let file = unsafe { NSPasteboardTypeFileURL };
    view.registerForDraggedTypes(&NSArray::from_slice(&[file]));
    panel.setContentView(Some(&view));
    panel.catch_mouse();
    panel.orderFrontRegardless();
    (panel, view.ivars().is_back.clone())
}

/// 運んでいる写真は、ふつうの窓より手前に描かれる。その上にカニを出す。マウスは受け取らず、`net` に通す。
fn front(place: CGRect, crab: &Crab, mtm: MainThreadMarker) -> Retained<Panel> {
    let panel = Panel::new(place, NSScreenSaverWindowLevel, false, mtm);
    panel.setIgnoresMouseEvents(true);
    panel.setContentView(Some(crab));
    panel.orderFrontRegardless();
    panel
}

impl Handle {
    /// `tip` は、ドラッグできることの案内。
    pub fn new(place: Rect, offer: Offer, tip: &str, mtm: MainThreadMarker) -> Retained<Self> {
        let can_drag = !offer.files.is_empty();
        let this = Self::alloc(mtm).set_ivars(HandleState {
            offer,
            from: Cell::new(None),
            pulled: Cell::new(None),
        });
        let handle: Retained<Self> =
            // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
            unsafe { msg_send![super(this), initWithFrame: rect(place)] };
        handle.addSubview(&handle.offer().photo);
        if can_drag {
            // 見た目で伝わるので、案内は VoiceOver にだけ出す。
            name(&handle, tip);
            track(
                &handle,
                NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
            );
        }
        handle
    }

    fn offer(&self) -> &Offer {
        &self.ivars().offer
    }

    /// `at` にある、写真の辺か角。大きさを変えられなければ `None`。
    fn side(&self, at: CGPoint) -> Option<Side> {
        let Offer {
            photo,
            crab,
            can_play,
            ..
        } = self.offer();
        // 下の辺の真ん中には、写真を差し出しているハサミがある。
        let claws = crab.body();
        let is_on_claws = at.x > claws.origin.x
            && at.x < claws.origin.x + claws.size.width
            && at.y > claws.origin.y - self.frame().origin.y;
        if !can_play || is_on_claws {
            return None;
        }
        let CGRect { origin, size } = photo.frame();
        let area = Rect::new(origin.x, origin.y, size.width, size.height);
        let at = Point { x: at.x, y: at.y };
        let corner = Side::at(area, at, CORNER);
        if corner.is_corner() {
            return Some(corner);
        }
        let edge = Side::at(area, at, EDGE);
        (edge.x != 0 || edge.y != 0).then_some(edge)
    }

    /// `at` に載せたときのカーソル。渡すものがなければ `None`。
    pub fn cursor_at(&self, at: CGPoint) -> Option<Retained<NSCursor>> {
        if let Some(side) = self.side(at) {
            return Some(arrow_for(side));
        }
        (!self.offer().files.is_empty()).then(NSCursor::openHandCursor)
    }

    /// 少し浮かせて、つかめることを示す。
    fn lift(&self, is_up: bool) {
        let to = CGPoint::new(0.0, if is_up { 0.0 } else { LIFT });
        NSAnimationContext::beginGrouping();
        NSAnimationContext::currentContext().setDuration(0.16);
        // SAFETY: `animator` は、同じクラスのものとして扱える代わりを返す。
        let photo: Retained<NSView> = unsafe { msg_send![&*self.offer().photo, animator] };
        photo.setFrameOrigin(to);
        NSAnimationContext::endGrouping();
    }

    /// 写真を渡している間は、カニの手元から消す。
    fn let_go(&self, is_gone: bool) {
        self.offer().photo.setHidden(is_gone);
        self.offer().crab.open(is_gone);
    }

    /// `at` は、つかんだ所。
    fn items(&self, at: CGPoint) -> Vec<Retained<NSDraggingItem>> {
        let Offer {
            files,
            image,
            photo,
            ..
        } = self.offer();
        let mut place = photo.frame();
        // 大きくした写真をそのまま運ぶと、落とす先が隠れる。
        let small = (WIDEST / place.size.width).min(1.0);
        place.origin.x = at.x - (at.x - place.origin.x) * small;
        place.origin.y = at.y - (at.y - place.origin.y) * small;
        place.size = CGSize::new(place.size.width * small, place.size.height * small);
        if let Some(size) = image.as_ref().map(|image| image.size()) {
            // 枠いっぱいに渡すと、細長い絵が引き伸ばされる。
            let scale = (place.size.width / size.width).min(place.size.height / size.height);
            let (width, height) = (size.width * scale, size.height * scale);
            place.origin.x += (place.size.width - width) / 2.0;
            place.origin.y += (place.size.height - height) / 2.0;
            place.size = CGSize::new(width, height);
        }
        let urls = files.iter().filter_map(|file| url(file));
        urls.map(|url| {
            let item = NSDraggingItem::initWithPasteboardWriter(
                NSDraggingItem::alloc(),
                ProtocolObject::from_ref(&*url),
            );
            // SAFETY: 中身は `NSImage`。
            unsafe {
                item.setDraggingFrame_contents(place, image.as_deref().map(AsRef::as_ref));
            }
            item
        })
        .collect()
    }

    fn carry(&self, event: &NSEvent) {
        let at = self.convertPoint_fromView(event.locationInWindow(), None);
        let items = self.items(at);
        let (Some(window), false) = (self.window(), items.is_empty()) else {
            return;
        };
        let crab = &self.offer().crab;
        let twin = crab.twin();
        let place = window.convertRectToScreen(crab.convertRect_toView(crab.bounds(), None));
        let (net, is_back) = net(window.frame(), twin.clone(), self.mtm());
        HELD.set(Some(Held {
            _handle: self.retain(),
            net,
            is_back,
            front: front(place, &twin, self.mtm()),
        }));
        twin.open(true);
        crab.setHidden(true);
        // 運んでいる間のカーソルは、macOS が決める。
        cursor::reset();
        (self.offer().tell)(Press::Taken);
        self.beginDraggingSessionWithItems_event_source(
            &NSArray::from_retained_slice(&items),
            event,
            ProtocolObject::from_ref(self),
        );
        self.let_go(true);
    }
}
