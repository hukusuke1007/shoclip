//! 上のバーのアイコンの見た目。

use std::sync::LazyLock;

use shoclip_core::motion::FRAMES;
use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{Wry, include_image};

static CLIP: Image<'_> = include_image!("icons/tray-clip.png");
/// 処理中に順に出す形を、横に並べたもの
static CRAB_MOVING: Image<'_> = include_image!("icons/tray-clip-moving.png");

/// 1つだけ録画しているときは、アイコンを押すと止まるか。押すといつもメニューが開く。
pub const STOPS_BY_CLICK: bool = false;
/// メニューに、項目のキーを書くか。GNOME のメニューには出ない。
pub const SHOWS_KEYS: bool = false;
/// 窓を使っている間、画面の左上にメニューを出すか。
pub const HAS_APP_MENU: bool = false;

/// 上のバーは暗いので、白にする。
const WHITE: [u8; 3] = [255; 3];
/// 撮影範囲の枠と同じ赤
const RED: [u8; 3] = [255, 69, 58];

/// 形を変えるたびにファイルを書くので、動かすコマを減らす。
const STEP: usize = 3;

static MOVING: LazyLock<Vec<Image<'static>>> = LazyLock::new(|| {
    let (width, height) = (CRAB_MOVING.width() / FRAMES, CRAB_MOVING.height());
    let row = CRAB_MOVING.width() as usize * 4;
    let of = width as usize * 4;
    let frames = (0..FRAMES as usize).step_by(STEP).map(|at| {
        let rows = CRAB_MOVING.rgba().chunks(row);
        let pixels = rows.flat_map(|row| &row[at * of..(at + 1) * of]);
        painted(&pixels.copied().collect::<Vec<_>>(), (width, height), WHITE)
    });
    frames.collect()
});

/// 形はそのままで、色だけを変える。
fn painted(
    rgba: &[u8],
    (width, height): (u32, u32),
    [red, green, blue]: [u8; 3],
) -> Image<'static> {
    let pixels = rgba.chunks(4).flat_map(|one| [red, green, blue, one[3]]);
    Image::new_owned(pixels.collect(), width, height)
}

fn crab(color: [u8; 3]) -> Image<'static> {
    painted(CLIP.rgba(), (CLIP.width(), CLIP.height()), color)
}

pub fn dress(tray: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    tray.icon(crab(WHITE))
}

pub const fn made(_: &TrayIcon) -> tauri::Result<()> {
    Ok(())
}

/// 何もしていないときの形。
pub fn rest(tray: &TrayIcon) -> tauri::Result<()> {
    tray.set_icon(Some(crab(WHITE)))
}

/// 録画中の形。
pub fn recording(tray: &TrayIcon) -> tauri::Result<()> {
    tray.set_icon(Some(crab(RED)))
}

/// 処理中の `frame` 番目の形。
pub fn moving(tray: &TrayIcon, frame: usize) -> tauri::Result<()> {
    match MOVING.get(frame / STEP) {
        Some(image) if frame.is_multiple_of(STEP) => tray.set_icon(Some(image.clone())),
        _ => Ok(()),
    }
}

/// 項目の左に置く印。GNOME のメニューに合わせて、付けない。
pub const fn mark(_: &str) -> Option<Image<'static>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moving_crab_has_every_frame() {
        assert_eq!(MOVING.len(), FRAMES as usize / STEP);
        for frame in &*MOVING {
            let inked = frame.rgba().chunks(4).filter(|pixel| pixel[3] > 0);
            assert!(inked.count() > 50);
            assert_eq!(frame.width(), CLIP.width());
        }
    }
}
