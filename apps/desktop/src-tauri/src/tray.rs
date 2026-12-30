//! メニューバーのアイコンとメニュー。

use std::sync::Arc;
use std::thread;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSFont, NSImage, NSStatusBarButton};
use shoclip_core::session::{Event, Kind};
use shoclip_core::shortcut::Shortcut;
use shoclip_mac::menu_bar::{self, Mark};
use shoclip_service::texts::fill;
use shoclip_service::{Request, Service};
use tauri::image::Image;
use tauri::menu::{IconMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry, include_image};

use crate::control::{Signal, post};
use crate::store::is_image;
use crate::{update, windows};

const TRAY: &str = "tray";
/// まだ何も撮っていないときの、選べない項目
const NOTHING: &str = "nothing";
const CLIP: Image<'_> = include_image!("icons/tray-clip.png");
/// 録画中の形の元にする
const CRAB: &[u8] = include_bytes!("../icons/tray-clip.png");

/// 処理中に順に出す形を、横に並べたもの
const CRAB_MOVING: &[u8] = include_bytes!("../icons/tray-clip-moving.png");

thread_local! {
    static MOVING: Vec<Retained<NSImage>> = menu_bar::moving(CRAB_MOVING);
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let tray = TrayIconBuilder::with_id(TRAY)
        .icon_templated(CLIP)
        .tooltip("ShoClip")
        .menu(&menu(app, Face::Rest)?)
        .show_menu_on_left_click(true)
        .on_tray_icon_event(|_, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left | MouseButton::Right,
                button_state: MouseButtonState::Down,
                ..
            } => post(Signal::Clicked),
            // 前回の動画を消したかもしれないので、開く前に見直す。
            TrayIconEvent::Enter { .. } => post(Signal::Pointed),
            _ => {}
        })
        .build(app)?;
    // 1秒ごとに幅が変わって、隣のアイコンが動くのを防ぐ。
    with_button(&tray, |button| {
        button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
            0.0, 0.0,
        )));
    })
}

fn with_button(
    tray: &TrayIcon,
    change: impl FnOnce(&NSStatusBarButton) + Send + 'static,
) -> tauri::Result<()> {
    tray.with_inner_tray_icon(|tray| {
        let item = tray.ns_status_item().zip(MainThreadMarker::new());
        if let Some(button) = item.and_then(|(item, mtm)| item.button(mtm)) {
            change(&button);
        }
    })
}

/// メニューバーの形。録画の数で変わる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Rest,
    /// メニューを外し、クリックで止める
    One,
    /// どれを止めるか分からないので、メニューを出す
    Many,
}

impl Face {
    pub const fn of(recordings: usize) -> Self {
        match recordings {
            0 => Self::Rest,
            1 => Self::One,
            _ => Self::Many,
        }
    }
}

pub fn set_face(app: &AppHandle, face: Face) {
    refresh_menu(app, face);
    change(app, |tray| {
        if face == Face::Rest {
            tray.set_title(None::<&str>)?;
            return tray.set_icon_templated(Some(CLIP));
        }
        with_button(tray, |button| {
            if let Some(image) = menu_bar::recording(CRAB) {
                button.setImage(Some(&image));
            }
        })
    });
}

/// 録画の経過時間を、カニの隣に出す。
pub fn show_time(app: &AppHandle, time: &str) {
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_title(Some(time));
    }
}

/// 処理中の `frame` 番目の形にする。
pub fn show_moving(app: &AppHandle, frame: usize) {
    change(app, |tray| {
        with_button(tray, move |button| {
            MOVING.with(|frames| {
                if let Some(image) = frames.get(frame) {
                    button.setImage(Some(image));
                }
            });
        })
    });
}

pub fn stop_moving(app: &AppHandle) {
    change(app, |tray| tray.set_icon_templated(Some(CLIP)));
}

/// メニューを作り直す。
pub fn refresh() {
    post(Signal::Refresh);
}

pub fn refresh_menu(app: &AppHandle, face: Face) {
    change(app, |tray| match face {
        Face::One => tray.set_menu(None::<Menu<Wry>>),
        Face::Rest | Face::Many => tray.set_menu(Some(menu(app, face)?)),
    });
}

fn change(app: &AppHandle, change: impl FnOnce(&TrayIcon) -> tauri::Result<()>) {
    if let Some(Err(error)) = app.tray_by_id(TRAY).map(|tray| change(&tray)) {
        eprintln!("メニューバーの表示を変えられませんでした: {error}");
    }
}

fn menu(app: &AppHandle, face: Face) -> tauri::Result<Menu<Wry>> {
    let service = app.state::<Arc<Service>>();
    let texts = &service.texts().menu;
    let item = |id: &str, text: &str, key: Option<&str>| {
        let item = IconMenuItem::with_id(app, id, text, id != NOTHING, None, key)?;
        item.set_icon_templated(mark(id))?;
        tauri::Result::Ok(item)
    };
    let settings = service.settings();
    let line = || PredefinedMenuItem::separator(app);
    let key = accelerator(&settings.image_shortcut);
    let shoot = item("shoot", &texts.shoot, Some(&key))?;
    let key = accelerator(&settings.shortcut);
    let record = item("record", &texts.record, Some(&key))?;

    let menu = Menu::new(app)?;
    if face == Face::Many {
        menu.append_items(&[&item("stop", &texts.stop_all, None)?, &line()?])?;
    }
    menu.append_items(&[&shoot, &record, &line()?])?;
    let mut clips: Vec<IconMenuItem<Wry>> = Vec::new();
    if crate::control::has_unsaved() {
        clips.push(item("save", &texts.save_unsaved, None)?);
    }
    if let Some(last) = service.last() {
        if is_image(&last) {
            clips.push(item("reveal", &texts.show_image, None)?);
        } else {
            clips.push(item("agent", &texts.copy_for_agent, None)?);
            clips.push(item("reveal", &texts.show_video, None)?);
        }
    }
    if clips.is_empty() {
        clips.push(item(NOTHING, &texts.nothing, None)?);
    }
    let clips: Vec<&dyn IsMenuItem<Wry>> = clips.iter().map(|one| one as _).collect();
    menu.append_items(&clips)?;
    menu.append(&line()?)?;
    if let Some(version) = service.offer() {
        let text = fill(&texts.update, &[("version", &version)]);
        menu.append(&item("update", &text, None)?)?;
    }
    menu.append_items(&[
        &item("settings", &texts.settings, Some("Command+,"))?,
        &item("quit", &texts.quit, Some("Command+Q"))?,
    ])?;
    Ok(menu)
}

