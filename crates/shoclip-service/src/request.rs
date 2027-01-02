use std::fmt::Display;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::json;
use shoclip_core::language::Language;
use shoclip_core::session::Kind;
use shoclip_core::settings::{Appearance, Folder, Format, ImageFormat};
use shoclip_core::shortcut::{Purpose, Shortcut, Unusable};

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
    /// 長さの上限（分）。`null` なら制限なし
    SetMinutes {
        minutes: Option<u32>,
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
        kind: Purpose,
        shortcut: Shortcut,
    },
    /// 初めのキーに戻す
    ResetShortcut {
        kind: Purpose,
    },
    /// 新しいキーを待つ間は、今のショートカットで録画を始めない
    WaitForKeys {
        waits: bool,
    },
    /// 撮ったときに、音を鳴らすか
    SetSound {
        kind: Kind,
        plays: bool,
    },
    /// 保存した知らせを、自動で閉じるまでの秒数。`null` なら閉じない
    SetClosing {
        seconds: Option<u32>,
    },
    SetLogin {
        opens: bool,
    },
    /// `null` なら OS に合わせる
    SetLanguage {
        language: Option<Language>,
    },
    /// `null` なら OS に合わせる
    SetAppearance {
        appearance: Option<Appearance>,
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
    /// macOS のショートカットの設定を開く
    OpenKeyboard,
    /// MCP の登録用のコマンドを、クリップボードに入れる
    CopyCommand {
        agent: Agent,
        scope: Scope,
    },
    /// 同じコマンドを、ターミナルで実行する。プロジェクトに登録するなら、先にフォルダを選ぶ
    RunCommand {
        agent: Agent,
        scope: Scope,
    },
    OpenLink {
        link: Link,
    },
    AskPermission,
    Reopen,
    /// 許可の窓を閉じる
    Later,
    ShowTutorial,
    CloseTutorial,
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
    Codex,
    Claude,
    /// Antigravity CLI
    Agy,
    Grok,
    OpenCode,
}

/// MCP を登録する範囲。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scope {
    /// この Mac の、すべてのプロジェクト
    User,
    /// 1つのプロジェクト。そのフォルダで実行する
    Project,
}

/// シェルが読み替える文字が入っていてもよいように、囲む。
pub(crate) fn quoted(text: impl Display) -> String {
    format!("'{}'", text.to_string().replace('\'', r"'\''"))
}

/// `agy mcp add` は、全体の設定にしか書けない。プロジェクトの設定には、OS に入っている道具で書き足す。
fn add_to_agy_project(program: &str) -> String {
    let file = ".agents/mcp_config.json";
    let empty = quoted(json!({"mcpServers": {}}));
    let server = quoted(json!({"command": program, "args": ["mcp"]}));
    if cfg!(target_os = "linux") {
        let script = "import json, sys; from pathlib import Path; file = Path(sys.argv[1]); \
                      all = json.loads(file.read_text() or \"{}\") if file.exists() else {}; \
                      all.setdefault(\"mcpServers\", {})[\"shoclip\"] = json.loads(sys.argv[2]); \
                      file.parent.mkdir(exist_ok=True); \
                      file.write_text(json.dumps(all, indent=2, ensure_ascii=False) + \"\\n\")";
        return format!("python3 -c {} {file} {server}", quoted(script));
    }
    format!(
        "mkdir -p .agents; [ -s {file} ] || echo {empty} > {file}; \
         plutil -replace mcpServers.shoclip -json {server} -r {file}"
    )
}

impl Agent {
    /// 画面に並べる順
    pub(crate) const ALL: [Self; 5] = [
        Self::Codex,
        Self::Claude,
        Self::Agy,
        Self::Grok,
        Self::OpenCode,
    ];

    /// シェルに貼り付ける、1行のコマンド。
    pub(crate) fn command(self, scope: Scope, program: &Path) -> String {
        let program = program.display().to_string();
        let add = match (self, scope) {
            (Self::Claude, Scope::User) => "claude mcp add --scope user",
            (Self::Claude, Scope::Project) => "claude mcp add --scope project",
            (Self::Codex, Scope::User) => "codex mcp add",
            // 登録先の指定がないので、設定の置き場所をプロジェクトの中に替える。
            (Self::Codex, Scope::Project) => "mkdir -p .codex; CODEX_HOME=.codex codex mcp add",
            (Self::Agy, Scope::User) => "agy mcp add",
            (Self::Agy, Scope::Project) => return add_to_agy_project(&program),
            (Self::OpenCode, Scope::User) => "opencode mcp add --global",
            (Self::OpenCode, Scope::Project) => "opencode mcp add",
            (Self::Grok, Scope::User) => "grok mcp add --scope user",
            (Self::Grok, Scope::Project) => "grok mcp add --scope project",
        };
        format!("{add} shoclip -- {} mcp", quoted(program))
    }
}

/// 開けるページ。画面から URL は受け取らない。
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Link {
    /// 公式サイト。見る人の言語のページに、サイトが振り分ける
    Site,
    Github,
    X,
    License,
}

impl Link {
    pub(crate) const fn url(self) -> &'static str {
        match self {
            Self::Site => "https://shoclip.pages.dev",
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
    /// ターミナルを開けない
    NotRun,
}

impl From<Unusable> for Failure {
    fn from(reason: Unusable) -> Self {
        match reason {
            Unusable::TooSimple => Self::TooSimple,
            Unusable::UnknownKey => Self::UnknownKey,
        }
    }
}
