//! どのアプリを使っていても受け取るキー。
//!
//! Wayland では、アプリが自由にキーを受け取れない。範囲の画像と録画のショートカットだけを、デスクトップに頼む。
//! どのキーにするかは、利用者がデスクトップの設定で変える。

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use std::{fs, thread};

use shoclip_core::session::{Event, Kind};
use shoclip_core::shortcut::{Purpose, Shortcut};
use shoclip_linux::desktop::open_shortcuts;
use shoclip_linux::overlay::{Key, Keys, key};
use shoclip_linux::shortcuts::{self, Wanted};
use shoclip_linux::{MainThreadMarker, typing};
use shoclip_service::Service;
use tauri::{AppHandle, Manager};

use super::desktop::config;
use crate::control::{Signal, post};
use crate::os::permission;
use crate::tray;

/// 使っているアプリから入力を奪わずに、Esc などを先に受け取れるか。受け取れないので、知らせにマウスを載せている間だけ
/// 入力を移す。
pub const CATCHES: bool = false;

/// `at` の後、キーもマウスのボタンも押されていないか。ほかのアプリのものは分からないので、いつも `false` にする。
pub const fn is_unused_since(_: Instant) -> bool {
    false
}

/// 頼むもの。ゴミ箱のものは、知らせを出している間だけ効かせることができないので、頼まない。
const KINDS: [(Purpose, Kind); 2] = [(Purpose::Image, Kind::Image), (Purpose::Video, Kind::Video)];

const fn id(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::Image => "image",
        Purpose::Video => "video",
        Purpose::Trash => "trash",
    }
}

/// 断られたことの印。開くたびに頼み直さない。
fn refusal() -> PathBuf {
    config().join("no-shortcuts")
}

/// 起動したときに、ショートカットを効かせる。確認の窓が出ることがあるので、結び付くのを待たない。
pub fn start(app: &AppHandle, _: &Arc<Service>) -> bool {
    // 撮る許可を先に頼む。初めて開いたときに、2つの確認が重ならない。
    if permission::is_allowed() && !refusal().exists() {
        ask(app);
    }
    true
}

/// 結び付けるように頼む。初めてなら、確認の窓が出る。
pub fn ask(app: &AppHandle) {
    static IS_ASKING: AtomicBool = AtomicBool::new(false);
    if IS_ASKING.swap(true, Ordering::Relaxed) {
        return;
    }
    let service = app.state::<Arc<Service>>().inner().clone();
    let app = app.clone();
    thread::spawn(move || {
        let texts = &service.texts().menu;
        let want = |purpose, text: &str, keys: &Shortcut| Wanted {
            id: id(purpose),
            text: text.to_owned(),
            keys: trigger(keys),
        };
        let settings = service.settings();
        let wanted = [
            want(Purpose::Image, &texts.shoot, &settings.image_shortcut),
            want(Purpose::Video, &texts.record, &settings.shortcut),
        ];
        match shortcuts::bind(&wanted, pressed, move || know(&app)) {
            Ok(true) => drop(fs::remove_file(refusal())),
            Ok(false) => drop(fs::write(refusal(), "")),
            Err(error) => eprintln!("ショートカットを頼めませんでした: {error}"),
        }
        service.use_shortcuts();
        IS_ASKING.store(false, Ordering::Relaxed);
    });
}

fn pressed(own: &str) {
    if let Some((_, kind)) = KINDS.iter().find(|(purpose, _)| id(*purpose) == own) {
        post(Signal::Session(Event::Shortcut(*kind)));
    }
}

/// 利用者が、デスクトップの設定でキーを変えた。
fn know(app: &AppHandle) {
    app.state::<Arc<Service>>().use_shortcuts();
    tray::refresh();
}

/// デスクトップに勧めるときの書き方（`CTRL+SHIFT+1`）。
fn trigger(keys: &Shortcut) -> String {
    let held = [
        (keys.control, "CTRL+"),
        (keys.option, "ALT+"),
        (keys.shift, "SHIFT+"),
        (keys.command, "LOGO+"),
    ];
    let held = held.iter().filter(|(is_held, _)| *is_held);
    let key = keys.key.trim_start_matches("Digit");
    let key = key.strip_prefix("Key").unwrap_or(key);
    held.map(|(_, name)| *name).collect::<String>() + &key.to_lowercase()
}

/// デスクトップが持っているので、結び付いているものを返すだけ。
pub fn listen(_: &AppHandle, _: &[(Purpose, &Shortcut)]) -> Vec<Purpose> {
    let kinds = KINDS.iter().map(|(purpose, _)| *purpose);
    kinds.filter(|one| shown(*one).is_some()).collect()
}

/// 結び付いているキーの書き方。`None` なら、設定にあるとおり。
pub fn shown(purpose: Purpose) -> Option<String> {
    shortcuts::keys(id(purpose))
}

pub const fn is_used_by_system(_: &AppHandle, _: &Shortcut) -> bool {
    false
}

/// デスクトップの、ショートカットの設定を開く。まだ結び付いていなければ、頼み直す。
pub fn open_settings(app: &AppHandle) {
    if KINDS.iter().any(|(purpose, _)| shown(*purpose).is_some()) {
        open_shortcuts();
    } else {
        ask(app);
    }
}

type Answer = fn(bool) -> Option<Signal>;

/// 受け取っているもの。1つもなければ、窓を出さない。
#[derive(Default)]
struct Caught {
    escape: Option<Answer>,
    space: Option<Answer>,
    window: Option<Keys>,
}

impl Caught {
    fn answer(&mut self, name: &str) -> Option<&mut Option<Answer>> {
        match name {
            "Escape" => Some(&mut self.escape),
            "Space" => Some(&mut self.space),
            // 修飾キーを押したときに、使っているアプリに入力を返すので、組み合わせは受け取れない。
            _ => None,
        }
    }
}

thread_local! {
    static CAUGHT: RefCell<Caught> = RefCell::default();
}

/// 使っているアプリの代わりに受け取る。頼んでいないキーが押されたら、使っているアプリに入力を返す。
pub fn catch(_: &AppHandle, name: &str, answer: Answer) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    CAUGHT.with_borrow_mut(|caught| {
        if let Some(own) = caught.answer(name) {
            *own = Some(answer);
            caught
                .window
                .get_or_insert_with(|| Keys::catch(on_key, mtm));
        }
    });
}

pub fn release(_: &AppHandle, name: &str) {
    CAUGHT.with_borrow_mut(|caught| {
        if let Some(own) = caught.answer(name) {
            *own = None;
        }
        if caught.escape.is_none() && caught.space.is_none() {
            caught.window = None;
        }
    });
}

fn on_key(pressed: Key, is_down: bool) {
    let answer = CAUGHT.with_borrow(|caught| match pressed {
        key::Escape => caught.escape,
        key::space => caught.space,
        _ => None,
    });
    if let Some(answer) = answer {
        if let Some(signal) = answer(is_down) {
            post(signal);
        }
    } else if is_down {
        typing::typed();
        post(Signal::Watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_shortcuts_are_written_for_the_desktop() {
        assert_eq!(trigger(&Shortcut::image()), "CTRL+SHIFT+1");
        assert_eq!(trigger(&Shortcut::video()), "CTRL+SHIFT+2");
    }
}
