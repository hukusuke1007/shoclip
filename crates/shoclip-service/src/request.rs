use std::path::Path;

use serde::{Deserialize, Serialize};
use shoclip_core::attach::Place;
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::settings::{Folder, Format, ImageFormat};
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
    /// 初めのキーに戻す
    ResetShortcut {
        kind: Kind,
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
    /// 更新の様子を見る
    Update,
    CheckUpdate,
    InstallUpdate,
    SetCheckUpdates {
        checks: bool,
    },
    /// エージェントが MCP で撮ることを許すか
    SetAgents {
        allows: bool,
    },
    /// 撮ったら、使っているアプリの入力欄に添付するか
    SetAttach {
        attaches: bool,
    },
    /// 添付するアプリに加える、または外す
    SetAttachTo {
        place: Place,
        attaches: bool,
    },
    /// 添付できるアプリの絵
    AppIcons,
    /// 添付に要る許可の設定を開く
    AllowAttach,
    /// MCP の登録用のコマンドを、クリップボードに入れる
    CopyCommand {
        agent: Agent,
    },
    OpenLink {
        link: Link,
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

impl From<FolderChoice> for Folder {
    fn from(choice: FolderChoice) -> Self {
        match choice {
            FolderChoice::Desktop => Self::Desktop,
            FolderChoice::Movies => Self::Movies,
            FolderChoice::Downloads => Self::Downloads,
        }
    }
}

/// 登録用のコマンドがあるエージェント。
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Agent {
    Claude,
    Codex,
    /// Antigravity CLI
    Agy,
    OpenCode,
    Grok,
}

impl Agent {
    pub(crate) const ALL: [Self; 5] = [
        Self::Claude,
        Self::Codex,
        Self::Agy,
        Self::OpenCode,
        Self::Grok,
    ];

    /// シェルに貼り付ける、1行のコマンド。
    pub(crate) fn command(self, program: &Path) -> String {
        let add = match self {
            Self::Claude => "claude mcp add --scope user",
            Self::Codex => "codex mcp add",
            Self::Agy => "agy mcp add",
            Self::OpenCode => "opencode mcp add --global",
            // 初めから、すべてのプロジェクトで使える。
            Self::Grok => "grok mcp add",
        };
        // シェルが読み替える文字が、場所に入っていてもよいようにする。
        let program = program.display().to_string().replace('\'', r"'\''");
        format!("{add} shoclip -- '{program}' mcp")
    }
}

/// 開けるページ。画面から URL は受け取らない。
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Link {
    Github,
    X,
    License,
}

impl Link {
    pub(crate) const fn url(self) -> &'static str {
        match self {
            Self::Github => "https://github.com/hukusuke1007/shoclip",
            Self::X => "https://x.com/hobbydevelop",
            Self::License => "https://github.com/hukusuke1007/shoclip/blob/main/LICENSE",
        }
    }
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
    /// 新しい版を調べられない
    CheckFailed,
    UpdateFailed,
    /// ディスクイメージなど、書き換えられない場所で動いている
    Misplaced,
    /// 録画や保存の途中
    Busy,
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
