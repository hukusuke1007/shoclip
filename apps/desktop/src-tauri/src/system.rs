//! OS に頼むこと。

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSModalResponse, NSModalResponseOK, NSOpenPanel, NSPasteboard, NSWorkspace,
};
use objc2_foundation::{NSArray, NSLocale, NSString, NSURL};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use shoclip_core::language::Language;
use shoclip_core::session::{Event, Kind};
use shoclip_core::settings::Appearance;
use shoclip_core::shortcut::{Purpose, Shortcut};
use shoclip_mac::clipboard::{self, Picture};
use shoclip_mac::sound::Sound;
use shoclip_mac::system_keys;
use shoclip_service::{Failure, Offer, Service, System};
use tauri::{AppHandle, Manager, Theme};
use tauri_plugin_global_shortcut::{
    GlobalShortcutExt, Shortcut as Keys, ShortcutEvent, ShortcutState,
};

use crate::control::{Signal, has_unsaved, post};
use crate::{agent, leave, tray, update, windows};

const PRIVACY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

const KEYBOARD: &str = "x-apple.systempreferences:com.apple.Keyboard-Settings.extension?Shortcuts";

/// 許可を頼んだ後か。許可は、開き直すまで効かない。
static HAS_ASKED: AtomicBool = AtomicBool::new(false);

pub fn has_asked() -> bool {
    HAS_ASKED.load(Ordering::Relaxed)
}

pub struct Desktop {
    app: AppHandle,
    config: PathBuf,
    cache: PathBuf,
}

impl Desktop {
    pub fn new(app: &AppHandle) -> Self {
        let folder = |known: tauri::Result<PathBuf>, name: &str| {
            root().map_or_else(|| known.unwrap_or_default(), |root| root.join(name))
        };
        Self {
            app: app.clone(),
            config: folder(app.path().app_config_dir(), "config"),
            cache: folder(app.path().app_cache_dir(), "cache"),
        }
    }

    pub fn config(&self) -> &Path {
        &self.config
    }

    pub fn cache(&self) -> &Path {
        &self.cache
    }
}

/// 保存先。通しの確認では、使っている人のフォルダに書かない。
fn folder(name: &str, known: impl FnOnce() -> tauri::Result<PathBuf>) -> Option<PathBuf> {
    root().map(|root| root.join(name)).or_else(|| known().ok())
}

impl System for Desktop {
    fn desktop(&self) -> Option<PathBuf> {
        folder("desktop", || self.app.path().desktop_dir())
    }

    fn movies(&self) -> Option<PathBuf> {
        folder("movies", || self.app.path().video_dir())
    }

    fn downloads(&self) -> Option<PathBuf> {
        folder("downloads", || self.app.path().download_dir())
    }

