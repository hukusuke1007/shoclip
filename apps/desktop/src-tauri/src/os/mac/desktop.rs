//! macOS に頼むこと。

use std::path::{Path, PathBuf};
use std::process::Command;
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
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update};

const PRIVACY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

/// 許可がないときに、エージェントに見せる文。
pub const NO_PERMISSION: &str = "ShoClip doesn’t have the Screen Recording permission. Ask the user to \
                                 allow ShoClip in System Settings > Privacy & Security > Screen & System \
                                 Audio Recording.";

/// ターミナルで実行するファイルの名前。開くと、ターミナルが自分のシェルから実行する。
pub const SCRIPT: &str = "shoclip-mcp.command";

/// 許可を頼んだ後か。許可は、開き直すまで効かない。
static HAS_ASKED: AtomicBool = AtomicBool::new(false);

pub fn has_asked() -> bool {
    HAS_ASKED.load(Ordering::Relaxed)
}

/// 画面収録の許可を頼む。
pub fn ask_permission(_: &AppHandle) {
    HAS_ASKED.store(true, Ordering::Relaxed);
    shoclip_mac::permission::ask();
    open(PRIVACY);
}

/// アプリの設定を置く場所。窓口（`tauri`）を使わずに求める。
pub fn config() -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    home.join("Library/Application Support/app.product.shoclip")
}

pub fn pick_folder(now: &Path, button: &str) -> Option<PathBuf> {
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

/// OS の言語（`ja-JP` など）。
pub fn language() -> String {
    let first = NSLocale::preferredLanguages().firstObject();
    first.map(|one| one.to_string()).unwrap_or_default()
}

pub fn opens_at_login() -> bool {
    // SAFETY: 今動いているアプリの登録を聞くだけ。
    unsafe { SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled }
}

pub fn open_at_login(opens: bool) -> Result<(), String> {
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
    if opens && !opens_at_login() {
        return Err("システム設定で切られています".into());
    }
    Ok(())
}

/// 更新を入れる。
pub fn install(update: &Update, archive: &[u8]) -> Result<(), Error> {
    update.install(archive)
}

/// 書いてある命令を、ターミナルで実行する。
pub fn run_in_terminal(script: &Path) -> Result<(), String> {
    let opened = Command::new("/usr/bin/open")
        .args(["-b", "com.apple.Terminal"])
        .arg(script)
        .status()
        .map_err(|error| error.to_string())?;
    opened
        .success()
        .then_some(())
        .ok_or_else(|| opened.to_string())
}

/// ふだんは前に出ないアプリなので、窓を出すときだけ前に出る。
pub fn activate(mtm: MainThreadMarker) {
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}

pub fn open(url: &str) {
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

pub fn pasteboard() -> Retained<NSPasteboard> {
    #[cfg(feature = "drive")]
    if crate::system::is_driven() {
        return crate::drive::pasteboard();
    }
    NSPasteboard::generalPasteboard()
}
