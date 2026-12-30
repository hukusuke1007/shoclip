//! 画面の言語。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Fr,
    Pt,
    It,
    Es,
    Ja,
    Ko,
    #[serde(rename = "zh-Hans")]
    ZhHans,
    #[serde(rename = "zh-Hant")]
    ZhHant,
}

impl Language {
    pub const ALL: [Self; 9] = [
        Self::En,
        Self::Fr,
        Self::Pt,
        Self::It,
        Self::Es,
        Self::Ja,
        Self::Ko,
        Self::ZhHans,
        Self::ZhHant,
    ];

    /// OS の言語（`ja-JP` など）に合うもの。対応していなければ英語にする。
    #[must_use]
    pub fn of(locale: &str) -> Self {
        let locale = locale.replace('_', "-").to_ascii_lowercase();
        let mut parts = locale.split(['-', '.', '@']);
        match parts.next().unwrap_or_default() {
            "fr" => Self::Fr,
            "pt" => Self::Pt,
            "it" => Self::It,
            "es" => Self::Es,
            "ja" => Self::Ja,
            "ko" => Self::Ko,
            // 字体の指定があれば、地域より優先する（`zh-Hans-HK` は簡体字）。
            "zh" => match parts.next() {
                Some("hant" | "tw" | "hk" | "mo") => Self::ZhHant,
                _ => Self::ZhHans,
            },
            _ => Self::En,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_of_the_mac_is_matched_to_one_we_have() {
        for (locale, language) in [
            ("ja-JP", Language::Ja),
            ("ja_JP.UTF-8", Language::Ja),
            ("pt-BR", Language::Pt),
            ("zh-TW", Language::ZhHant),
            ("zh-Hant-HK", Language::ZhHant),
            ("zh-Hans-HK", Language::ZhHans),
            ("zh", Language::ZhHans),
            ("en-JP", Language::En),
            ("de-DE", Language::En),
            ("", Language::En),
        ] {
            assert_eq!(Language::of(locale), language, "{locale}");
        }
    }
}
