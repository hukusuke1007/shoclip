//! 偽の OS。設定と許可の窓を、本物の設定やショートカットに触らずに動かす。

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::shortcut::Shortcut;
use shoclip_service::{Files, Service, System};

/// 起きたことと、これから起きること。
#[derive(Debug, Default)]
pub struct State {
    /// 効いているショートカット
    pub shortcuts: Vec<String>,
    /// ほかのアプリが使っているショートカット
    pub taken: HashSet<String>,
    pub opens_at_login: bool,
    pub refuses_login: bool,
    /// フォルダの選択で選ばれるもの
    pub picked: Option<PathBuf>,
    /// OS の言語
    pub language: Language,
    pub asked: u32,
    pub reopened: u32,
    pub closed: u32,
}

pub struct Fake {
    pub root: PathBuf,
    state: Mutex<State>,
}

impl Fake {
    /// # Errors
    /// `root` に書けないとき。
    pub fn new(root: &Path) -> io::Result<Arc<Self>> {
        for folder in ["desktop", "movies", "downloads", "clips"] {
            fs::create_dir_all(root.join(folder))?;
        }
        Ok(Arc::new(Self {
            root: root.into(),
            state: Mutex::default(),
        }))
    }

    /// # Panics
    /// ほかのテストの処理が、途中で止まっているとき。
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// アプリを起動したのと同じ状態の、新しい `Service`。
    ///
    /// # Errors
    /// `root` に書けないとき。
    pub fn service(self: &Arc<Self>) -> io::Result<Service> {
        let files = Files::new(&self.root.join("config"), &self.root.join("cache"))?;
        let service = Service::new(files, self.clone());
        service.use_shortcuts();
        Ok(service)
    }
}

impl System for Fake {
    fn desktop(&self) -> Option<PathBuf> {
        Some(self.root.join("desktop"))
    }
    fn movies(&self) -> Option<PathBuf> {
        Some(self.root.join("movies"))
    }
    fn downloads(&self) -> Option<PathBuf> {
        Some(self.root.join("downloads"))
    }
    fn pick_folder(&self, _now: &Path) -> Option<PathBuf> {
        self.state().picked.clone()
    }
    fn use_shortcuts(&self, wanted: &[(Kind, &Shortcut)]) -> Vec<Kind> {
        let mut state = self.state();
        let mut working = Vec::new();
        state.shortcuts.clear();
        for (kind, shortcut) in wanted {
            let shortcut = shortcut.to_string();
            if !state.taken.contains(&shortcut) {
                state.shortcuts.push(shortcut);
                working.push(*kind);
            }
        }
        working
    }
    fn language(&self) -> Language {
        self.state().language
    }
    fn opens_at_login(&self) -> bool {
        self.state().opens_at_login
    }
    fn open_at_login(&self, opens: bool) -> Result<(), String> {
        let mut state = self.state();
        if state.refuses_login {
            return Err("断られた".into());
        }
        state.opens_at_login = opens;
        Ok(())
    }
    fn ask_permission(&self) {
        self.state().asked += 1;
    }
    fn reopen(&self) {
        self.state().reopened += 1;
    }
    fn close_permission(&self) {
        self.state().closed += 1;
    }
}
