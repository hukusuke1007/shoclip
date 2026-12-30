//! ショートカットのキー。

use std::fmt;

use serde::{Deserialize, Serialize};

/// ショートカットですること。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Purpose {
    Video,
    Image,
    /// 撮った後の知らせのものを、ゴミ箱に入れる
    Trash,
}

/// 押したキー。`key` は、キーの位置を表す名前（`KeyboardEvent.code`）。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Shortcut {
    pub control: bool,
    pub option: bool,
    pub shift: bool,
    pub command: bool,
    pub key: String,
}

/// そのキーを使えない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unusable {
    /// 文字の入力や、ほとんどのアプリで使う操作（⌘C など）を奪う
    TooSimple,
    /// ショートカットにできないキー
    UnknownKey,
}

impl Shortcut {
    /// macOS では ⇧⌘、Linux では Ctrl と Shift と組み合わせる。Linux の Super は、デスクトップが使う。
    fn usual(key: &str) -> Self {
        Self {
            shift: true,
            control: cfg!(target_os = "linux"),
            command: !cfg!(target_os = "linux"),
            key: key.into(),
            ..Self::default()
        }
    }

    /// 録画の、初めのショートカット。
    #[must_use]
    pub fn video() -> Self {
        Self::usual("Digit2")
    }

    /// スクリーンショットの、初めのショートカット。画像、動画の順に、macOS の撮影（⇧⌘3〜5）の手前に並べる。
    #[must_use]
    pub fn image() -> Self {
        Self::usual("Digit1")
    }

    /// ゴミ箱に入れる、初めのショートカット。⌘⌫ は、文字の入力で使われる。
    #[must_use]
    pub fn trash() -> Self {
        Self::usual("Backspace")
    }

    /// macOS のスクリーンショットの、範囲を選ぶショートカット。macOS 側で切ってあれば、使える。
    #[must_use]
    pub fn system_image() -> Self {
        Self::usual("Digit4")
    }

    /// # Errors
    /// 使えないキーなら、その理由を返す。
    pub fn check(&self) -> Result<(), Unusable> {
        if name(&self.key).is_none() {
            return Err(Unusable::UnknownKey);
        }
        let held = [self.control, self.option, self.shift, self.command];
        let count = held.iter().filter(|is_held| **is_held).count();
        if count < 2 || !(self.control || self.option || self.command) {
            return Err(Unusable::TooSimple);
        }
        Ok(())
    }
}

/// ⌃⌥⇧⌘ の書き方。
#[cfg(not(target_os = "linux"))]
const MARKS: [&str; 4] = ["⌃", "⌥", "⇧", "⌘"];
#[cfg(target_os = "linux")]
const MARKS: [&str; 4] = ["Ctrl+", "Alt+", "Shift+", "Super+"];

/// メニューと同じ並びで書く。
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let held = [self.control, self.option, self.shift, self.command];
        for (is_held, mark) in held.into_iter().zip(MARKS) {
            if is_held {
                write!(f, "{mark}")?;
            }
        }
        write!(f, "{}", name(&self.key).unwrap_or("?"))
    }
}

/// キーに書かれた文字。ここにないキーは使えない。
fn name(key: &str) -> Option<&str> {
    let one = |rest: &'static [&'static str], prefix: &str| {
        let last = key.strip_prefix(prefix)?;
        rest.iter().copied().find(|name| *name == last)
    };
    const LETTERS: &[&str] = &[
        "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
        "S", "T", "U", "V", "W", "X", "Y", "Z",
    ];
    const DIGITS: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const FUNCTIONS: &[&str] = &[
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
    ];
    one(LETTERS, "Key")
        .or_else(|| one(DIGITS, "Digit"))
        .or_else(|| one(FUNCTIONS, ""))
        .or_else(|| (key == "Backspace").then_some("⌫"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(marks: &str, key: &str) -> Shortcut {
        Shortcut {
            control: marks.contains('⌃'),
            option: marks.contains('⌥'),
            shift: marks.contains('⇧'),
            command: marks.contains('⌘'),
            key: key.into(),
        }
    }

    #[test]
    fn the_first_shortcuts_can_be_used() {
        for shortcut in [Shortcut::video(), Shortcut::image(), Shortcut::trash()] {
            assert_eq!(shortcut.check(), Ok(()), "{shortcut}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn keys_are_written_with_their_names() {
        assert_eq!(Shortcut::video().to_string(), "Ctrl+Shift+2");
        assert_eq!(keys("⌘⌥", "F12").to_string(), "Alt+Super+F12");
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn keys_are_written_in_the_order_of_menus() {
        assert_eq!(Shortcut::video().to_string(), "⇧⌘2");
        assert_eq!(Shortcut::image().to_string(), "⇧⌘1");
        assert_eq!(Shortcut::trash().to_string(), "⇧⌘⌫");
        assert_eq!(keys("⌘⇧⌥⌃", "KeyR").to_string(), "⌃⌥⇧⌘R");
        assert_eq!(keys("⌘⌥", "F12").to_string(), "⌥⌘F12");
    }

    #[test]
    fn keys_that_would_break_other_apps_are_refused() {
        for (marks, key, reason) in [
            ("⌘", "KeyV", Unusable::TooSimple),
            ("⇧", "KeyA", Unusable::TooSimple),
            ("⌘", "Backspace", Unusable::TooSimple),
            ("", "F5", Unusable::TooSimple),
            ("⇧⌘", "Escape", Unusable::UnknownKey),
            ("⇧⌘", "KeyAA", Unusable::UnknownKey),
        ] {
            assert_eq!(keys(marks, key).check(), Err(reason), "{marks}{key}");
        }
        // macOS が使っているかは、利用者の設定で変わるので、ここでは断らない。
        assert_eq!(Shortcut::system_image().check(), Ok(()));
    }
}
