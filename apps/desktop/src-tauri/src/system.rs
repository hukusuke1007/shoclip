//! OS に頼むこと。

use std::path::{Path, PathBuf};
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
use shoclip_core::attach::Place;
use shoclip_core::language::Language;
use shoclip_core::session::{Event, Kind};
use shoclip_core::shortcut::Shortcut;
use shoclip_mac::app_icon;
use shoclip_mac::clipboard::{self, Picture};
use shoclip_mac::field::{self, Target};
use shoclip_mac::system_keys;
use shoclip_service::{Failure, Offer, Service, System};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{
    GlobalShortcutExt, Shortcut as Keys, ShortcutEvent, ShortcutState,
};

use crate::control::{Signal, has_unsaved, post};
use crate::{agent, leave, tray, update, windows};

const PRIVACY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

/// macOS 27.3 からは「システムとアプリの保護の上書き」が開く。
const ACCESSIBILITY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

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

    fn pick_folder(&self, now: &Path) -> Option<PathBuf> {
        let (picked, answer) = channel();
        let now = now.to_owned();
        let prompt = &self.app.state::<Arc<Service>>().texts().screen.save_here;
        DispatchQueue::main().exec_async(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseDirectories(true);
            panel.setCanChooseFiles(false);
            panel.setCanCreateDirectories(true);
            panel.setPrompt(Some(&NSString::from_str(prompt)));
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

    fn use_shortcuts(&self, wanted: &[(Kind, &Shortcut)]) -> Vec<Kind> {
        let keys = self.app.global_shortcut();
        if let Err(error) = keys.unregister_all() {
            eprintln!("前のショートカットを外せませんでした: {error}");
        }
        let register = |(kind, shortcut): &(Kind, &Shortcut)| {
            let kind = *kind;
            let pressed = move |_: &AppHandle, _: &Keys, event: ShortcutEvent| {
                if event.state() == ShortcutState::Pressed {
                    post(Signal::Session(Event::Shortcut(kind)));
                }
            };
            let is_registered = keys
                .on_shortcut(tray::accelerator(shortcut).as_str(), pressed)
                .is_ok();
            // macOS 側を後からオンに戻すと、登録できてもこのアプリには届かない。
            (is_registered && !self.is_used_by_system(shortcut)).then_some(kind)
        };
        wanted.iter().filter_map(register).collect()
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

    fn lacks_attach(&self, place: Place) -> bool {
        !is_driven() && app_icon::is_installed(place.bundle()) && !field::is_allowed(place)
    }

    fn adds_by_hand(&self) -> bool {
        field::is_added_by_hand()
    }

    fn ask_attach(&self) {
        field::ask();
    }

    fn open_attach(&self) {
        // 頼まないと、一覧にも、27.3 からの「最近の要求」にも、ShoClip が載らない。
        field::ask();
        open(ACCESSIBILITY);
    }

    fn app_icon(&self, place: Place) -> Option<Vec<u8>> {
        app_icon::png(place.bundle())
    }

    fn program(&self) -> Option<PathBuf> {
        std::env::current_exe().ok()
    }

    fn copy_text(&self, text: &str) {
        let _ = clipboard::copy_text(text, &pasteboard());
    }

    fn open_page(&self, url: &'static str) {
        open(url);
    }
}

/// Esc を、どのアプリを使っていても受け取る、またはやめる。受け取っている間は、ほかのアプリに届かない。
pub fn catch_escape(app: &AppHandle, catches: bool) {
    const KEY: &str = "Escape";
    let keys = app.global_shortcut();
    if is_driven() || keys.is_registered(KEY) == catches {
        return;
    }
    let pressed = |_: &AppHandle, _: &Keys, event: ShortcutEvent| {
        if event.state() == ShortcutState::Pressed {
            post(Signal::Escape);
        }
    };
    let changed = if catches {
        keys.on_shortcut(KEY, pressed)
    } else {
        keys.unregister(KEY)
    };
    if let Err(error) = changed {
        eprintln!("Esc の受け取りを切り替えられませんでした: {error}");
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

/// 使っている、添付できるアプリ。
pub fn front() -> Option<Target> {
    #[cfg(feature = "drive")]
    if is_driven() {
        return crate::drive::front();
    }
    field::front().filter(|target| field::is_allowed(target.place))
}

/// フォーカスが、貼ってよい入力欄にあるか。
pub fn takes(target: Target) -> bool {
    // 通しの確認の相手は、手前に出さないので、フォーカスを持てない。
    is_driven() || field::takes(target)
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
