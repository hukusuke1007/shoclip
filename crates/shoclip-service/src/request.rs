use serde::{Deserialize, Serialize};
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::settings::{Format, ImageFormat};
use shoclip_core::shortcut::{Shortcut, Unusable};

/// 窓からの頼みごと。画面から渡せるものは、ここにあるものだけにする。
#[derive(Debug, Clone, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    Settings,
    SetFormat {
        format: Format,
    },
    SetRate {
        rate: u32,
    },
    SetImageFormat {
        format: ImageFormat,
    },
    SetFolder {
        kind: Kind,
        folder: FolderChoice,
    },
    /// ほかのフォルダを選ぶ。場所は、画面からは受け取らない
    PickFolder {
        kind: Kind,
    },
    SetShortcut {
        kind: Kind,
        shortcut: Shortcut,
    },
    /// 新しいキーを待つ間は、今のショートカットで録画を始めない
    WaitForKeys {
        waits: bool,
    },
    SetLogin {
        opens: bool,
    },
    /// `null` なら OS に合わせる
    SetLanguage {
        language: Option<Language>,
    },
    AskPermission,
    Reopen,
    /// 許可の窓を閉じる
    Later,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FolderChoice {
    Desktop,
    Movies,
    Downloads,
}

/// できなかった理由と、試したキー。文は画面が決める。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    pub reason: Failure,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tried: Option<String>,
}

impl From<Failure> for Refusal {
    fn from(reason: Failure) -> Self {
        Self {
            reason,
            tried: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Failure {
    TooSimple,
    UsedBySystem,
    UnknownKey,
    /// もう片方のショートカットと同じ
    UsedByOther,
    /// macOS に登録できない
    NotRegistered,
    /// 選べない値
    NotAllowed,
    /// 設定を書けない
    NotSaved,
    /// macOS が、ログイン時に開く設定を断った
    LoginRefused,
}

impl From<Unusable> for Failure {
    fn from(reason: Unusable) -> Self {
        match reason {
            Unusable::TooSimple => Self::TooSimple,
            Unusable::UsedBySystem => Self::UsedBySystem,
            Unusable::UnknownKey => Self::UnknownKey,
        }
    }
}
