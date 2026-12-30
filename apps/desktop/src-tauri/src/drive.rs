//! 本物の macOS で、通しで動かすための入口。`--features drive` のときだけ入る。
//!
//! 標準入力の1行を1つの操作として受け取る。設定と動画は `SHOCLIP_ROOT` に置き、クリップボードは専用の
//! ものを使い、ショートカットは登録しない。窓は、使っている人の窓の後ろに出す。

use std::io::{BufRead, stdin};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::NSString;
use shoclip_core::attach::Place;
use shoclip_core::geometry::{Point, Rect};
use shoclip_core::session::{Event, Kind};
use shoclip_mac::field::Target;
use shoclip_mac::overlay::{Choice, Press, Screen, stay_behind};

use shoclip_service::{Request, Service};
use tauri::{AppHandle, LogicalSize, Manager};

use crate::control::{Signal, post};
use crate::windows;

pub fn root() -> Option<PathBuf> {
    std::env::var_os("SHOCLIP_ROOT").map(PathBuf::from)
}

pub fn pasteboard() -> Retained<NSPasteboard> {
    NSPasteboard::pasteboardWithName(&NSString::from_str("app.product.shoclip.drive"))
}

/// 手前にあることにするアプリ。使っている人のアプリには、キーを送らない。
static FRONT: Mutex<Option<Target>> = Mutex::new(None);

pub fn front() -> Option<Target> {
    *FRONT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn attach(app: &AppHandle, attaches: bool) {
    let service = app.state::<Arc<Service>>();
    if service.handle(Request::SetAttach { attaches }).is_err() {
        println!("変えられない");
    }
}

fn allow_agents(app: &AppHandle, allows: bool) {
    let service = app.state::<Arc<Service>>();
    if service.handle(Request::SetAgents { allows }).is_err() {
        println!("変えられない");
    }
}

/// 通しの確認なら `true` を返す。
pub fn start() -> bool {
    if root().is_none() {
        return false;
    }
    stay_behind();
    let screens = MainThreadMarker::new().map(Screen::all).unwrap_or_default();
    std::thread::spawn(move || {
        for line in stdin().lock().lines().map_while(Result::ok) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |at: usize| {
                words
                    .get(at)
                    .and_then(|one| one.parse().ok())
                    .unwrap_or(0.0)
            };
            let began = Instant::now();
            post(match words.first().copied().unwrap_or_default() {
                "shortcut" => Signal::Session(Event::Shortcut(Kind::Video)),
                "image" => Signal::Session(Event::Shortcut(Kind::Image)),
                "cancel" => Signal::Chosen(Choice::Cancel),
                "region" => {
                    let display: u32 = words.get(1).and_then(|one| one.parse().ok()).unwrap_or(0);
                    let Some(screen) = screens.iter().find(|one| one.display == display) else {
                        println!("ない画面");
                        continue;
                    };
                    let region = Rect::new(number(2), number(3), number(4), number(5));
                    Signal::Chosen(Choice::Region(*screen, region))
                }
                "grab" => Signal::Press(Press::Grab),
                "carry" => Signal::Press(Press::Carry(Point {
                    x: number(1),
                    y: number(2),
                })),
                "stop" => Signal::Press(Press::Stop),
                "agent" => Signal::Press(Press::CopyForAgent),
                "escape" => Signal::Escape,
                "copy" => Signal::CopyLast,
                "settings" => Signal::Show(windows::show_settings),
                "general" => Signal::Show(windows::show_general),
                "agents" => Signal::Show(|app| windows::show_pane(app, "agents")),
                "about" => Signal::Show(windows::show_about),
                "permission" => Signal::Show(windows::show_permission),
                "front" => {
                    let pid = words.get(1).and_then(|one| one.parse().ok());
                    let target = pid.map(|pid| Target {
                        pid,
                        place: Place::T3Code,
                    });
                    *FRONT.lock().unwrap_or_else(PoisonError::into_inner) = target;
                    continue;
                }
                "attach-on" => Signal::Show(|app| attach(app, true)),
                "attach-off" => Signal::Show(|app| attach(app, false)),
                "agents-on" => Signal::Show(|app| allow_agents(app, true)),
                "agents-off" => Signal::Show(|app| allow_agents(app, false)),
                "hide" => Signal::Show(|app| {
                    let _ = app.hide();
                }),
                "wide" => Signal::Show(|app| {
                    for window in app.webview_windows().values() {
                        let _ = window.set_size(LogicalSize::new(1100.0, 760.0));
                    }
                }),
                "close" => Signal::Show(|app| {
                    for window in app.webview_windows().values() {
                        let _ = window.close();
                    }
                }),
                "quit" => Signal::Quit,
                _ => continue,
            });
            // 順に処理されるので、これが動いたときには、上の操作で出すものが出ている。
            DispatchQueue::main().exec_async(move || {
                println!("{line} {:.1}ms", began.elapsed().as_secs_f64() * 1000.0);
            });
        }
    });
    true
}
