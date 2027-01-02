//! 重ねて出す窓に共通の部品。

use std::sync::atomic::{AtomicBool, Ordering};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, available, define_class, msg_send,
    sel,
};
use objc2_app_kit::{
    NSBackingStoreType, NSBitmapImageFileType, NSButton, NSColor, NSCursor,
    NSCursorFrameResizeDirections, NSCursorFrameResizePosition, NSEvent, NSFont,
    NSFontAttributeName, NSForegroundColorAttributeName, NSLineBreakMode, NSNormalWindowLevel,
    NSPanel, NSTextField, NSTrackingArea, NSTrackingAreaOptions, NSView, NSWindowAnimationBehavior,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSAttributedString, NSDictionary, NSRect, NSString};
use shoclip_core::geometry::{Point, Rect, Side};

use super::cursor;

pub(super) const RADIUS: f64 = 6.0;

/// 0xRRGGBB
#[derive(Clone, Copy)]
pub(super) struct Color(pub u32);

impl Color {
    pub const DARK: Self = Self(0x1c_1c1e);
    pub const INK: Self = Self(0xf6_f6f7);
    pub const WHITE: Self = Self(0xff_ffff);
    pub const BAD: Self = Self(0x9c_2a12);
    pub const SUB: Self = Self(0xbc_bcc3);
    /// 暗い面の縁
    pub const RIM: Self = Self(0x6a_6a70);
    /// 暗い面のボタンに、マウスを載せたとき
    pub const HOVER: Self = Self(0x3a_3a3e);
    pub const STOP: Self = Self(0xd4_2a1e);
    pub const STOP_HOVER: Self = Self(0xb9_2015);
    pub const FRAME: Self = Self(0xff_4a3d);

    pub fn ns(self) -> Retained<NSColor> {
        self.fade(1.0)
    }

    pub fn fade(self, alpha: f64) -> Retained<NSColor> {
        let part = |shift: u32| f64::from(self.0 >> shift & 0xff) / 255.0;
        NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), alpha)
    }
}

pub(super) const fn rect(rect: Rect) -> CGRect {
    CGRect::new(
        CGPoint::new(rect.x, rect.y),
        CGSize::new(rect.width, rect.height),
    )
}

pub(super) fn text(value: &str) -> Retained<NSString> {
    NSString::from_str(value)
}

pub(super) fn label(
    value: &str,
    font: &NSFont,
    color: Color,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&text(value), mtm);
    label.setFont(Some(font));
    label.setTextColor(Some(&color.ns()));
    label.setLineBreakMode(NSLineBreakMode::ByTruncatingMiddle);
    label.sizeToFit();
    label
}

/// VoiceOver が読む名前を付ける。
pub(super) fn name(view: &NSView, name: &str) {
    // SAFETY: どの `NSView` も受け取れる、文字列を渡すだけ。
    let () = unsafe { msg_send![view, setAccessibilityLabel: &*text(name)] };
}

/// 角の丸い、塗りつぶした面。
pub(super) fn fill(view: &NSView, color: &NSColor, radius: f64) {
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setBackgroundColor(Some(&color.CGColor()));
        layer.setCornerRadius(radius);
    }
}

/// 面の内側に縁を付ける。`fill` の後に呼ぶ。
pub(super) fn edge(view: &NSView, color: &NSColor, width: f64) {
    if let Some(layer) = view.layer() {
        layer.setBorderColor(Some(&color.CGColor()));
        layer.setBorderWidth(width);
    }
}

static BEHIND: AtomicBool = AtomicBool::new(false);

/// 通しの確認で使う。これから出す窓を、使っている人の窓の後ろに出し、マウスとキーを受け取らない。
pub fn stay_behind() {
    BEHIND.store(true, Ordering::Relaxed);
}

define_class!(
    // SAFETY: `NSPanel` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipPanel"]
    #[ivars = bool]
    pub(super) struct Panel;

    impl Panel {
        /// 枠のない窓は、そのままではキーを受け取れない。
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            *self.ivars()
        }
    }
);

