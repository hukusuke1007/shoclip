//! OS に頼むこと。

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use shoclip_core::language::Language;
use shoclip_core::settings::Appearance;
use shoclip_core::shortcut::{Purpose, Shortcut};
use shoclip_service::{Failure, Offer, Service, System};
use tauri::{AppHandle, Manager, Theme};

use crate::control::{Signal, has_unsaved, post};
use crate::os::clipboard::{self, Picture};
use crate::os::desktop::{self, pasteboard};
use crate::os::keys;
use crate::os::sound::Sound;
use crate::{agent, leave, update, windows};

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
        desktop::pick_folder(now, button)
    }

    fn use_shortcuts(&self, wanted: &[(Purpose, &Shortcut)]) -> Vec<Purpose> {
        keys::listen(&self.app, wanted)
    }

    fn shown_keys(&self, purpose: Purpose) -> Option<String> {
        keys::shown(purpose)
    }

    fn is_used_by_system(&self, shortcut: &Shortcut) -> bool {
        keys::is_used_by_system(&self.app, shortcut)
    }

    fn open_keyboard(&self) {
        keys::open_settings(&self.app);
    }

    fn language(&self) -> Language {
        Language::of(&desktop::language())
    }

    fn use_appearance(&self, appearance: Option<Appearance>) {
        // アプリ全体に効く。後から作る窓も、この明るさで開く。
        self.app.set_theme(appearance.map(|one| match one {
            Appearance::Light => Theme::Light,
            Appearance::Dark => Theme::Dark,
        }));
    }

    fn opens_at_login(&self) -> bool {
        desktop::opens_at_login()
    }

    fn open_at_login(&self, opens: bool) -> Result<(), String> {
        desktop::open_at_login(opens)
    }

    fn ask_permission(&self) {
        desktop::ask_permission(&self.app);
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
        let file = self.cache.join(desktop::SCRIPT);
        // 読み終えたファイルは残さない。
        let script = format!("#!/bin/sh\nrm -f \"$0\"\n{script}");
        let made = file.with_extension("new");
        write_program(&made, &script)
            .and_then(|()| fs::rename(&made, &file))
            .map_err(|error| error.to_string())?;
        if is_driven() {
            return Ok(());
        }
        desktop::run_in_terminal(&file)
    }

    fn open_page(&self, url: &'static str) {
        desktop::open(url);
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

/// 通しの確認では鳴らさず、名前だけを出す。
pub fn play(sound: Sound) {
    if is_driven() {
        println!("音 {sound:?}");
    } else {
        sound.play();
    }
}

pub fn copy(files: &[&Path]) -> bool {
    clipboard::copy(files, &pasteboard())
}

pub fn copy_image(file: &Path, picture: &Picture) -> bool {
    clipboard::copy_image(file, picture, &pasteboard())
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
