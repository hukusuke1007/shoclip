use shoclip_core::geometry::{Rect, Size};

use crate::MainThreadMarker;
use crate::monitors;

/// 1枚のディスプレイ。
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub display: u32,
    /// 1ポイントのピクセル数
    pub scale: f64,
    pub size: Size,
    /// 上のバーと Dock を除いた所。このディスプレイの左上が原点
    pub area: Rect,
    /// すべての画面を通した位置
    whole: Rect,
}

impl Screen {
    /// 主なディスプレイが先。
    #[must_use]
    pub fn all(_: MainThreadMarker) -> Vec<Self> {
        let monitors = monitors::all().into_iter();
        let screen = |monitor: monitors::Monitor| {
            let whole = monitor.place;
            Self {
                display: monitor.id,
                scale: monitor.scale,
                size: Size {
                    width: whole.width,
                    height: whole.height,
                },
                area: moved(monitor.area, -whole.x, -whole.y),
                whole,
            }
        };
        monitors.map(screen).collect()
    }

    /// ディスプレイの左上が原点の位置を、窓に渡す位置にする。
    pub(super) fn place(&self, rect: Rect) -> Rect {
        moved(rect, self.whole.x, self.whole.y)
    }

    pub(super) const fn whole(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.width, self.size.height)
    }
}

pub(super) fn moved(rect: Rect, x: f64, y: f64) -> Rect {
    Rect {
        x: rect.x + x,
        y: rect.y + y,
        ..rect
    }
}