impl Panel {
    /// 透明な窓を作る。まだ出さない。`takes_keys` は、キーの入力を受け取るか。
    pub fn new(
        place: NSRect,
        level: isize,
        takes_keys: bool,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        cursor::allow();
        let is_behind = BEHIND.load(Ordering::Relaxed);
        let this = Self::alloc(mtm).set_ivars(takes_keys && !is_behind);
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        // SAFETY: `NSPanel` の決まった初期化を呼ぶだけ。
        let panel: Retained<Self> = unsafe {
            msg_send![super(this), initWithContentRect: place, styleMask: style,
                backing: NSBackingStoreType::Buffered, defer: false]
        };
        // SAFETY: 閉じたときに二重に解放しない。
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setLevel(level);
        if is_behind {
            panel.setLevel(NSNormalWindowLevel - 1);
            panel.setIgnoresMouseEvents(true);
            // 選択画面は、カーソルに案内が付くので、後ろでも目に入る。
            panel.setAlphaValue(if takes_keys { 0.0 } else { 1.0 });
        }
        panel.setHidesOnDeactivate(false);
        // 「ShoClip を非表示」や、ほかのアプリの「ほかを非表示」の後でも、範囲を選べるようにする。
        panel.setCanHide(false);
        panel.setAllowsToolTipsWhenApplicationIsInactive(true);
        panel.setAnimationBehavior(NSWindowAnimationBehavior::None);
        // どのデスクトップにいても、全画面のアプリの上でも出す。
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        panel
    }

    /// 透明な所でもマウスを受け取る。
    pub fn catch_mouse(&self) {
        self.setIgnoresMouseEvents(BEHIND.load(Ordering::Relaxed));
    }
}

/// ボタンの見た目。
pub(super) struct Paint {
    pub face: Retained<NSColor>,
    /// マウスを載せたときの面
    pub hover: Retained<NSColor>,
    /// 文字
    pub ink: Color,
    pub radius: f64,
}

pub(super) struct ButtonState {
    press: Box<dyn Fn()>,
    paint: Paint,
}

define_class!(
    // SAFETY: `NSButton` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSButton))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipButton"]
    #[ivars = ButtonState]
    pub(super) struct Button;

    unsafe impl NSObjectProtocol for Button {}

    impl Button {
        #[unsafe(method(press:))]
        fn press(&self, _sender: Option<&AnyObject>) {
            (self.ivars().press)();
        }

        /// ほかのアプリを使っている間も、1回目のクリックで押せる。
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, _event: &NSEvent) {
            let Paint { hover, radius, .. } = &self.ivars().paint;
            fill(self, hover, *radius);
        }

        #[unsafe(method(mouseExited:))]
        fn exited(&self, _event: &NSEvent) {
            let Paint { face, radius, .. } = &self.ivars().paint;
            fill(self, face, *radius);
        }
    }
);

impl Button {
    pub fn new(
        title: &str,
        paint: Paint,
        press: impl Fn() + 'static,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ButtonState {
            press: Box::new(press),
            paint,
        });
        let button: Retained<Self> =
            // SAFETY: `NSButton` の決まった初期化を呼ぶだけ。
            unsafe { msg_send![super(this), initWithFrame: rect(Rect::new(0.0, 0.0, 0.0, 0.0))] };
        button.setBordered(false);
        let Paint {
            face, ink, radius, ..
        } = &button.ivars().paint;
        // SAFETY: 値は、キーが求める型に合わせてある。
        let style = unsafe {
            NSDictionary::from_slices(
                &[NSFontAttributeName, NSForegroundColorAttributeName],
                &[
                    (*NSFont::systemFontOfSize_weight(13.0, 0.3)).as_ref(),
                    (*ink.ns()).as_ref(),
                ],
            )
        };
        // SAFETY: 属性は、上で決めた2つだけ。
        let title = unsafe { NSAttributedString::new_with_attributes(&text(title), &style) };
        button.setAttributedTitle(&title);
        fill(&button, face, *radius);
        // SAFETY: 押したときに呼ぶのは、自分の `press:`。
        unsafe {
            button.setTarget(Some(&button));
            button.setAction(Some(sel!(press:)));
        }
        let hover = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        track(&button, hover);
        button
    }

    /// 文字の左右に余白を足した幅。
    pub fn width(&self) -> f64 {
        self.intrinsicContentSize().width.ceil() + 24.0
    }
}

