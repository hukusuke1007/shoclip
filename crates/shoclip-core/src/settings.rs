//! 設定。

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::shortcut::Shortcut;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    #[default]
    Mp4,
    Gif,
}

impl Format {
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Gif => "gif",
        }
    }

    /// 選べるフレームレート。GIF の1枚の長さは 1/100 秒の倍数なので、割り切れるものだけにする。
    #[must_use]
    pub const fn rates(self) -> &'static [u32] {
        match self {
            Self::Mp4 => &[15, 30, 60],
            Self::Gif => &[10, 20],
        }
    }
}

/// 保存先。`Other` のほかは、名前だけを持ち、場所は使うときに OS に聞く。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Folder {
    #[default]
    Desktop,
    Movies,
    Downloads,
    Other(PathBuf),
}

/// 項目がないか読めなければ、その項目だけを空の値にする。使えない値は、[`Settings::repaired`] が初めの値に直す。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    #[serde(deserialize_with = "or_empty")]
    pub format: Format,
    /// 形式ごとに覚える。形式を切り替えて戻したときに、選んだ値が残る。
    #[serde(deserialize_with = "or_empty")]
    pub mp4_rate: u32,
    #[serde(deserialize_with = "or_empty")]
    pub gif_rate: u32,
    #[serde(deserialize_with = "or_empty")]
    pub folder: Folder,
    #[serde(deserialize_with = "or_empty")]
    pub shortcut: Shortcut,
}

fn or_empty<'de, D, T>(from: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    Ok(serde_json::from_value(Value::deserialize(from)?).unwrap_or_default())
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: Format::default(),
            mp4_rate: 30,
            gif_rate: 20,
            folder: Folder::default(),
            shortcut: Shortcut::default(),
        }
    }
}

impl Settings {
    #[must_use]
    pub const fn rate(&self) -> u32 {
        match self.format {
            Format::Mp4 => self.mp4_rate,
            Format::Gif => self.gif_rate,
        }
    }

    /// 今の形式のフレームレートを変える。選べない値なら変えずに `false` を返す。
    pub fn set_rate(&mut self, rate: u32) -> bool {
        let can_use = self.format.rates().contains(&rate);
        if can_use {
            match self.format {
                Format::Mp4 => self.mp4_rate = rate,
                Format::Gif => self.gif_rate = rate,
            }
        }
        can_use
    }

    /// ファイルから読んだ、使えない値を初めの値に戻す。
    #[must_use]
    pub fn repaired(mut self) -> Self {
        let first = Self::default();
        if !Format::Mp4.rates().contains(&self.mp4_rate) {
            self.mp4_rate = first.mp4_rate;
        }
        if !Format::Gif.rates().contains(&self.gif_rate) {
            self.gif_rate = first.gif_rate;
        }
        if self.shortcut.check().is_err() {
            self.shortcut = first.shortcut;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_format_keeps_its_own_rate() {
        let mut settings = Settings::default();
        assert!(settings.set_rate(60));
        settings.format = Format::Gif;
        assert!(!settings.set_rate(60));
        assert!(settings.set_rate(10));
        settings.format = Format::Mp4;

        assert_eq!(settings.rate(), 60);
    }

    #[test]
    fn values_that_cannot_be_used_go_back_to_the_first_ones() {
        let mut broken = Settings {
            mp4_rate: 0,
            gif_rate: 1000,
            ..Settings::default()
        };
        broken.shortcut.key = "Escape".into();

        assert_eq!(broken.repaired(), Settings::default());
    }
}
