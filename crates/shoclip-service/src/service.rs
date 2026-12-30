use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};
use shoclip_core::settings::{Folder, Settings};
use shoclip_core::shortcut::Shortcut;

use crate::files::{Files, NotPlaced, Record, place};
use crate::request::{Failure, FolderChoice, Refusal, Request};
use crate::system::System;

pub struct Service {
    files: Files,
    system: Arc<dyn System>,
    state: Mutex<Known>,
}

struct Known {
    record: Record,
    /// 今のショートカットを、macOS に登録できているか
    has_shortcut: bool,
}

impl Service {
    #[must_use]
    pub fn new(files: Files, system: Arc<dyn System>) -> Self {
        let record = files.load();
        Self {
            files,
            system,
            state: Mutex::new(Known {
                record,
                has_shortcut: false,
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, Known> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[must_use]
    pub fn settings(&self) -> Settings {
        self.state().record.settings.clone()
    }

    #[must_use]
    pub const fn files(&self) -> &Files {
        &self.files
    }

    /// 保存してある設定のショートカットを効かせる。できなければ `false` を返す。
    pub fn use_shortcut(&self) -> bool {
        let shortcut = self.settings().shortcut;
        let is_used = self.system.use_shortcut(Some(&shortcut)).is_ok();
        self.state().has_shortcut = is_used;
        is_used
    }

    /// 最後に保存した動画。動かしたり消したりした後なら `None`。
    #[must_use]
    pub fn last(&self) -> Option<PathBuf> {
        self.state()
            .record
            .last
            .clone()
            .filter(|file| file.is_file())
    }

    /// 撮った動画を、設定の保存先に移す。
    ///
    /// # Errors
    /// 保存先に書けないとき。`from` は残る。
    pub fn place(&self, from: &Path, stem: &str) -> Result<PathBuf, NotPlaced> {
        let folder = self
            .place_of(&self.settings().folder)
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
        // 覚えられなくても、動画は保存できている。
        let _ = self.files.save(&state.record);
        Ok(file)
    }

    /// 画面に出す、保存先の名前。
    #[must_use]
    pub fn folder_name(&self) -> String {
        name_of(&self.settings().folder)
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
            Request::Settings => {}
            Request::SetFormat { format } => self.change(|settings| {
                settings.format = format;
                Ok(())
            })?,
            Request::SetRate { rate } => self.change(|settings| {
                if settings.set_rate(rate) {
                    Ok(())
                } else {
                    Err(Failure::NotAllowed)
                }
            })?,
            Request::SetFolder { folder } => self.set_folder(match folder {
                FolderChoice::Desktop => Folder::Desktop,
                FolderChoice::Movies => Folder::Movies,
                FolderChoice::Downloads => Folder::Downloads,
            })?,
            Request::PickFolder => {
                let now = self.place_of(&self.settings().folder).unwrap_or_default();
                if let Some(folder) = self.system.pick_folder(&now) {
                    self.set_folder(self.known(folder))?;
                }
            }
            Request::SetShortcut { shortcut } => {
                let tried = shortcut.to_string();
                self.set_shortcut(shortcut).map_err(|reason| {
                    let tried = (reason != Failure::UnknownKey).then_some(tried);
                    Refusal { reason, tried }
                })?;
            }
            Request::WaitForKeys { waits: true } => {
                let _ = self.system.use_shortcut(None);
            }
            Request::WaitForKeys { waits: false } => {
                self.use_shortcut();
            }
            Request::SetLogin { opens } => {
                self.system
                    .open_at_login(opens)
                    .map_err(|_| Failure::LoginRefused)?;
            }
            Request::AskPermission => {
                self.system.ask_permission();
                return Ok(Value::Null);
            }
            Request::Reopen => {
                self.system.reopen();
                return Ok(Value::Null);
            }
            Request::Later => {
                self.system.close_permission();
                return Ok(Value::Null);
            }
        }
        Ok(self.view())
    }

    fn view(&self) -> Value {
        let opens_at_login = self.system.opens_at_login();
        let state = self.state();
        let settings = &state.record.settings;
        json!({
            "format": settings.format,
            "rate": settings.rate(),
            "rates": settings.format.rates(),
            "folder": match settings.folder {
                Folder::Desktop => "desktop",
                Folder::Movies => "movies",
                Folder::Downloads => "downloads",
                Folder::Other(_) => "other",
            },
            "folderName": name_of(&settings.folder),
            "shortcut": settings.shortcut.to_string(),
            "hasShortcut": state.has_shortcut,
            "opensAtLogin": opens_at_login,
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

    fn set_folder(&self, folder: Folder) -> Result<(), Failure> {
        self.change(|settings| {
            settings.folder = folder;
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
    fn set_shortcut(&self, shortcut: Shortcut) -> Result<(), Failure> {
        let changed = self.try_shortcut(shortcut);
        self.use_shortcut();
        changed
    }

    fn try_shortcut(&self, shortcut: Shortcut) -> Result<(), Failure> {
        shortcut.check()?;
        self.system
            .use_shortcut(Some(&shortcut))
            .map_err(|_| Failure::UsedByAnother)?;
        self.change(|settings| {
            settings.shortcut = shortcut;
            Ok(())
        })
    }
}

fn name_of(folder: &Folder) -> String {
    match folder {
        Folder::Desktop => "デスクトップ".into(),
        Folder::Movies => "ムービー".into(),
        Folder::Downloads => "ダウンロード".into(),
        // ディスクの一番上を選ぶと、最後の名前がない。
        Folder::Other(folder) => folder.file_name().map_or_else(
            || folder.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ),
    }
}