    fn pick_folder(&self, now: &Path, button: &str) -> Option<PathBuf> {
        let (picked, answer) = channel();
        let now = now.to_owned();
        let button = button.to_owned();
        DispatchQueue::main().exec_async(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseDirectories(true);
            panel.setCanChooseFiles(false);
            panel.setCanCreateDirectories(true);
            panel.setPrompt(Some(&NSString::from_str(&button)));
            panel.setDirectoryURL(NSURL::from_directory_path(&now).as_deref());
            let chosen = panel.clone();
            let answered = RcBlock::new(move |response: NSModalResponse| {
                let url = (response == NSModalResponseOK).then(|| chosen.URL());
                let _ = picked.send(url.flatten().and_then(|url| url.to_file_path()));
            });
            activate(mtm);
            panel.beginWithCompletionHandler(&answered);
        });
        answer.recv().ok().flatten()
    }

    fn use_shortcuts(&self, wanted: &[(Purpose, &Shortcut)]) -> Vec<Purpose> {
        let keys = self.app.global_shortcut();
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
            let name = tray::accelerator(shortcut);
            let is_registered = keys.on_shortcut(name.as_str(), pressed).is_ok();
            // 知らせを出している間だけ、`control.rs` が登録し直す。
            if purpose == Purpose::Trash && is_registered {
                let _ = keys.unregister(name.as_str());
            }
            // macOS 側を後からオンに戻すと、登録できてもこのアプリには届かない。
            (is_registered && !self.is_used_by_system(shortcut)).then_some(purpose)
        };
        let working = wanted.iter().filter_map(register).collect();
        // 新しいキーを待つ間は、1つも渡されない。
        post(Signal::Keys {
            waits: wanted.is_empty(),
        });
        working
    }

    fn is_used_by_system(&self, shortcut: &Shortcut) -> bool {
        let (reply, answer) = channel();
        let shortcut = shortcut.clone();
        // メインスレッドから呼んだときは、その場で動く。
        let asked = self.app.run_on_main_thread(move || {
            let is_used = MainThreadMarker::new()
                .is_some_and(|mtm| system_keys::is_used_by_capture(&shortcut, mtm));
            let _ = reply.send(is_used);
        });
        asked.is_ok() && answer.recv().unwrap_or(false)
    }

    fn open_keyboard(&self) {
        open(KEYBOARD);
    }

    fn language(&self) -> Language {
        let first = NSLocale::preferredLanguages().firstObject();
        Language::of(&first.map(|one| one.to_string()).unwrap_or_default())
    }

    fn use_appearance(&self, appearance: Option<Appearance>) {
        // アプリ全体に効く。後から作る窓も、この明るさで開く。
        self.app.set_theme(appearance.map(|one| match one {
            Appearance::Light => Theme::Light,
            Appearance::Dark => Theme::Dark,
        }));
    }

    fn opens_at_login(&self) -> bool {
        // SAFETY: 今動いているアプリの登録を聞くだけ。
        unsafe { SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled }
    }

    fn open_at_login(&self, opens: bool) -> Result<(), String> {
        // SAFETY: 今動いているアプリを登録するか、登録を消すだけ。
        let changed = unsafe {
            let login = SMAppService::mainAppService();
            if opens {
                login.registerAndReturnError()
            } else {
                login.unregisterAndReturnError()
            }
        };
        changed.map_err(|error| error.to_string())?;
        // 利用者がシステム設定で切った後は、登録できても、許可されるまで開かない。
        if opens && !self.opens_at_login() {
            return Err("システム設定で切られています".into());
        }
        Ok(())
    }

    fn ask_permission(&self) {
        HAS_ASKED.store(true, Ordering::Relaxed);
        shoclip_mac::permission::ask();
        open(PRIVACY);
    }

    fn reopen(&self) {
        post(Signal::Restart);
    }

    fn close_permission(&self) {
        windows::close_permission(&self.app);
    }

    fn show_tutorial(&self) {
        post(Signal::Show(windows::show_tutorial));
    }

    fn close_tutorial(&self) {
        windows::close_tutorial(&self.app);
    }

    fn is_busy(&self) -> bool {
        leave::is_busy() || has_unsaved()
    }

    fn version(&self) -> String {
        self.app.package_info().version.to_string()
    }

    fn can_update(&self) -> bool {
        update::is_supported()
    }

    fn find_update(&self) -> Result<Option<Arc<dyn Offer>>, Failure> {
        update::find(&self.app)
    }

    fn serve_agents(&self, allows: bool) -> Result<(), String> {
        if allows {
            let service = self.app.state::<Arc<Service>>().inner().clone();
            agent::open(service).map_err(|error| error.to_string())
        } else {
            agent::close();
            Ok(())
        }
    }

    fn program(&self) -> Option<PathBuf> {
        std::env::current_exe().ok()
    }

    fn copy_text(&self, text: &str) {
        let _ = clipboard::copy_text(text, &pasteboard());
    }

    fn run_in_terminal(&self, script: &str) -> Result<(), String> {
        let file = self.cache.join("shoclip-mcp.command");
        // 開くと、ターミナルが自分のシェルから実行する。読み終えたファイルは残さない。
        let script = format!("#!/bin/sh\nrm -f \"$0\"\n{script}");
        let made = file.with_extension("new");
        write_program(&made, &script)
            .and_then(|()| fs::rename(&made, &file))
            .map_err(|error| error.to_string())?;
        if is_driven() {
            return Ok(());
        }
        let opened = Command::new("/usr/bin/open")
            .args(["-b", "com.apple.Terminal"])
            .arg(&file)
            .status()
            .map_err(|error| error.to_string())?;
        opened
            .success()
            .then_some(())
            .ok_or_else(|| opened.to_string())
    }

    fn open_page(&self, url: &'static str) {
        open(url);
    }
}

/// 自分だけが読み書きと実行をできるファイルを作る。
fn write_program(file: &Path, text: &str) -> io::Result<()> {
    let _ = fs::remove_file(file);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(file)?;
    file.write_all(text.as_bytes())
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

/// 通しの確認では鳴らさず、名前だけを出す。
pub fn play(sound: Sound) {
    if is_driven() {
        println!("音 {sound:?}");
    } else {
        sound.play();
    }
}

/// ふだんは前に出ないアプリなので、窓を出すときだけ前に出る。
pub fn activate(mtm: MainThreadMarker) {
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}

fn open(url: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

pub fn reveal(file: &Path) {
    if let Some(url) = NSURL::from_file_path(file) {
        NSWorkspace::sharedWorkspace()
            .activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url]));
    }
}

pub fn copy(files: &[&Path]) -> bool {
    clipboard::copy(files, &pasteboard())
}

pub fn copy_image(file: &Path, picture: &Picture) -> bool {
    clipboard::copy_image(file, picture, &pasteboard())
}

fn pasteboard() -> Retained<NSPasteboard> {
    #[cfg(feature = "drive")]
    if is_driven() {
        return crate::drive::pasteboard();
    }
    NSPasteboard::generalPasteboard()
}

/// 通しの確認で動いているか。使っている人の前に、窓を出さない。
pub fn is_driven() -> bool {
    root().is_some()
}

/// 通しの確認で、設定や動画を置く場所。ふだんは `None`。
pub fn root() -> Option<PathBuf> {
    #[cfg(feature = "drive")]
    return crate::drive::root();
    #[cfg(not(feature = "drive"))]
    None
}
