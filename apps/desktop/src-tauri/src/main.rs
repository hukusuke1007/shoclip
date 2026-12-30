//! メニューバーに常駐するアプリ。

mod agent;
mod control;
#[cfg(feature = "drive")]
mod drive;
mod leave;
mod notice;
mod stage;
mod store;
mod system;
mod tray;
mod update;
mod windows;

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;

use objc2::MainThreadMarker;
use serde_json::Value;
use shoclip_service::{Failure, Files, Refusal, Request, Service};
use tauri::{ActivationPolicy, AppHandle, Manager, RunEvent, State, WindowEvent};

use crate::system::Desktop;

/// 窓からの頼みごとは、すべてここを通る。
#[tauri::command]
async fn call(
    app: AppHandle,
    service: State<'_, Arc<Service>>,
    request: Request,
) -> Result<Value, Refusal> {
    let changes_language = matches!(request, Request::SetLanguage { .. });
    let changes_menu = changes_language
        || matches!(
            request,
            Request::SetShortcut { .. } | Request::ResetShortcut { .. } | Request::CheckUpdate
        );
    let service = service.inner().clone();
    // フォルダを選び終わるのを待つ間に、ほかの頼みごとを止めない。
    let work = tauri::async_runtime::spawn_blocking(move || service.handle(request));
    let answer = work.await.map_err(|_| Failure::NotSaved)?;
    if changes_menu {
        tray::refresh();
    }
    if changes_language && let Err(error) = windows::translate(&app) {
        eprintln!("窓の言語を変えられませんでした: {error}");
    }
    answer
}

/// `shoclip` コマンドとして動かされたか。インストールすると、コマンドはアプリの実行ファイルへのリンクになる。
/// リンクからは、引数がなくても、アプリを起動せずに使い方を出す。
fn is_command() -> bool {
    std::env::args_os().len() > 1 || std::env::current_exe().is_ok_and(|exe| exe.is_symlink())
}

fn main() -> ExitCode {
    // 画面を持たず、起動中の ShoClip に取り次ぐだけ。
    if is_command() {
        return shoclip_cli::run(&agent::socket());
    }
    let builder = if system::is_driven() {
        // 使っているアプリを二重起動とみなし、その設定の窓を前に出してしまう。
        tauri::Builder::default()
    } else {
        // 二重に起動したら、先に動いているほうの窓を出す。最初に登録する必要がある。
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, _, _| {
            windows::reopen(app);
        }))
    };
    builder
        // 起動しただけで、使っているアプリからフォーカスを奪わない。窓を出すときは、自分で前に出る。
        .activate_ignoring_other_apps(false)
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match event {
                WindowEvent::CloseRequested { .. } => windows::closing(app, window.label()),
                WindowEvent::Destroyed => {
                    window.state::<Arc<Service>>().stop_waiting();
                    windows::closed(app, window.label());
                }
                _ => {}
            }
        })
        .on_menu_event(|app, event| tray::pressed(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![call, windows::fit, windows::carry])
        .setup(setup)
        .build(tauri::generate_context!())
        .expect("ShoClip を起動できませんでした")
        .run(|app, event| match event {
            // 番号がないのは、窓がすべて閉じたことによる終了。メニューバーには残る。
            RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            RunEvent::Reopen { .. } => windows::reopen(app),
            _ => {}
        });
    ExitCode::SUCCESS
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
    service.use_appearance();
    handle.set_menu(tray::app_menu(handle)?)?;
    tray::create(handle)?;
    control::start(handle, service.clone());
    if let Some(mtm) = MainThreadMarker::new() {
        leave::listen(mtm);
    }

    if service.settings().allows_agents
        && let Err(error) = agent::open(service.clone())
    {
        eprintln!("エージェントからの受付を始められませんでした: {error}");
    }

    #[cfg(feature = "drive")]
    if drive::start() {
        return Ok(());
    }
    service.open_at_login_first();
    update::keep_checking(service.clone());
    let has_shortcuts = service.use_shortcuts();
    // メニューバーに出ただけでは、起動したことも、使うキーも分からない。
    if is_first {
        service.keep();
        windows::show_tutorial(handle);
    } else if !has_shortcuts {
        windows::show_settings(handle);
    }
    Ok(())
}
