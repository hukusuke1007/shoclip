//! メニューバーのアイコンとメニュー。

use std::sync::Arc;
use std::thread;

use shoclip_core::session::{Event, Kind};
use shoclip_core::shortcut::Shortcut;
use shoclip_service::texts::fill;
use shoclip_service::{Request, Service};
use tauri::menu::{IconMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::control::{Signal, post};
use crate::os::tray::{self as os, HAS_APP_MENU, SHOWS_KEYS, STOPS_BY_CLICK};
use crate::store::is_image;
use crate::{update, windows};

const TRAY: &str = "tray";
/// まだ何も撮っていないときの、選べない項目
pub const NOTHING: &str = "nothing";

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let tray = os::dress(TrayIconBuilder::with_id(TRAY))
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
    os::made(&tray)
}

/// メニューバーの形。録画の数で変わる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Rest,
    /// クリックで止められるなら、メニューを外す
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
            return os::rest(tray);
        }
        os::recording(tray)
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
    change(app, |tray| os::moving(tray, frame));
}

pub fn stop_moving(app: &AppHandle) {
    change(app, os::rest);
}

/// メニューを作り直す。
pub fn refresh() {
    post(Signal::Refresh);
}

pub fn refresh_menu(app: &AppHandle, face: Face) {
    change(app, |tray| {
        if face == Face::One && STOPS_BY_CLICK {
            tray.set_menu(None::<Menu<Wry>>)
        } else {
            tray.set_menu(Some(menu(app, face)?))
        }
    });
}

fn change(app: &AppHandle, change: impl FnOnce(&TrayIcon) -> tauri::Result<()>) {
    if let Some(Err(error)) = app.tray_by_id(TRAY).map(|tray| change(&tray)) {
        eprintln!("メニューバーの表示を変えられませんでした: {error}");
    }
}

fn menu(app: &AppHandle, face: Face) -> tauri::Result<Menu<Wry>> {
    let service = app.state::<Arc<Service>>();
    let all = service.texts();
    let texts = &all.menu;
    let item = |id: &str, text: &str, key: Option<&str>| {
        let key = key.filter(|_| SHOWS_KEYS);
        let item = IconMenuItem::with_id(app, id, text, id != NOTHING, None, key)?;
        item.set_icon_templated(os::mark(id))?;
        tauri::Result::Ok(item)
    };
    let settings = service.settings();
    let line = || PredefinedMenuItem::separator(app);
    let key = accelerator(&settings.image_shortcut);
    let shoot = item("shoot", &texts.shoot, Some(&key))?;
    let key = accelerator(&settings.shortcut);
    let record = item("record", &texts.record, Some(&key))?;

    let menu = Menu::new(app)?;
    let stop = match face {
        Face::Rest => None,
        Face::One => Some(&all.screen.stop),
        Face::Many => Some(&texts.stop_all),
    };
    if let Some(stop) = stop {
        menu.append_items(&[&item("stop", stop, None)?, &line()?])?;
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

/// 設定か許可の窓を使っている間、画面の左上に出すメニューを、今の言語にする。
pub fn set_app_menu(app: &AppHandle) -> tauri::Result<()> {
    if !HAS_APP_MENU {
        return Ok(());
    }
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
    app.set_menu(Menu::with_items(app, &[&own, &file])?)?;
    Ok(())
}

pub fn pressed(app: &AppHandle, id: &str) {
    match id {
        "record" => post(Signal::Session(Event::Shortcut(Kind::Video))),
        "shoot" => post(Signal::Session(Event::Shortcut(Kind::Image))),
        "stop" => post(Signal::StopAll),
        "save" => post(Signal::SaveElsewhere),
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
