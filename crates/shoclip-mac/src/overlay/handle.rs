//! 知らせの写真。どこをつかんでも、ファイルをほかのアプリへドラッグできる。

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
};
use objc2_app_kit::{
    NSAnimationContext, NSCursor, NSDragOperation, NSDraggingContext, NSDraggingDestination,
    NSDraggingInfo, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSEvent, NSImage,
    NSPasteboardTypeFileURL, NSPopUpMenuWindowLevel, NSTrackingAreaOptions, NSView,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSPoint};
use shoclip_core::geometry::Rect;

use super::crab::Crab;
use super::hud::Press;
use super::parts::{Boxed, Panel, name, rect, track};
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
}

impl Drop for Held {
    fn drop(&mut self) {
        self.net.orderOut(None);
    }
}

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
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipHandle"]
    #[ivars = Offer]
    pub(super) struct Handle;

    unsafe impl NSObjectProtocol for Handle {}

    impl Handle {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// 載せた札の上でもつかめるようにする。
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, at: NSPoint) -> Option<Retained<NSView>> {
            let CGRect { origin, size } = self.frame();
            let is_inside = (origin.x..origin.x + size.width).contains(&at.x)
                && (origin.y..origin.y + size.height).contains(&at.y);
            is_inside.then(|| self.retain().into_super())
        }

        /// ほかのアプリを使っている間も、1回目のドラッグでつかめる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            NSCursor::openHandCursor().set();
            self.lift(true);
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            NSCursor::arrowCursor().set();
            self.lift(false);
        }

        /// 何もしない。親に渡すと、続くドラッグが届かない。
        #[unsafe(method(mouseDown:))]
        fn pressed(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, event: &NSEvent) {
            if !is_dragged() {
                self.carry(event);
            }
        }
    }

    unsafe impl NSDraggingSource for Handle {
        /// 写すだけにする。移すのを許すと、Finder に落としたときに元のファイルが動く。
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn allowed(&self, _: &NSDraggingSession, _: NSDraggingContext) -> NSDragOperation {
            NSDragOperation::Copy
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn ended(&self, _: &NSDraggingSession, _: CGPoint, done: NSDragOperation) {
            if done == NSDragOperation::None {
                self.let_go(false);
                (self.ivars().tell)(Press::Returned);
            } else {
                (self.ivars().tell)(Press::Given);
            }
            HELD.set(None);
        }
    }
);

define_class!(
    /// 落とせるものを受け取る面。何もしないと返すので、写真はカニに戻る。
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipNet"]
    struct Net;

    unsafe impl NSObjectProtocol for Net {}

    unsafe impl NSDraggingDestination for Net {
        #[unsafe(method(draggingEntered:))]
        fn entered(&self, _: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            NSDragOperation::None
        }
    }
);

/// 写真を運んでいる間、知らせの場所を覆う。透明な所も受け取らないと、写真のあった所から下のアプリに落ちる。
fn net(over: CGRect, mtm: MainThreadMarker) -> Retained<Panel> {
    let panel = Panel::new(over, NSPopUpMenuWindowLevel + 1, false, mtm);
    let this = Net::alloc(mtm).set_ivars(());
    let place = CGRect::new(CGPoint::ZERO, over.size);
    // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
    let view: Retained<Net> = unsafe { msg_send![super(this), initWithFrame: place] };
    // SAFETY: macOS が持つ定数を読むだけ。
    let file = unsafe { NSPasteboardTypeFileURL };
    view.registerForDraggedTypes(&NSArray::from_slice(&[file]));
    panel.setContentView(Some(&view));
    panel.catch_mouse();
    panel.orderFrontRegardless();
    panel
}

impl Handle {
    /// `tip` は、ドラッグできることの案内。
    pub fn new(place: Rect, offer: Offer, tip: &str, mtm: MainThreadMarker) -> Retained<Self> {
        let can_drag = !offer.files.is_empty();
        let this = Self::alloc(mtm).set_ivars(offer);
        let handle: Retained<Self> =
            // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
            unsafe { msg_send![super(this), initWithFrame: rect(place)] };
        handle.addSubview(&handle.ivars().photo);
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

    /// 少し浮かせて、つかめることを示す。
    fn lift(&self, is_up: bool) {
        let to = CGPoint::new(0.0, if is_up { 0.0 } else { LIFT });
        NSAnimationContext::beginGrouping();
        NSAnimationContext::currentContext().setDuration(0.16);
        // SAFETY: `animator` は、同じクラスのものとして扱える代わりを返す。
        let photo: Retained<NSView> = unsafe { msg_send![&*self.ivars().photo, animator] };
        photo.setFrameOrigin(to);
        NSAnimationContext::endGrouping();
    }

    /// 写真を渡している間は、カニの手元から消す。
    fn let_go(&self, is_gone: bool) {
        self.ivars().photo.setHidden(is_gone);
        self.ivars().crab.open(is_gone);
        if let Some(window) = self.window() {
            window.invalidateShadow();
        }
    }

    fn items(&self) -> Vec<Retained<NSDraggingItem>> {
        let Offer {
            files,
            image,
            photo,
            ..
        } = self.ivars();
        let mut place = photo.frame();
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
        let items = self.items();
        let (Some(window), false) = (self.window(), items.is_empty()) else {
            return;
        };
        HELD.set(Some(Held {
            _handle: self.retain(),
            net: net(window.frame(), self.mtm()),
        }));
        (self.ivars().tell)(Press::Taken);
        self.beginDraggingSessionWithItems_event_source(
            &NSArray::from_retained_slice(&items),
            event,
            ProtocolObject::from_ref(self),
        );
        self.let_go(true);
    }
}
