//! どのアプリを使っていても受け取るキー。

use std::sync::Arc;
use std::time::Instant;

use shoclip_core::session::{Event, Kind};
use shoclip_core::shortcut::{Purpose, Shortcut};
use shoclip_mac::{system_keys, typing};
use shoclip_service::Service;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{
    GlobalShortcutExt, Shortcut as Keys, ShortcutEvent, ShortcutState,
};

use crate::control::{Signal, post};
use crate::os::MainThreadMarker;
use crate::system::is_driven;
use crate::tray::accelerator;

/// 使っているアプリから入力を奪わずに、Esc などを先に受け取れるか。
pub const CATCHES: bool = true;

/// `at` の後、キーもマウスのボタンも押されていないか。
pub fn is_unused_since(at: Instant) -> bool {
    typing::since_key().min(typing::since_click()) > at.elapsed()
}

/// 起動したときに、保存してあるショートカットを効かせる。どれかが効かなければ `false` を返す。
pub fn start(_: &AppHandle, service: &Arc<Service>) -> bool {
    service.use_shortcuts()
}

/// 効かせるショートカットを `wanted` だけにして、効いたものを返す。
pub fn listen(app: &AppHandle, wanted: &[(Purpose, &Shortcut)]) -> Vec<Purpose> {
    let keys = app.global_shortcut();
    if let Err(error) = keys.unregister_all() {
        eprintln!("前のショートカットを外せませんでした: {error}");
    }
    let register = |(purpose, shortcut): &(Purpose, &Shortcut)| {
        let purpose = *purpose;
        let kind = match purpose {
            Purpose::Video => Some(Kind::Video),
            Purpose::Image => Some(Kind::Image),
            Purpose::Trash => None,
        };
        let pressed = move |_: &AppHandle, _: &Keys, event: ShortcutEvent| {
            if let Some(kind) = kind.filter(|_| event.state() == ShortcutState::Pressed) {
                post(Signal::Session(Event::Shortcut(kind)));
            }
        };
        let name = accelerator(shortcut);
        let is_registered = keys.on_shortcut(name.as_str(), pressed).is_ok();
        // 知らせを出している間だけ、`control.rs` が登録し直す。
        if purpose == Purpose::Trash && is_registered {
            let _ = keys.unregister(name.as_str());
        }
        // macOS 側を後からオンに戻すと、登録できてもこのアプリには届かない。
        (is_registered && !is_used_by_system(app, shortcut)).then_some(purpose)
    };
    let working = wanted.iter().filter_map(register).collect();
    // 新しいキーを待つ間は、1つも渡されない。
    post(Signal::Keys {
        waits: wanted.is_empty(),
    });
    working
}

/// 結び付いているキーの書き方。`None` なら、設定にあるとおり。
pub const fn shown(_: Purpose) -> Option<String> {
    None
}

/// macOS のスクリーンショットが使っているか。
pub fn is_used_by_system(app: &AppHandle, shortcut: &Shortcut) -> bool {
    let (reply, answer) = std::sync::mpsc::channel();
    let shortcut = shortcut.clone();
    // メインスレッドから呼んだときは、その場で動く。
    let asked = app.run_on_main_thread(move || {
        let is_used = MainThreadMarker::new()
            .is_some_and(|mtm| system_keys::is_used_by_capture(&shortcut, mtm));
        let _ = reply.send(is_used);
    });
    asked.is_ok() && answer.recv().unwrap_or(false)
}

/// OS の、ショートカットの設定を開く。
pub fn open_settings(_: &AppHandle) {
    super::desktop::open(
        "x-apple.systempreferences:com.apple.Keyboard-Settings.extension?Shortcuts",
    );
}

/// `key` を、どのアプリを使っていても受け取る。受け取っている間は、ほかのアプリに届かない。
pub fn catch(app: &AppHandle, key: &str, signal: fn(bool) -> Option<Signal>) {
    let keys = app.global_shortcut();
    if is_driven() || keys.is_registered(key) {
        return;
    }
    let pressed = move |_: &AppHandle, _: &Keys, event: ShortcutEvent| {
        if let Some(signal) = signal(event.state() == ShortcutState::Pressed) {
            post(signal);
        }
    };
    if let Err(error) = keys.on_shortcut(key, pressed) {
        eprintln!("{key} を受け取れませんでした: {error}");
    }
}

/// `key` を受け取るのをやめる。
pub fn release(app: &AppHandle, key: &str) {
    let keys = app.global_shortcut();
    if is_driven() || !keys.is_registered(key) {
        return;
    }
    if let Err(error) = keys.unregister(key) {
        eprintln!("{key} の受け取りをやめられませんでした: {error}");
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use tauri_plugin_global_shortcut::{Code, Modifiers};

    use super::*;

    #[test]
    fn every_key_we_offer_can_be_registered() {
        for (key, code) in [
            ("Digit1", Code::Digit1),
            ("KeyR", Code::KeyR),
            ("F12", Code::F12),
            ("Backspace", Code::Backspace),
        ] {
            let shortcut = Shortcut {
                control: true,
                option: true,
                key: key.into(),
                ..Shortcut::video()
            };
            let keys = Keys::from_str(&accelerator(&shortcut)).unwrap();
            let all = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT | Modifiers::SUPER;
            assert_eq!((keys.mods, keys.key), (all, code), "{key}");
        }
    }
}
