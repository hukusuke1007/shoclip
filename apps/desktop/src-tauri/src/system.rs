//! OS に頼むこと。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSModalResponse, NSModalResponseOK, NSOpenPanel, NSPasteboard, NSWorkspace,
};
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use shoclip_core::shortcut::Shortcut;
use shoclip_service::System;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::tray;
use crate::windows;

const PRIVACY: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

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

impl System for Desktop {
    fn desktop(&self) -> Option<PathBuf> {
        root()
            .map(|root| root.join("desktop"))
            .or(self.app.path().desktop_dir().ok())
    }

    fn movies(&self) -> Option<PathBuf> {
        self.app.path().video_dir().ok()
    }

    fn downloads(&self) -> Option<PathBuf> {
        self.app.path().download_dir().ok()
    }

    fn pick_folder(&self, now: &Path) -> Option<PathBuf> {
        let (picked, answer) = channel();
        let now = now.to_owned();
        DispatchQueue::main().exec_async(move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseDirectories(true);
            panel.setCanChooseFiles(false);
            panel.setCanCreateDirectories(true);
            panel.setPrompt(Some(&NSString::from_str("ここに保存")));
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

    fn use_shortcut(&self, shortcut: Option<&Shortcut>) -> Result<(), String> {
        let keys = self.app.global_shortcut();
        keys.unregister_all().map_err(|error| error.to_string())?;
        shortcut.map_or(Ok(()), |shortcut| {
            keys.register(tray::accelerator(shortcut).as_str())
                .map_err(|error| error.to_string())
        })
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
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(PRIVACY)) {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }

    fn reopen(&self) {
        self.app.request_restart();
    }

    fn close_permission(&self) {
        windows::close_permission(&self.app);
    }
}

/// ふだんは前に出ないアプリなので、窓を出すときだけ前に出る。
pub fn activate(mtm: MainThreadMarker) {
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}

pub fn reveal(file: &Path) {
    if let Some(url) = NSURL::from_file_path(file) {
        NSWorkspace::sharedWorkspace()
            .activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url]));
    }
}

pub fn copy(files: &[&Path]) -> bool {
    #[cfg(feature = "drive")]
    if is_driven() {
        return shoclip_mac::clipboard::copy(files, &crate::drive::pasteboard());
    }
    shoclip_mac::clipboard::copy(files, &NSPasteboard::generalPasteboard())
}

/// 通しの確認で動いているか。使っている人の前に、窓を出さない。
pub fn is_driven() -> bool {
    root().is_some()
}

/// 通しの確認で、設定や動画を置く場所。ふだんは `None`。
fn root() -> Option<PathBuf> {
    #[cfg(feature = "drive")]
    return crate::drive::root();
    #[cfg(not(feature = "drive"))]
    None
}
