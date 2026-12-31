use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSNumber, NSString};
use shoclip_core::geometry::{Rect, Size};

/// 1枚のディスプレイ。
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    /// ScreenCaptureKit と CoreGraphics での番号
    pub display: u32,
    /// 1ポイントのピクセル数
    pub scale: f64,
    pub size: Size,
    /// メニューバーと Dock を除いた所。左上が原点
    pub area: Rect,
    /// macOS の座標（左下が原点の、全部の画面を通した位置）
    whole: CGRect,
}

impl Screen {
    #[must_use]
    pub fn all(mtm: MainThreadMarker) -> Vec<Self> {
        NSScreen::screens(mtm)
            .iter()
            .filter_map(|screen| Self::new(&screen))
            .collect()
    }

    fn new(screen: &NSScreen) -> Option<Self> {
        let number = screen
            .deviceDescription()
            .objectForKey(&NSString::from_str("NSScreenNumber"))?;
        let (whole, visible) = (screen.frame(), screen.visibleFrame());
        let top = whole.origin.y + whole.size.height;
        Some(Self {
            display: number.downcast::<NSNumber>().ok()?.as_u32(),
            scale: screen.backingScaleFactor(),
            size: Size {
                width: whole.size.width,
                height: whole.size.height,
            },
            area: Rect::new(
                visible.origin.x - whole.origin.x,
                top - visible.origin.y - visible.size.height,
                visible.size.width,
                visible.size.height,
            ),
            whole,
        })
    }

    /// 左上が原点の位置を、窓に渡す macOS の座標にする。
    pub(super) fn place(&self, rect: Rect) -> CGRect {
        let top = self.whole.origin.y + self.whole.size.height;
        CGRect::new(
            CGPoint::new(self.whole.origin.x + rect.x, top - rect.bottom()),
            CGSize::new(rect.width, rect.height),
        )
    }

    /// `place` の逆。
    pub(super) fn locate(&self, frame: CGRect) -> Rect {
        let top = self.whole.origin.y + self.whole.size.height;
        let CGRect { origin, size } = frame;
        Rect::new(
            origin.x - self.whole.origin.x,
            top - origin.y - size.height,
            size.width,
            size.height,
        )
    }

    pub(super) const fn whole(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.width, self.size.height)
    }

    /// 画面に出さずに描くときの、仮のディスプレイ。
    #[doc(hidden)]
    #[must_use]
    pub const fn pretend(width: f64, height: f64) -> Self {
        Self {
            display: 0,
            scale: 2.0,
            size: Size { width, height },
            area: Rect::new(0.0, 30.0, width, height - 30.0),
            whole: CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(width, height)),
        }
    }
}