pub(super) fn track(view: &NSView, options: NSTrackingAreaOptions) {
    // SAFETY: 知らせを受けるのは、この領域を持つ view 自身。
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(
            NSTrackingArea::alloc(),
            view.bounds(),
            options,
            Some(view.as_ref()),
            None,
        )
    };
    view.addTrackingArea(&area);
}

/// `area` の端の、`at` にあるもの。どちらも macOS の座標（下が原点）で渡す。
pub(super) fn side_at(area: CGRect, at: CGPoint, reach: f64) -> Side {
    let CGRect { origin, size } = area;
    let area = Rect::new(origin.x, origin.y, size.width, size.height);
    let Side { x, y } = Side::at(area, Point { x: at.x, y: at.y }, reach);
    Side { x, y: -y }
}

/// `side` をつかんで大きさを変えられることを示すカーソル。
pub(super) fn arrow_for(side: Side) -> Retained<NSCursor> {
    if available!(macos = 15.0) {
        type At = NSCursorFrameResizePosition;
        let at = match (side.x, side.y) {
            (..0, ..0) => At::TopLeft,
            (0, ..0) => At::Top,
            (1.., ..0) => At::TopRight,
            (..0, 0) => At::Left,
            (0.., 0) => At::Right,
            (..0, 1..) => At::BottomLeft,
            (0, 1..) => At::Bottom,
            (1.., 1..) => At::BottomRight,
        };
        return NSCursor::frameResizeCursorFromPosition_inDirections(
            at,
            NSCursorFrameResizeDirections::All,
        );
    }
    #[allow(deprecated)]
    match side {
        Side { y: 0, .. } => NSCursor::resizeLeftRightCursor(),
        Side { x: 0, .. } => NSCursor::resizeUpDownCursor(),
        _ => NSCursor::crosshairCursor(),
    }
}

/// 親の大きさが変わったときに、一緒に変わる所。
pub(super) mod bends {
    use objc2_app_kit::{NSAutoresizingMaskOptions as Mask, NSView};

    /// 右と下までの間を保って、伸び縮みする。
    pub fn fill(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewWidthSizable | Mask::ViewHeightSizable);
    }

    /// 下の端に付いたまま、幅が変わる。
    pub fn along_bottom(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewWidthSizable | Mask::ViewMinYMargin);
    }

    pub fn bottom_left(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewMinYMargin);
    }

    pub fn bottom_right(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewMinXMargin | Mask::ViewMinYMargin);
    }

    pub fn bottom_middle(view: &NSView) {
        let sides = Mask::ViewMinXMargin | Mask::ViewMaxXMargin;
        view.setAutoresizingMask(sides | Mask::ViewMinYMargin);
    }

    pub fn right(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewMinXMargin);
    }

    pub fn across(view: &NSView) {
        view.setAutoresizingMask(Mask::ViewWidthSizable);
    }

    pub fn middle(view: &NSView) {
        let sides = Mask::ViewMinXMargin | Mask::ViewMaxXMargin;
        view.setAutoresizingMask(sides | Mask::ViewMinYMargin | Mask::ViewMaxYMargin);
    }
}

/// 画面に出さずに PNG にする。
pub(super) fn png(view: &NSView) -> Option<Vec<u8>> {
    let bounds = view.bounds();
    let image = view.bitmapImageRepForCachingDisplayInRect(bounds)?;
    view.cacheDisplayInRect_toBitmapImageRep(bounds, &image);
    // SAFETY: 追加の設定はない。
    let data = unsafe {
        image.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    Some(data?.to_vec())
}

// 何も描かない入れ物。左上を原点にする。
define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipBox"]
    pub(super) struct Boxed;

    impl Boxed {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

impl Boxed {
    pub fn new(place: Rect, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        unsafe { msg_send![super(this), initWithFrame: rect(place)] }
    }
}
