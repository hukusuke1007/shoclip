//! 設定、許可、使い方の窓。閉じたら捨てて、WebView のメモリを空ける。

use std::sync::Arc;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindow};
use shoclip_mac::permission;
use shoclip_service::Service;
use tauri::{
    ActivationPolicy, AppHandle, LogicalPosition, LogicalSize, Manager, TitleBarStyle, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

use crate::{system, tray};

const SETTINGS: &str = "settings";
const PERMISSION: &str = "permission";
const TUTORIAL: &str = "tutorial";

pub fn show_settings(app: &AppHandle) {
    show(app, SETTINGS, SETTINGS);
}

pub fn show_general(app: &AppHandle) {
    show_pane(app, "general");
}

pub fn show_about(app: &AppHandle) {
    show_pane(app, "about");
}

pub fn show_pane(app: &AppHandle, pane: &str) {
    if let Some(window) = app.get_webview_window(SETTINGS)
        && let Err(error) = window.eval(format!("location.hash = '{pane}'"))
    {
        eprintln!("設定の表示を切り替えられませんでした: {error}");
    }
    show(app, SETTINGS, pane);
}

pub fn show_permission(app: &AppHandle) {
    show(app, PERMISSION, permission_page());
}

/// 使い方の3枚。初めて起動したときに出し、「アプリについて」からも開ける。
pub fn show_tutorial(app: &AppHandle) {
    show(app, TUTORIAL, TUTORIAL);
}

fn permission_page() -> &'static str {
    if system::has_asked() {
        "reopen"
    } else {
        PERMISSION
    }
}

/// 言語を変えたとき。設定の窓の中は、画面が自分で変える。
pub fn translate(app: &AppHandle) -> tauri::Result<()> {
    app.set_menu(tray::app_menu(app)?)?;
    // 使い方の窓の中は、前に出たときに画面が読み直す。
    let texts = app.state::<Arc<Service>>().texts();
    for (label, title) in [
        (SETTINGS, &texts.settings.title),
        (TUTORIAL, &texts.tutorial.title),
    ] {
        if let Some(window) = app.get_webview_window(label) {
            window.set_title(title)?;
        }
    }
    if let Some(window) = app.get_webview_window(PERMISSION) {
        let page = permission_page();
        window.eval(format!("location.hash = '{page}'; location.reload()"))?;
    }
    Ok(())
}

pub fn close_permission(app: &AppHandle) {
    close(app, PERMISSION);
}

pub fn close_tutorial(app: &AppHandle) {
    close(app, TUTORIAL);
}

fn close(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.close();
    }
}

/// Finder や Dock から、もう一度開いたとき。
pub fn reopen(app: &AppHandle) {
    if app.get_webview_window(TUTORIAL).is_some() {
        show_tutorial(app);
    } else if app.get_webview_window(PERMISSION).is_some() {
        show_permission(app);
    } else {
        show_settings(app);
    }
}

/// 窓がある間だけ、画面の左上にメニューを出す。macOS は、Dock に出るアプリにしかメニューを出さない。
fn show_app_menu(app: &AppHandle, shows: bool) {
    let policy = if shows {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    };
    if let Err(error) = app.set_activation_policy(policy) {
        eprintln!("アプリのメニューを切り替えられませんでした: {error}");
    }
}

/// `label` の窓が閉じるところ。
pub fn closing(app: &AppHandle, label: &str) {
    // 許可がないと、教わったショートカットを押しても撮れない。
    if label == TUTORIAL && !permission::is_allowed() {
        show_permission(app);
    }
}

/// `label` の窓が閉じた。
pub fn closed(app: &AppHandle, label: &str) {
    if app.webview_windows().keys().all(|other| other == label) {
        show_app_menu(app, false);
    }
}

fn show(app: &AppHandle, label: &str, page: &str) {
    // 「ShoClip を非表示」の後は、戻さないと窓が見えず、前にも出せない。
    if let Some(mtm) = MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm).unhideWithoutActivation();
    }
    if let Some(window) = app.get_webview_window(label) {
        // Dock にしまってあると、前に出せない。
        let _ = window.unminimize();
        if !system::is_driven() {
            let _ = window.set_focus();
        }
        return;
    }
    show_app_menu(app, true);
    let url = WebviewUrl::App(format!("index.html#{page}").into());
    // 中身が描けて `fit` が呼ばれるまでは、出さない。
    let window = WebviewWindowBuilder::new(app, label, url);
    let texts = app.state::<Arc<Service>>().texts();
    // 中身を窓の上端まで伸ばす。タイトルは、画面の左上のメニューや Mission Control に出る。
    let window = match label {
        SETTINGS => window
            .title(&texts.settings.title)
            .title_bar_style(TitleBarStyle::Overlay)
            .hidden_title(true)
            .traffic_light_position(LogicalPosition::new(16.0, 25.0))
            .inner_size(660.0, 580.0)
            .min_inner_size(660.0, 580.0),
        TUTORIAL => window
            .title(&texts.tutorial.title)
            .title_bar_style(TitleBarStyle::Overlay)
            .hidden_title(true)
            .traffic_light_position(LogicalPosition::new(14.0, 22.0))
            .inner_size(600.0, 608.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false),
        _ => window
            .title("ShoClip")
            .inner_size(400.0, 100.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false),
    };
    let made = window
        .visible(false)
        .focused(!system::is_driven())
        .always_on_bottom(system::is_driven())
        .build();
    match made {
        #[cfg(feature = "drive")]
        Ok(window) => crate::drive::keep_drawing(&window),
        #[cfg(not(feature = "drive"))]
        Ok(_) => {}
        Err(error) => {
            eprintln!("窓を作れませんでした: {error}");
            closed(app, label);
        }
    }
}

/// 中身が描けた窓を、まだ出していなければ出す。許可の窓だけは、高さを中身に合わせる。
#[tauri::command]
pub fn fit(window: WebviewWindow, height: f64) -> tauri::Result<()> {
    if window.label() == PERMISSION {
        let width = window
            .inner_size()?
            .to_logical::<f64>(window.scale_factor()?)
            .width;
        let height = height.clamp(80.0, 700.0) + title_height(&window)?;
        window.set_size(LogicalSize::new(width, height))?;
    }
    if !window.is_visible()? {
        window.center()?;
        window.show()?;
        if !system::is_driven() {
            window.set_focus()?;
        }
    }
    Ok(())
}

/// 窓を動かす。設定と使い方の窓にはタイトルバーがないので、画面の空いている所をつかんだら頼む。
#[tauri::command]
pub fn carry(window: WebviewWindow) -> tauri::Result<()> {
    window.start_dragging()
}

/// Tauri の窓は、中身がタイトルバーの下まで広がる。隠れる分だけ高くする。
fn title_height(window: &WebviewWindow) -> tauri::Result<f64> {
    let window = window.ns_window()?.cast::<NSWindow>();
    // SAFETY: Tauri が持っている、生きている窓。コマンドはメインスレッドで動く。
    let window = unsafe { &*window };
    Ok(window.frame().size.height - window.contentLayoutRect().size.height)
}
