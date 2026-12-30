//! 撮ったものを、使っているアプリの入力欄に添付してよいかを決める。

use serde::{Deserialize, Serialize};

/// 添付できるアプリ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Place {
    T3Code,
    Cmux,
    Ghostty,
    GrokBuild,
    VsCode,
    Slack,
}

impl Place {
    pub const ALL: [Self; 6] = [
        Self::T3Code,
        Self::Cmux,
        Self::Ghostty,
        Self::GrokBuild,
        Self::VsCode,
        Self::Slack,
    ];

    /// 初めの対象。Slack は、投稿する前でも、貼った時点でファイルがアップロードされるので、選んだときだけにする。
    #[must_use]
    pub fn first() -> Vec<Self> {
        let is_safe = |place: &Self| *place != Self::Slack;
        Self::ALL.into_iter().filter(is_safe).collect()
    }

    /// 名前は変わることがあるので、バンドル ID で見分ける。
    #[must_use]
    pub fn of(bundle: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|place| place.bundle() == bundle)
    }

    #[must_use]
    pub const fn bundle(self) -> &'static str {
        match self {
            Self::T3Code => "com.t3tools.t3code",
            Self::Cmux => "com.cmuxterm.app",
            Self::Ghostty => "com.mitchellh.ghostty",
            // 旧 Cursor。改名しても変わっていない。
            Self::GrokBuild => "com.todesktop.230313mzl4w4u92",
            Self::VsCode => "com.microsoft.VSCode",
            Self::Slack => "com.tinyspeck.slackmacgap",
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::T3Code => "T3 Code",
            Self::Cmux => "cmux",
            Self::Ghostty => "Ghostty",
            Self::GrokBuild => "Grok Build",
            Self::VsCode => "VS Code",
            Self::Slack => "Slack",
        }
    }

    const fn is_terminal(self) -> bool {
        matches!(self, Self::Cmux | Self::Ghostty)
    }

    /// `field` に貼ってよいか。迷うものには貼らない。
    #[must_use]
    pub fn takes(self, field: &Field) -> bool {
        // 検索欄などは `AXTextField`。
        if field.role != "AXTextArea" || !field.subrole.is_empty() {
            return false;
        }
        // ターミナルは画面全体が1つの入力欄で、書けないと答えることがある。
        self.is_terminal()
            || field.can_write
                && !field
                    .classes
                    .iter()
                    .any(|class| NOT_FOR_AGENTS.contains(&class.as_str()))
    }
}

/// VS Code と、それをもとにしたアプリの、エージェントのものではない入力欄。
///
/// コードの編集画面はチャットと同じ種類に見え、貼るとソースコードにパスが入る。
const NOT_FOR_AGENTS: [&str; 3] = [
    // コードの編集画面
    "editor-instance",
    // 検索、置換、設定の絞り込み
    "monaco-inputbox",
    // コミットの文
    "scm-editor",
];

/// フォーカスのある部品。入力した中身は持たない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Field {
    pub role: String,
    /// パスワード欄や検索欄なら、その種類
    pub subrole: String,
    /// 値を書けるか
    pub can_write: bool,
    /// 自分と親の、DOM のクラス名
    pub classes: Vec<String>,
}

impl Field {
    /// 部品がまだそろっていないか。Electron のアプリは、初めて聞かれてから作り始める。
    #[must_use]
    pub fn is_vague(&self) -> bool {
        ["", "AXWindow", "AXWebArea", "AXGroup"].contains(&self.role.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(role: &str, classes: &[&str]) -> Field {
        Field {
            role: role.into(),
            can_write: true,
            classes: classes.iter().map(|class| (*class).into()).collect(),
            ..Field::default()
        }
    }

    #[test]
    fn a_chat_is_told_from_the_code_editor() {
        let chat = field("AXTextArea", &["monaco-editor", "chat-input-container"]);
        assert!(Place::VsCode.takes(&chat));
        for class in ["editor-instance", "monaco-inputbox", "scm-editor"] {
            let other = field("AXTextArea", &["monaco-editor", class]);
            assert!(!Place::VsCode.takes(&other), "{class}");
            assert!(!Place::GrokBuild.takes(&other), "{class}");
        }
    }

    #[test]
    fn searches_and_passwords_are_left_alone() {
        for place in Place::ALL {
            assert!(!place.takes(&Field::default()));
            assert!(!place.takes(&field("AXTextField", &[])));
            let secret = Field {
                subrole: "AXSecureTextField".into(),
                ..field("AXTextArea", &[])
            };
            assert!(!place.takes(&secret));
        }
    }

    #[test]
    fn only_a_terminal_may_say_it_cannot_be_written() {
        let screen = Field {
            can_write: false,
            ..field("AXTextArea", &[])
        };
        let taken = Place::ALL.into_iter().filter(|place| place.takes(&screen));
        assert_eq!(taken.collect::<Vec<_>>(), [Place::Cmux, Place::Ghostty]);
    }

    #[test]
    fn slack_waits_to_be_chosen() {
        assert_eq!(Place::first().len(), Place::ALL.len() - 1);
        assert!(!Place::first().contains(&Place::Slack));
        assert_eq!(Place::of("com.cmuxterm.app"), Some(Place::Cmux));
        assert_eq!(Place::of("com.apple.Safari"), None);
    }
}
