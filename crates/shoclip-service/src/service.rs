use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::settings::{Appearance, Folder, Settings};
use shoclip_core::shortcut::{Purpose, Shortcut};

use crate::files::{Files, KEPT_DAYS, NotPlaced, Record, place};
use crate::request::{Agent, Failure, Refusal, Request, Scope, quoted};
use crate::system::System;
use crate::texts::Texts;
use crate::update::Updates;

const PURPOSES: [Purpose; 3] = [Purpose::Video, Purpose::Image, Purpose::Trash];

pub struct Service {
    files: Files,
    system: Arc<dyn System>,
    state: Mutex<Known>,
    updates: Updates,
}

struct Known {
    record: Record,
    /// macOS に登録できているショートカット
    working: Vec<Purpose>,
    /// 新しいキーを待っていて、今のショートカットを外しているか
    waits: bool,
    /// 最後に見たとき、前回の動画があったか
    has_last: bool,
}

/// 選べない値だったら、断る。
fn allowed(is_allowed: bool) -> Result<(), Failure> {
    if is_allowed {
        Ok(())
    } else {
        Err(Failure::NotAllowed)
    }
}

impl Service {
    #[must_use]
    pub fn new(files: Files, system: Arc<dyn System>) -> Self {
        let record = files.load();
        let has_last = record.last.is_some();
        Self {
            files,
            system,
            state: Mutex::new(Known {
                record,
                working: Vec::new(),
                waits: false,
                has_last,
            }),
            updates: Updates::default(),
        }
    }

    fn state(&self) -> MutexGuard<'_, Known> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[must_use]
    pub fn settings(&self) -> Settings {
        self.state().record.settings.clone()
    }

