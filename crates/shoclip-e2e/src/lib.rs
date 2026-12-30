//! 偽の OS。設定と許可の窓を、本物の設定やショートカットに触らずに動かす。

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use shoclip_core::attach::Place;
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::shortcut::Shortcut;
use shoclip_service::{Failure, Files, Offer, Service, System};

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
    pub asked: u32,
    pub reopened: u32,
    pub closed: u32,
    /// 配布元にある、新しい版
    pub offer: Option<String>,
    /// 配布元につながらない
    pub is_offline: bool,
    /// 入れ替えられない理由
    pub refuses_update: Option<Failure>,
    pub is_busy: bool,
    /// エージェントからの頼みごとを受け付けているか
    pub serves_agents: bool,
    /// 添付を許しているアプリ
    pub can_attach: Vec<Place>,
    /// 許可を、システム設定で足す macOS か
    pub adds_by_hand: bool,
    /// 添付の許可を頼まれた数
    pub asked_attach: u32,
    /// クリップボードの文字
    pub copied: String,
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
                system_keys: ["⇧⌘3", "⇧⌘4", "⇧⌘5"].map(Into::into).into(),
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
    fn is_used_by_system(&self, shortcut: &Shortcut) -> bool {
        self.state().system_keys.contains(&shortcut.to_string())
    }
    fn open_keyboard(&self) {
        self.state().opened.push("キーボードショートカット");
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
    fn lacks_attach(&self, place: Place) -> bool {
        !self.state().can_attach.contains(&place)
    }
    fn adds_by_hand(&self) -> bool {
        self.state().adds_by_hand
    }
    fn ask_attach(&self) {
        self.state().asked_attach += 1;
    }
    fn open_attach(&self) {
        self.state().opened.push("アクセシビリティ");
    }
    fn app_icon(&self, place: Place) -> Option<Vec<u8>> {
        // Slack だけ、入っていないことにする。
        (place != Place::Slack)
            .then(|| include_bytes!("../../../apps/desktop/src-tauri/icons/32x32.png").to_vec())
    }
    fn program(&self) -> Option<PathBuf> {
        Some("/Applications/ShoClip.app/Contents/MacOS/shoclip".into())
    }
    fn copy_text(&self, text: &str) {
        self.state().copied = text.into();
    }
    fn open_page(&self, url: &'static str) {
        self.state().opened.push(url);
    }
}
