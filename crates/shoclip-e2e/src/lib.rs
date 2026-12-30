//! 偽の OS。アプリの窓を、本物の設定やショートカットに触らずに動かす。

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use shoclip_core::language::Language;
use shoclip_core::settings::Appearance;
use shoclip_core::shortcut::{Purpose, Shortcut};
use shoclip_service::{Failure, Files, Offer, Service, System};

/// 初めのショートカットと同じ組み合わせの書き方。
#[must_use]
pub fn usual(key: &str) -> String {
    let marks = if cfg!(target_os = "linux") {
        "Ctrl+Shift+"
    } else {
        "⇧⌘"
    };
    format!("{marks}{key}")
}

/// 起きたことと、これから起きること。
#[derive(Debug, Default)]
pub struct State {
    /// 効いているショートカット
    pub shortcuts: Vec<String>,
    /// ほかのアプリが使っているショートカット
    pub taken: HashSet<String>,
    /// macOS のスクリーンショットが使っているショートカット
    pub system_keys: HashSet<String>,
    pub opens_at_login: bool,
    pub refuses_login: bool,
    /// フォルダの選択で選ばれるもの
    pub picked: Option<PathBuf>,
    /// OS の言語
    pub language: Language,
    /// 窓の明るさ。`None` なら OS に合わせている
    pub appearance: Option<Appearance>,
    pub asked: u32,
    pub reopened: u32,
    pub closed: u32,
    /// 使い方の窓を開いた回数と、閉じた回数
    pub showed_tutorial: u32,
    pub closed_tutorial: u32,
    /// 配布元にある、新しい版
    pub offer: Option<String>,
    /// 配布元につながらない
    pub is_offline: bool,
    /// 入れ替えられない理由
    pub refuses_update: Option<Failure>,
    pub is_busy: bool,
    /// エージェントからの頼みごとを受け付けているか
    pub serves_agents: bool,
    /// クリップボードの文字
    pub copied: String,
    /// ターミナルで実行したもの
    pub ran: Vec<String>,
    /// ターミナルを開けない
    pub refuses_terminal: bool,
    pub installed: Vec<String>,
    /// 開いたページ
    pub opened: Vec<&'static str>,
}

struct FakeOffer {
    version: String,
    fake: Arc<Fake>,
}

impl Offer for FakeOffer {
    fn version(&self) -> &str {
        &self.version
    }
    fn install(&self) -> Result<(), Failure> {
        let mut state = self.fake.state();
        if let Some(reason) = state.refuses_update {
            return Err(reason);
        }
        state.installed.push(self.version.clone());
        Ok(())
    }
}

pub struct Fake {
    pub root: PathBuf,
    state: Mutex<State>,
    me: Weak<Self>,
}

impl Fake {
    /// # Errors
    /// `root` に書けないとき。
    pub fn new(root: &Path) -> io::Result<Arc<Self>> {
        for folder in ["desktop", "movies", "downloads", "clips"] {
            fs::create_dir_all(root.join(folder))?;
        }
        Ok(Arc::new_cyclic(|me| Self {
            root: root.into(),
            state: Mutex::new(State {
                system_keys: ["3", "4", "5"].map(usual).into(),
                ..State::default()
            }),
            me: me.clone(),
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
        service.use_appearance();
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
    fn pick_folder(&self, _now: &Path, _button: &str) -> Option<PathBuf> {
        self.state().picked.clone()
    }
    fn use_shortcuts(&self, wanted: &[(Purpose, &Shortcut)]) -> Vec<Purpose> {
        let mut state = self.state();
        let mut working = Vec::new();
        state.shortcuts.clear();
        for (purpose, shortcut) in wanted {
            let shortcut = shortcut.to_string();
            if !state.taken.contains(&shortcut) {
                state.shortcuts.push(shortcut);
                working.push(*purpose);
            }
        }
        working
    }
    fn is_used_by_system(&self, shortcut: &Shortcut) -> bool {
        self.state().system_keys.contains(&shortcut.to_string())
    }
    fn open_keyboard(&self) {
        self.state().opened.push("キーボードショートカット");
    }
    fn language(&self) -> Language {
        self.state().language
    }
    fn use_appearance(&self, appearance: Option<Appearance>) {
        self.state().appearance = appearance;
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
    fn show_tutorial(&self) {
        self.state().showed_tutorial += 1;
    }
    fn close_tutorial(&self) {
        self.state().closed_tutorial += 1;
    }
    fn is_busy(&self) -> bool {
        self.state().is_busy
    }
    fn version(&self) -> String {
        "0.1.0".into()
    }
    fn can_update(&self) -> bool {
        true
    }
    fn find_update(&self) -> Result<Option<Arc<dyn Offer>>, Failure> {
        let state = self.state();
        if state.is_offline {
            return Err(Failure::CheckFailed);
        }
        let found = state.offer.clone().zip(self.me.upgrade());
        Ok(found.map(|(version, fake)| Arc::new(FakeOffer { version, fake }) as Arc<dyn Offer>))
    }
    fn serve_agents(&self, allows: bool) -> Result<(), String> {
        self.state().serves_agents = allows;
        Ok(())
    }
    fn program(&self) -> Option<PathBuf> {
        Some("/Applications/ShoClip.app/Contents/MacOS/shoclip".into())
    }
    fn copy_text(&self, text: &str) {
        self.state().copied = text.into();
    }
    fn run_in_terminal(&self, script: &str) -> Result<(), String> {
        let mut state = self.state();
        if state.refuses_terminal {
            return Err("開けない".into());
        }
        state.ran.push(script.into());
        Ok(())
    }
    fn open_page(&self, url: &'static str) {
        self.state().opened.push(url);
    }
}
