//! ログアウト、再起動、`kill` からの終了。どれもシグナルで届く。

use std::thread;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use tauri::AppHandle;

use crate::leave::is_asked;
use crate::os::{MainThreadMarker, post};

pub fn listen(app: &AppHandle, _: MainThreadMarker) {
    let mut signals = match Signals::new([SIGTERM, SIGINT, SIGHUP]) {
        Ok(signals) => signals,
        Err(error) => {
            eprintln!("終了の知らせを受け取れません: {error}");
            return;
        }
    };
    let app = app.clone();
    thread::spawn(move || {
        for _ in signals.forever() {
            let app = app.clone();
            post(move || {
                if is_asked() {
                    app.exit(0);
                }
            });
        }
    });
}

/// 待たせていた頼みに答える。終わるのを断る方法はない。
pub fn answer(leaves: bool, app: &AppHandle, _: MainThreadMarker) {
    if leaves {
        app.exit(0);
    }
}