    /// 今の言語の文。
    #[must_use]
    pub fn texts(&self) -> &'static Texts {
        Texts::of(self.language())
    }

    fn language(&self) -> Language {
        let chosen = self.state().record.settings.language;
        chosen.unwrap_or_else(|| self.system.language())
    }

    #[must_use]
    pub const fn files(&self) -> &Files {
        &self.files
    }

    /// 保存してある設定のショートカットを効かせる。どれかが効かなければ `false` を返す。
    pub fn use_shortcuts(&self) -> bool {
        let settings = self.settings();
        let wanted = PURPOSES.map(|one| (one, settings.shortcut(one)));
        let working = self.system.use_shortcuts(&wanted);
        let is_all = working.len() == PURPOSES.len();
        let mut state = self.state();
        state.working = working;
        state.waits = false;
        is_all
    }

    /// 保存してある設定の明るさにする。
    pub fn use_appearance(&self) {
        self.system.use_appearance(self.settings().appearance);
    }

    /// 新しいキーを待つのをやめる。キーを待ったまま窓を閉じると、画面からは頼めない。
    pub fn stop_waiting(&self) {
        let waits = self.state().waits;
        if waits {
            self.use_shortcuts();
        }
    }

    /// 初めて起動したときに、ログイン時に開くようにする。利用者が切った後は、もう登録しない。
    pub fn open_at_login_first(&self) {
        // 開発中の実行ファイルは登録しない。
        if self.settings().has_set_login || !self.system.can_update() {
            return;
        }
        // 覚えられなければ、切っても次の起動で戻ってしまうので、登録しない。
        let kept = self.change(|settings| {
            settings.has_set_login = true;
            Ok(())
        });
        if kept.is_ok()
            && let Err(error) = self.system.open_at_login(true)
        {
            eprintln!("ログイン時に開くようにできませんでした: {error}");
        }
    }

    /// 今の設定をファイルに書く。初めての起動かどうかは、ファイルがあるかで見分ける。
    pub fn keep(&self) {
        // 書けなければ、次も初めての起動として扱う。
        let _ = self.files.save(&self.state().record);
    }

    /// 最後に保存した動画。[`Service::look`] で最後に見たときになければ `None`。
    #[must_use]
    pub fn last(&self) -> Option<PathBuf> {
        let state = self.state();
        state.record.last.clone().filter(|_| state.has_last)
    }

    /// 最後に保存した動画が、まだあるかを見る。切れたネットワークの先だと長く待つので、画面のスレッドから呼ばない。
    #[must_use]
    pub fn look(&self) -> Option<PathBuf> {
        let last = self.state().record.last.clone()?;
        let is_there = last.is_file();
        let mut state = self.state();
        if state.record.last.as_ref() == Some(&last) {
            state.has_last = is_there;
        }
        is_there.then_some(last)
    }

    /// 撮った動画を、保存先に移す。
    ///
    /// # Errors
    /// 保存先に書けないとき。`from` は残る。
    pub fn place(&self, from: &Path, folder: &Folder, stem: &str) -> Result<PathBuf, NotPlaced> {
        let folder = self
            .place_of(folder)
            .ok_or_else(|| NotPlaced(std::io::ErrorKind::NotFound.into()))?;
        self.place_in(from, &folder, stem)
    }

    /// 撮った動画を、選んだフォルダに移す。
    ///
    /// # Errors
    /// `folder` に書けないとき。`from` は残る。
    pub fn place_in(&self, from: &Path, folder: &Path, stem: &str) -> Result<PathBuf, NotPlaced> {
        let file = place(from, folder, stem)?;
        let mut state = self.state();
        state.record.last = Some(file.clone());
        state.has_last = true;
        // 覚えられなくても、動画は保存できている。
        let _ = self.files.save(&state.record);
        Ok(file)
    }

    /// 今の保存先。フォルダがあるかも見るので、画面のスレッドから呼ばない。
    #[must_use]
    pub fn folders(&self) -> Value {
        let settings = self.settings();
        let place = |kind| {
            let path = self.place_of(settings.folder(kind));
            let exists = path.as_ref().is_some_and(|path| path.is_dir());
            json!({"path": path, "exists": exists})
        };
        json!({
            "images": place(Kind::Image),
            "videos": place(Kind::Video),
            "captures": {"path": self.files.frames(), "kept_days": KEPT_DAYS},
        })
    }

    fn place_of(&self, folder: &Folder) -> Option<PathBuf> {
        match folder {
            Folder::Desktop => self.system.desktop(),
            Folder::Movies => self.system.movies(),
            Folder::Downloads => self.system.downloads(),
            Folder::Other(folder) => Some(folder.clone()),
        }
    }

    /// 窓からの頼みごとに答える。設定を変えたら、変えた後の設定を返す。
    ///
    /// # Errors
    /// できなかったときは、理由を返す。設定は変わらない。
    pub fn handle(&self, request: Request) -> Result<Value, Refusal> {
        match request {
            // 窓を開いた、または読み込み直した。前の画面で待っていたキーは、もう来ない。
            Request::Settings => self.stop_waiting(),
            Request::SetFormat { format } => self.change(|settings| {
                settings.format = format;
                Ok(())
            })?,
            Request::SetRate { rate } => {
                self.change(|settings| allowed(settings.set_rate(rate)))?
            }
            Request::SetMinutes { minutes } => {
                self.change(|settings| allowed(settings.set_minutes(minutes)))?
            }
            Request::SetImageFormat { format } => self.change(|settings| {
                settings.image_format = format;
                Ok(())
            })?,
            Request::SetFolder { kind, folder } => self.set_folder(kind, folder.into())?,
            Request::PickFolder { kind } => {
                let now = self.place_of(self.settings().folder(kind));
                if let Some(folder) =
                    self.pick(&now.unwrap_or_default(), |texts| &texts.screen.save_here)
                {
                    self.set_folder(kind, self.known(folder))?;
                }
            }
            Request::SetShortcut { kind, shortcut } => self.set_shortcut(kind, shortcut)?,
            Request::ResetShortcut { kind } => {
                self.set_shortcut(kind, Settings::default().shortcut(kind).clone())?;
            }
            Request::WaitForKeys { waits: true } => {
                self.state().waits = true;
                let _ = self.system.use_shortcuts(&[]);
            }
            Request::WaitForKeys { waits: false } => {
                self.use_shortcuts();
            }
            Request::SetSound { kind, plays } => self.change(|settings| {
                match kind {
                    Kind::Image => settings.plays_sound = plays,
                    Kind::Video => settings.plays_video_sound = plays,
                }
                Ok(())
            })?,
            Request::SetClosing { seconds } => {
                self.change(|settings| allowed(settings.set_closing(seconds)))?
            }
            Request::SetLogin { opens } => {
                self.system
                    .open_at_login(opens)
                    .map_err(|_| Failure::LoginRefused)?;
            }
            Request::SetLanguage { language } => self.change(|settings| {
                settings.language = language;
                Ok(())
            })?,
            Request::SetAppearance { appearance } => self.set_appearance(appearance)?,
            Request::Update => return Ok(self.update()),
            Request::CheckUpdate => {
                self.updates.check(&*self.system, true);
                return Ok(self.update());
            }
            Request::InstallUpdate => {
                // できなかった理由は、様子の中に入っている。
                let _ = self.install_update();
                return Ok(self.update());
            }
            Request::SetCheckUpdates { checks } => self.change(|settings| {
                settings.check_updates = checks;
                Ok(())
            })?,
            Request::SetAgents { allows } => self.set_agents(allows)?,
            Request::OpenKeyboard => return Ok(self.tell(|system| system.open_keyboard())),
            Request::CopyCommand { agent, scope } => {
                self.system.copy_text(&self.command(agent, scope)?);
                return Ok(Value::Null);
            }
            Request::RunCommand { agent, scope } => {
                self.run_command(agent, scope)?;
                return Ok(Value::Null);
            }
            Request::OpenLink { link } => {
                self.system.open_page(link.url());
                return Ok(Value::Null);
            }
            Request::AskPermission => return Ok(self.tell(|system| system.ask_permission())),
            Request::Reopen => return Ok(self.tell(|system| system.reopen())),
            Request::Later => return Ok(self.tell(|system| system.close_permission())),
            Request::ShowTutorial => return Ok(self.tell(|system| system.show_tutorial())),
            Request::CloseTutorial => return Ok(self.tell(|system| system.close_tutorial())),
        }
        Ok(self.view())
    }

    /// 返すもののない頼みごとをする。
    fn tell(&self, what: impl FnOnce(&dyn System)) -> Value {
        what(&*self.system);
        Value::Null
    }

    /// 設定がオンなら、新しい版を調べる。調べ終わるまで待つ。
    pub fn check_update_quietly(&self) {
        if self.settings().check_updates && self.system.can_update() {
            self.updates.check(&*self.system, false);
        }
    }

    /// 見つけてある、新しい版。
    #[must_use]
    pub fn offer(&self) -> Option<String> {
        self.updates.offer()
    }

    /// 見つけた版に入れ替えて、開き直す。
    ///
    /// # Errors
    /// 入れ替えられなかったとき。今の版で動き続ける。
    pub fn install_update(&self) -> Result<(), Failure> {
        self.updates.install(&*self.system)
    }

    fn update(&self) -> Value {
        json!(self.updates.view(self.system.can_update()))
    }

    fn view(&self) -> Value {
        let opens_at_login = self.system.opens_at_login();
        let system_uses_keys = self.system.is_used_by_system(&Shortcut::system_image());
        let shown = self.language();
        let program = self.system.program().unwrap_or_default();
        let command = |agent: Agent| {
            let of = |scope| agent.command(scope, &program);
            json!({ "agent": agent, "user": of(Scope::User), "project": of(Scope::Project) })
        };
        let commands: Vec<_> = Agent::ALL.into_iter().map(command).collect();
        let shown_keys = PURPOSES.map(|one| self.system.shown_keys(one));
        let state = self.state();
        let settings = &state.record.settings;
        let (folder, image_folder) = (settings.folder(Kind::Video), settings.folder(Kind::Image));
        let texts = Texts::of(shown);
        let [keys, image_keys, trash_keys] = shown_keys;
        let written =
            |keys: Option<String>, own: &Shortcut| keys.unwrap_or_else(|| own.to_string());
        let first = Settings::default();
        let is_changed = |one: &Purpose| settings.shortcut(*one) != first.shortcut(*one);
        let changed: Vec<_> = PURPOSES.into_iter().filter(is_changed).collect();
        json!({
            "format": settings.format,
            "rate": settings.rate(),
            "rates": settings.format.rates(),
            "minutes": settings.minutes(),
            "lengths": settings.format.lengths(),
            "imageFormat": settings.image_format,
            "folder": choice(folder),
            "folderName": texts.folder(folder),
            "imageFolder": choice(image_folder),
            "imageFolderName": texts.folder(image_folder),
            "shortcut": written(keys, &settings.shortcut),
            "hasShortcut": state.working.contains(&Purpose::Video),
            "imageShortcut": written(image_keys, &settings.image_shortcut),
            "hasImageShortcut": state.working.contains(&Purpose::Image),
            "trashShortcut": written(trash_keys, &settings.trash_shortcut),
            "hasTrashShortcut": state.working.contains(&Purpose::Trash),
            "changedShortcuts": changed,
            "systemUsesKeys": system_uses_keys,
            "playsSound": settings.plays_sound,
            "playsVideoSound": settings.plays_video_sound,
            "closesAfter": settings.closes_after,
            "closings": Settings::CLOSINGS,
            "opensAtLogin": opens_at_login,
            "language": settings.language,
            "shownLanguage": shown,
            "appearance": settings.appearance,
            "checksUpdates": settings.check_updates,
            "allowsAgents": settings.allows_agents,
            "commands": commands,
            "version": self.system.version(),
        })
    }

    /// 変えて保存する。保存できなければ、変える前に戻す。
    fn change(
        &self,
        change: impl FnOnce(&mut Settings) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        let mut state = self.state();
        let mut next = state.record.clone();
        change(&mut next.settings)?;
        self.files.save(&next).map_err(|_| Failure::NotSaved)?;
        state.record = next;
        Ok(())
    }

    fn set_appearance(&self, appearance: Option<Appearance>) -> Result<(), Failure> {
        self.change(|settings| {
            settings.appearance = appearance;
            Ok(())
        })?;
        self.use_appearance();
        Ok(())
    }

    fn pick(&self, now: &Path, button: impl Fn(&'static Texts) -> &'static str) -> Option<PathBuf> {
        self.system.pick_folder(now, button(self.texts()))
    }

    fn command(&self, agent: Agent, scope: Scope) -> Result<String, Failure> {
        let program = self.system.program().ok_or(Failure::NotAllowed)?;
        Ok(agent.command(scope, &program))
    }

    /// 登録用のコマンドを、ターミナルで実行する。フォルダを選ぶのをやめたら、何もしない。
    fn run_command(&self, agent: Agent, scope: Scope) -> Result<(), Failure> {
        let command = self.command(agent, scope)?;
        let place = match scope {
            Scope::User => "~".into(),
            Scope::Project => match self.pick(Path::new(""), |texts| &texts.screen.run_here) {
                Some(folder) => quoted(folder.display()),
                None => return Ok(()),
            },
        };
        // 何を実行したかが、結果と一緒に残るようにする。
        let script = format!("cd {place} || exit\ncat <<'END'\n$ {command}\nEND\n{command}\n");
        self.system.run_in_terminal(&script).map_err(|error| {
            eprintln!("ターミナルを開けませんでした: {error}");
            Failure::NotRun
        })
    }

    fn set_agents(&self, allows: bool) -> Result<(), Failure> {
        let serve = |allows| self.system.serve_agents(allows);
        serve(allows).map_err(|_| Failure::NotSaved)?;
        let changed = self.change(|settings| {
            settings.allows_agents = allows;
            Ok(())
        });
        if changed.is_err() {
            let _ = serve(!allows);
        }
        changed
    }

    fn set_folder(&self, kind: Kind, folder: Folder) -> Result<(), Failure> {
        self.change(|settings| {
            settings.set_folder(kind, folder);
            Ok(())
        })
    }

    /// 「その他…」でデスクトップなどを選んだら、名前で選んだのと同じにする。
    fn known(&self, picked: PathBuf) -> Folder {
        [Folder::Desktop, Folder::Movies, Folder::Downloads]
            .into_iter()
            .find(|folder| self.place_of(folder).is_some_and(|place| place == picked))
            .unwrap_or(Folder::Other(picked))
    }

    /// 断ったときは、前のショートカットを効かせ直す。
    fn set_shortcut(&self, kind: Purpose, shortcut: Shortcut) -> Result<(), Refusal> {
        let tried = shortcut.to_string();
        let changed = self.try_shortcut(kind, shortcut);
        self.use_shortcuts();
        changed.map_err(|reason| {
            let tried = (reason != Failure::UnknownKey).then_some(tried);
            Refusal { reason, tried }
        })
    }

    fn try_shortcut(&self, kind: Purpose, shortcut: Shortcut) -> Result<(), Failure> {
        shortcut.check()?;
        if self.system.is_used_by_system(&shortcut) {
            return Err(Failure::UsedBySystem);
        }
        let settings = self.settings();
        if PURPOSES
            .iter()
            .any(|other| *other != kind && *settings.shortcut(*other) == shortcut)
        {
            return Err(Failure::UsedByOther);
        }
        if self.system.use_shortcuts(&[(kind, &shortcut)]).is_empty() {
            return Err(Failure::NotRegistered);
        }
        self.change(|settings| {
            *settings.shortcut_mut(kind) = shortcut;
            Ok(())
        })
    }
}

/// 画面での、保存先の呼び名。
const fn choice(folder: &Folder) -> &'static str {
    match folder {
        Folder::Desktop => "desktop",
        Folder::Movies => "movies",
        Folder::Downloads => "downloads",
        Folder::Other(_) => "other",
    }
}
