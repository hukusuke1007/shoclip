//! メニューバーに常駐するアプリ。

mod control;
#[cfg(feature = "drive")]
mod drive;
mod leave;
mod notice;
mod store;
mod system;
mod tray;
mod windows;

use std::error::Error;
use std::sync::Arc;

use objc2::MainThreadMarker;
use serde_json::Value;
use shoclip_core::session::Event;
use shoclip_service::{Failure, Files, Refusal, Request, Service};
use tauri::{ActivationPolicy, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState;

use crate::control::{Signal, post};
use crate::system::Desktop;

/// 窓からの頼みごとは、すべてここを通る。
#[tauri::command]
async fn call(service: State<'_, Arc<Service>>, request: Request) -> Result<Value, Refusal> {
    let changes_shortcut = matches!(request, Request::SetShortcut { .. });
    let service = service.inner().clone();
    // フォルダを選び終わるのを待つ間に、ほかの頼みごとを止めない。
    let work = tauri::async_runtime::spawn_blocking(move || service.handle(request));
    let answer = work.await.map_err(|_| Failure::NotSaved)?;
    if changes_shortcut {
        tray::refresh();
    }
    answer
}

fn main() {
    let builder = if system::is_driven() {
        // 使っているアプリを二重起動とみなし、その設定の窓を前に出してしまう。
        tauri::Builder::default()
    } else {
        // 二重に起動したら、先に動いているほうの設定を出す。最初に登録する必要がある。
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::show_settings(app);
        }))
    };
    builder
        // 起動しただけで、使っているアプリからフォーカスを奪わない。窓を出すときは、自分で前に出る。
        .activate_ignoring_other_apps(false)
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|_, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        post(Signal::Session(Event::Shortcut));
                    }
                })
                .build(),
        )
        .menu(tray::app_menu)
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Destroyed) {
                window.state::<Arc<Service>>().stop_waiting();
            }
        })
        .on_menu_event(|app, event| tray::pressed(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![call, windows::fit])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("ShoClip を起動できませんでした")
        .run(|app, event| match event {
            // 番号がないのは、窓がすべて閉じたことによる終了。メニューバーには残る。
            RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            // Finder などから、もう一度開いた。
            RunEvent::Reopen { .. } => windows::show_settings(app),
            _ => {}
        });
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn Error>> {
    app.set_activation_policy(ActivationPolicy::Accessory);
    let handle = app.handle();
    let desktop = Desktop::new(handle);
    let is_first = !desktop.config().join("settings.json").exists();
    let files = Files::new(desktop.config(), desktop.cache())?;
    files.sweep();
    let service = Arc::new(Service::new(files, Arc::new(desktop)));
    app.manage(service.clone());
    tray::create(handle)?;
    control::start(handle, service.clone());
    if let Some(mtm) = MainThreadMarker::new() {
        leave::listen(mtm);
    }

    #[cfg(feature = "drive")]
    if drive::start() {
        return Ok(());
    }
    let has_shortcut = service.use_shortcut();
    // メニューバーに出ただけでは、起動したことも、使うキーも分からない。
    if is_first {
        service.keep();
        windows::show_first(handle);
    } else if !has_shortcut {
        windows::show_settings(handle);
    }
    Ok(())
}
