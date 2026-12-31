//! エージェントが選べる画面。窓の一覧は、Wayland では見られない。

use shoclip_core::geometry::Rect;
use shoclip_core::places::{Display, Window};
use shoclip_core::trouble::Trouble;

use crate::monitors;

/// 主なディスプレイの左上を、座標の原点にする。
///
/// # Errors
/// ディスプレイがないとき。
pub fn all() -> Result<(Vec<Display>, Vec<Window>), Trouble> {
    let monitors = monitors::all();
    let origin = monitors.first().ok_or(Trouble::NoScreen)?.place;
    let displays = monitors.iter().map(|monitor| {
        let place = monitor.place;
        Display {
            id: monitor.id,
            place: Rect {
                x: place.x - origin.x,
                y: place.y - origin.y,
                ..place
            },
        }
    });
    Ok((displays.collect(), Vec::new()))
}

/// 窓は選べないので、手前の窓を聞かれることもない。
#[must_use]
pub const fn covers(_window: u32) -> Vec<Rect> {
    Vec::new()
}