/// 項目の左に置く印。項目の `id` で決める。
fn mark(id: &str) -> Option<Image<'static>> {
    let mark = match id {
        "shoot" => Mark::Symbol("camera.viewfinder"),
        "record" => Mark::Symbol("record.circle"),
        "stop" => Mark::Symbol("stop.circle"),
        "save" => Mark::Symbol("square.and.arrow.down"),
        "agent" => Mark::Agent,
        "reveal" => Mark::Symbol("folder"),
        NOTHING => Mark::Symbol("photo.on.rectangle"),
        "update" => Mark::Symbol("arrow.down.circle"),
        "settings" => Mark::Symbol("gearshape"),
        "quit" => Mark::Symbol("power"),
        _ => return None,
    };
    let side = menu_bar::MARK_PIXELS;
    menu_bar::mark(mark).map(|pixels| Image::new_owned(pixels, side, side))
}

/// 設定か許可の窓を使っている間、画面の左上に出すメニュー。
pub fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let texts = &app.state::<Arc<Service>>().texts().menu;
    let item =
        |id: &str, text: &str, key: Option<&str>| MenuItem::with_id(app, id, text, true, key);
    let line = || PredefinedMenuItem::separator(app);
    let own = Submenu::with_items(
        app,
        &app.package_info().name,
        true,
        &[
            &item("about", &texts.about, None)?,
            &item("check", &texts.check_update, None)?,
            &line()?,
            &item("settings", &texts.settings, Some("Command+,"))?,
            &line()?,
            &PredefinedMenuItem::hide(app, Some(&texts.hide))?,
            &PredefinedMenuItem::hide_others(app, Some(&texts.hide_others))?,
            &line()?,
            &item("quit", &texts.quit, Some("Command+Q"))?,
        ],
    )?;
    let close = PredefinedMenuItem::close_window(app, Some(&texts.close))?;
    let file = Submenu::with_items(app, &texts.file, true, &[&close])?;
    Menu::with_items(app, &[&own, &file])
}

pub fn pressed(app: &AppHandle, id: &str) {
    match id {
        "record" => post(Signal::Session(Event::Shortcut(Kind::Video))),
        "shoot" => post(Signal::Session(Event::Shortcut(Kind::Image))),
        "stop" => post(Signal::StopAll),
        "save" => post(Signal::SaveElsewhere),
        "agent" => post(Signal::CopyLastForAgent),
        "reveal" => post(Signal::RevealLast),
        "settings" => windows::show_settings(app),
        "about" => windows::show_about(app),
        "check" => {
            windows::show_general(app);
            let service = app.state::<Arc<Service>>().inner().clone();
            thread::spawn(move || {
                let _ = service.handle(Request::CheckUpdate);
                refresh();
            });
        }
        "update" => update::install(app),
        "quit" => post(Signal::Quit),
        _ => {}
    }
}

/// Tauri のメニューとショートカットが読む書き方。
pub fn accelerator(shortcut: &Shortcut) -> String {
    let held = [
        (shortcut.control, "Control+"),
        (shortcut.option, "Alt+"),
        (shortcut.shift, "Shift+"),
        (shortcut.command, "Command+"),
    ];
    let held = held
        .iter()
        .filter(|(is_held, _)| *is_held)
        .map(|(_, name)| *name);
    held.chain([shortcut.key.as_str()]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut as Keys};

    fn shortcut(key: &str) -> Shortcut {
        Shortcut {
            control: true,
            option: true,
            key: key.into(),
            ..Shortcut::video()
        }
    }

    #[test]
    fn the_moving_crab_has_every_frame() {
        let frames = menu_bar::moving(CRAB_MOVING).len();

        assert_eq!(frames, shoclip_core::motion::FRAMES as usize);
    }

    #[test]
    fn every_item_has_a_visible_mark() {
        for id in [
            "stop", "shoot", "record", "save", "agent", "reveal", NOTHING, "update", "settings",
            "quit",
        ] {
            let mark = mark(id).unwrap_or_else(|| panic!("{id} の印がない"));
            let inked = mark.rgba().chunks(4).filter(|pixel| pixel[3] > 0);
            assert!(inked.count() > 50, "{id}");
        }
    }

    #[test]
    fn every_key_we_offer_can_be_registered() {
        for (key, code) in [
            ("Digit6", Code::Digit6),
            ("KeyR", Code::KeyR),
            ("F12", Code::F12),
        ] {
            let keys = Keys::from_str(&accelerator(&shortcut(key))).unwrap();
            let all = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT | Modifiers::SUPER;
            assert_eq!((keys.mods, keys.key), (all, code), "{key}");
        }
    }
}
