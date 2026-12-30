//! 知らせの縮小画像。つかんで、ほかのアプリへドラッグできる。

use std::cell::RefCell;
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
};
use objc2_app_kit::{
    NSCursor, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession,
    NSDraggingSource, NSEvent, NSImageView, NSTrackingAreaOptions,
};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_foundation::NSArray;
use shoclip_core::geometry::Rect;

use super::parts::{Color, rect, text, track};
use crate::clipboard::url;

thread_local! {
    /// ドラッグしている間、知らせを片付けても残しておく。
    static HELD: RefCell<Option<Retained<Handle>>> = const { RefCell::new(None) };
}

/// どこかへドラッグしている途中か。
pub(super) fn is_dragged() -> bool {
    HELD.with_borrow(Option::is_some)
}

define_class!(
    // SAFETY: `NSImageView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSImageView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipHandle"]
    #[ivars = Vec<PathBuf>]
    pub(super) struct Handle;

    unsafe impl NSObjectProtocol for Handle {}

    impl Handle {
        /// ほかのアプリを使っている間も、1回目のドラッグでつかめる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            NSCursor::openHandCursor().set();
            self.light(true);
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            NSCursor::arrowCursor().set();
            self.light(false);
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
        fn ended(&self, _: &NSDraggingSession, _: CGPoint, _: NSDragOperation) {
            HELD.set(None);
        }
    }
);

impl Handle {
    /// `tip` は、`files` をドラッグできることの案内。
    pub fn new(
        place: Rect,
        files: Vec<PathBuf>,
        tip: &str,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let can_drag = !files.is_empty();
        let this = Self::alloc(mtm).set_ivars(files);
        let handle: Retained<Self> =
            // SAFETY: `NSImageView` の決まった初期化を呼ぶだけ。
            unsafe { msg_send![super(this), initWithFrame: rect(place)] };
        if can_drag {
            handle.setToolTip(Some(&text(tip)));
            track(
                &handle,
                NSTrackingAreaOptions::MouseEnteredAndExited
                    | NSTrackingAreaOptions::ActiveAlways
                    | NSTrackingAreaOptions::InVisibleRect,
            );
        }
        handle
    }

    /// 縁を光らせて、つかめることを示す。
    fn light(&self, is_lit: bool) {
        if let Some(layer) = self.layer() {
            layer.setBorderColor(Some(&Color::INK.ns().CGColor()));
            layer.setBorderWidth(if is_lit { 2.0 } else { 0.0 });
        }
    }

    fn items(&self) -> Vec<Retained<NSDraggingItem>> {
        let urls = self.ivars().iter().filter_map(|file| url(file));
        let picture = self.image();
        let mut place = self.bounds();
        if let Some(size) = picture.as_ref().map(|picture| picture.size()) {
            // 枠いっぱいに渡すと、細長い絵が引き伸ばされる。
            let scale = (place.size.width / size.width).min(place.size.height / size.height);
            let (width, height) = (size.width * scale, size.height * scale);
            place.origin.x += (place.size.width - width) / 2.0;
            place.origin.y += (place.size.height - height) / 2.0;
            place.size = CGSize::new(width, height);
        }
        urls.map(|url| {
            let item = NSDraggingItem::initWithPasteboardWriter(
                NSDraggingItem::alloc(),
                ProtocolObject::from_ref(&*url),
            );
            // SAFETY: 中身は `NSImage`。
            unsafe {
                item.setDraggingFrame_contents(place, picture.as_deref().map(AsRef::as_ref));
            }
            item
        })
        .collect()
    }

    fn carry(&self, event: &NSEvent) {
        let items = self.items();
        if items.is_empty() {
            return;
        }
        HELD.set(Some(self.retain()));
        self.beginDraggingSessionWithItems_event_source(
            &NSArray::from_retained_slice(&items),
            event,
            ProtocolObject::from_ref(self),
        );
    }
}
