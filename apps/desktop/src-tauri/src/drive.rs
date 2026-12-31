//! 本物の macOS で、通しで動かすための入口。`--features drive` のときだけ入る。
//!
//! 標準入力の1行を1つの操作として受け取る。設定と動画は `SHOCLIP_ROOT` に置き、クリップボードは専用の
//! ものを使い、ショートカットは登録しない。窓は、使っている人の窓の後ろに出す。

use std::io::{BufRead, stdin};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Instant;

use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::NSPasteboard;
use objc2_foundation::NSString;
use shoclip_core::geometry::{Point, Rect, Side};
use shoclip_core::session::{Event, Kind};
use shoclip_core::settings::Appearance;
use shoclip_mac::overlay::{Choice, Press, Screen, stay_behind};

use shoclip_service::{Request, Service};
use tauri::{AppHandle, LogicalSize, Manager, WebviewWindow};

use crate::control::{Signal, post};
use crate::windows;

pub fn root() -> Option<PathBuf> {
    std::env::var_os("SHOCLIP_ROOT").map(PathBuf::from)
}

pub fn pasteboard() -> Retained<NSPasteboard> {
    NSPasteboard::pasteboardWithName(&NSString::from_str("app.product.shoclip.drive"))
}

/// 設定の窓と同じように、設定を変える。
fn change(app: &AppHandle, request: Request) {
    if app.state::<Arc<Service>>().handle(request).is_err() {
        println!("変えられない");
    }
}

fn wear(app: &AppHandle, appearance: Option<Appearance>) {
    change(app, Request::SetAppearance { appearance });
}

/// 読めなければ 0 にする。
fn word<T: FromStr + Default>(words: &[&str], at: usize) -> T {
    let word = words.get(at).and_then(|one| one.parse().ok());
    word.unwrap_or_default()
}

/// つかむ端。左か上なら -1、右か下なら 1。
fn side(words: &[&str]) -> Side {
    Side {
        x: word(words, 1),
        y: word(words, 2),
    }
}

/// ほかの窓に隠れていても、描き続けさせる。WebKit は、見えない窓の中身を捨てて、動きも止める。
pub fn keep_drawing(window: &WebviewWindow) {
    let done = window.with_webview(|view| {
        let view = view.inner().cast::<AnyObject>();
        // SAFETY: Tauri が持っている、生きている WKWebView。公開されていないが、確認のときだけ使う。
        unsafe {
            let _: () = msg_send![view, _setWindowOcclusionDetectionEnabled: false];
        }
    });
    if let Err(error) = done {
        println!("隠れている間も描かせられない: {error}");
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
            let number = |at: usize| word::<f64>(&words, at);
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
                "grab" => Signal::PressLast(Press::Grab),
                "carry" => Signal::PressLast(Press::Carry(Point {
                    x: number(1),
                    y: number(2),
                })),
                "stretch" => {
                    let by = Point {
                        x: number(3),
                        y: number(4),
                    };
                    Signal::PressLast(Press::Stretch(side(&words), by))
                }
                "release" => Signal::Press(word(&words, 1), Press::Release),
                "hold" => Signal::Press(word(&words, 1), Press::Grab),
                "size" => {
                    let by = Point {
                        x: number(3),
                        y: number(4),
                    };
                    Signal::PressLast(Press::Size(side(&words), by))
                }
                "grow" => Signal::PressLast(Press::Grow),
                "x" => Signal::PressLast(Press::Close),
                "space" => {
                    post(Signal::Space(true));
                    Signal::Space(false)
                }
                "zoom" => Signal::PressLast(Press::Zoom(number(1))),
                "stop" => match words.get(1).and_then(|one| one.parse().ok()) {
                    Some(id) => Signal::Press(id, Press::Stop),
                    None => Signal::PressLast(Press::Stop),
                },
                "drop" => Signal::Press(word(&words, 1), Press::Cancel),
                "stop-all" => Signal::StopAll,
                "click" => Signal::Clicked,
                "play" => Signal::PressLast(Press::Play),
                "seek" => Signal::PressLast(Press::Seek(number(1))),
                "trash" => Signal::PressLast(Press::Trash),
                "trash-key" => Signal::TrashKey,
                "escape" => Signal::Escape,
                "settings" => Signal::Show(windows::show_settings),
                "general" => Signal::Show(windows::show_general),
                "agents" => Signal::Show(|app| windows::show_pane(app, "agents")),
                "about" => Signal::Show(windows::show_about),
                "permission" => Signal::Show(windows::show_permission),
                "tutorial" => Signal::Show(windows::show_tutorial),
                "agents-on" => Signal::Show(|app| change(app, Request::SetAgents { allows: true })),
                "agents-off" => {
                    Signal::Show(|app| change(app, Request::SetAgents { allows: false }))
                }
                "look-auto" => Signal::Show(|app| wear(app, None)),
                "look-light" => Signal::Show(|app| wear(app, Some(Appearance::Light))),
                "look-dark" => Signal::Show(|app| wear(app, Some(Appearance::Dark))),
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
