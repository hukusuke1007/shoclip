//! 設定。

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::language::Language;
use crate::session::Kind;
use crate::shortcut::{Purpose, Shortcut};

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

    /// 選べる長さの上限（分）。`None` は制限なし。長い GIF は何 GB にもなるので、制限なしを選べない。
    #[must_use]
    pub const fn lengths(self) -> &'static [Option<u32>] {
        match self {
            Self::Mp4 => &[Some(1), Some(5), Some(10), Some(30), Some(60), None],
            Self::Gif => &[Some(1), Some(3), Some(5), Some(10)],
        }
    }
}

/// 画像の形式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageFormat {
    #[default]
    Png,
    Jpeg,
}

impl ImageFormat {
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }

    /// 撮った画像の形式。画像でなければ `None`。
    #[must_use]
    pub fn of(file: &Path) -> Option<Self> {
        let extension = file.extension()?;
        [Self::Png, Self::Jpeg]
            .into_iter()
            .find(|format| extension == format.extension())
    }
}

/// 画面の明るさ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Appearance {
    Light,
    Dark,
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
    /// 長さの上限（分）。`None` は制限なし
    #[serde(deserialize_with = "or_empty")]
    pub mp4_minutes: Option<u32>,
    #[serde(deserialize_with = "or_empty")]
    pub gif_minutes: Option<u32>,
    #[serde(deserialize_with = "or_empty")]
    pub image_format: ImageFormat,
    #[serde(deserialize_with = "or_empty")]
    folder: Folder,
    /// 画像の保存先。前の版は動画と分けていなかったので、`None` なら動画と同じにする
    #[serde(deserialize_with = "or_empty")]
    image_folder: Option<Folder>,
    /// 録画のショートカット
    #[serde(deserialize_with = "or_empty")]
    pub shortcut: Shortcut,
    /// スクリーンショットのショートカット
    #[serde(deserialize_with = "or_empty")]
    pub image_shortcut: Shortcut,
    /// 撮った後の知らせのものを、ゴミ箱に入れるショートカット
    #[serde(deserialize_with = "or_empty")]
    pub trash_shortcut: Shortcut,
    /// 画像を保存したら、音を鳴らすか
    #[serde(deserialize_with = "or_empty")]
    pub plays_sound: bool,
    /// 録画を始めたときと、動画を保存したときに、音を鳴らすか
    #[serde(deserialize_with = "or_empty")]
    pub plays_video_sound: bool,
    /// 保存した知らせを、自動で閉じるまでの秒数。`None` なら閉じない
    #[serde(deserialize_with = "or_empty")]
    pub closes_after: Option<u32>,
    /// 画面の言語。`None` なら OS に合わせる
    #[serde(deserialize_with = "or_empty")]
    pub language: Option<Language>,
    /// 画面の明るさ。`None` なら OS に合わせる
    #[serde(deserialize_with = "or_empty")]
    pub appearance: Option<Appearance>,
    /// ログイン時に開くことを、初めの値として一度登録したか。今の値は macOS が持つ
    #[serde(deserialize_with = "or_empty")]
    pub has_set_login: bool,
    /// 新しい版を自動で調べるか
    #[serde(deserialize_with = "or_empty")]
    pub check_updates: bool,
    /// エージェントが MCP で撮ることを許すか
    #[serde(deserialize_with = "or_empty")]
    pub allows_agents: bool,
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
            mp4_minutes: None,
            gif_minutes: Some(1),
            image_format: ImageFormat::default(),
            folder: Folder::default(),
            image_folder: None,
            shortcut: Shortcut::video(),
            image_shortcut: Shortcut::image(),
            trash_shortcut: Shortcut::trash(),
            plays_sound: true,
            plays_video_sound: true,
            closes_after: Some(10),
            language: None,
            appearance: None,
            has_set_login: false,
            check_updates: true,
            allows_agents: true,
        }
    }
}

impl Settings {
    /// 選べる、自動で閉じるまでの秒数。
    pub const CLOSINGS: &[Option<u32>] = &[Some(5), Some(10), Some(20), Some(30), Some(60), None];

    #[must_use]
    pub const fn rate(&self) -> u32 {
        match self.format {
            Format::Mp4 => self.mp4_rate,
            Format::Gif => self.gif_rate,
        }
    }

    #[must_use]
    pub const fn minutes(&self) -> Option<u32> {
        match self.format {
            Format::Mp4 => self.mp4_minutes,
            Format::Gif => self.gif_minutes,
        }
    }

    #[must_use]
    pub fn folder(&self, kind: Kind) -> &Folder {
        match kind {
            Kind::Video => &self.folder,
            Kind::Image => self.image_folder.as_ref().unwrap_or(&self.folder),
        }
    }

    /// もう片方の保存先は変えない。
    pub fn set_folder(&mut self, kind: Kind, folder: Folder) {
        match kind {
            Kind::Video => {
                let before = std::mem::replace(&mut self.folder, folder);
                self.image_folder.get_or_insert(before);
            }
            Kind::Image => self.image_folder = Some(folder),
        }
    }

    #[must_use]
    pub const fn shortcut(&self, purpose: Purpose) -> &Shortcut {
        match purpose {
            Purpose::Video => &self.shortcut,
            Purpose::Image => &self.image_shortcut,
            Purpose::Trash => &self.trash_shortcut,
        }
    }

    pub const fn shortcut_mut(&mut self, purpose: Purpose) -> &mut Shortcut {
        match purpose {
            Purpose::Video => &mut self.shortcut,
            Purpose::Image => &mut self.image_shortcut,
            Purpose::Trash => &mut self.trash_shortcut,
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

    /// 今の形式の長さの上限を変える。選べない値なら変えずに `false` を返す。
    pub fn set_minutes(&mut self, minutes: Option<u32>) -> bool {
        let can_use = self.format.lengths().contains(&minutes);
        if can_use {
            match self.format {
                Format::Mp4 => self.mp4_minutes = minutes,
                Format::Gif => self.gif_minutes = minutes,
            }
        }
        can_use
    }

    /// 自動で閉じるまでの秒数を変える。選べない値なら変えずに `false` を返す。
    pub fn set_closing(&mut self, seconds: Option<u32>) -> bool {
        let can_use = Self::CLOSINGS.contains(&seconds);
        if can_use {
            self.closes_after = seconds;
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
        if !Format::Mp4.lengths().contains(&self.mp4_minutes) {
            self.mp4_minutes = first.mp4_minutes;
        }
        if !Format::Gif.lengths().contains(&self.gif_minutes) {
            self.gif_minutes = first.gif_minutes;
        }
        if !Self::CLOSINGS.contains(&self.closes_after) {
            self.closes_after = first.closes_after;
        }
        if self.shortcut.check().is_err() {
            self.shortcut = first.shortcut;
        }
        // 前の版で、録画に今の画像の初めのキーを使っていることがある。
        let can_use = |one: &Shortcut| one.check().is_ok() && *one != self.shortcut;
        if !can_use(&self.image_shortcut) {
            let choices = [Shortcut::image(), Shortcut::video()];
            self.image_shortcut = choices.into_iter().find(can_use).unwrap_or_default();
        }
        let can_use = |one: &Shortcut| {
            one.check().is_ok() && ![&self.shortcut, &self.image_shortcut].contains(&one)
        };
        if !can_use(&self.trash_shortcut) {
            let choices = [Shortcut::trash(), Shortcut::image(), Shortcut::video()];
            self.trash_shortcut = choices.into_iter().find(can_use).unwrap_or_default();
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
    fn only_an_mp4_can_go_on_without_a_limit() {
        let mut settings = Settings::default();
        assert_eq!(settings.minutes(), None);
        assert!(settings.set_minutes(Some(30)));
        settings.format = Format::Gif;
        assert_eq!(settings.minutes(), Some(1));
        assert!(!settings.set_minutes(None));
        assert!(settings.set_minutes(Some(3)));
        settings.format = Format::Mp4;

        assert_eq!(settings.minutes(), Some(30));
    }

    /// 前の版の設定には、画像の保存先がない。
    #[test]
    fn each_kind_keeps_its_own_folder() {
        let mut settings: Settings = serde_json::from_str(r#"{"folder":"downloads"}"#).unwrap();
        assert_eq!(settings.folder(Kind::Image), &Folder::Downloads);
        settings.set_folder(Kind::Video, Folder::Movies);
        assert_eq!(settings.folder(Kind::Image), &Folder::Downloads);
        settings.set_folder(Kind::Image, Folder::Desktop);

        assert_eq!(settings.folder(Kind::Video), &Folder::Movies);
        assert_eq!(settings.folder(Kind::Image), &Folder::Desktop);
    }

    #[test]
    fn values_that_cannot_be_used_go_back_to_the_first_ones() {
        let mut broken = Settings {
            mp4_rate: 0,
            gif_rate: 1000,
            mp4_minutes: Some(0),
            gif_minutes: None,
            closes_after: Some(0),
            ..Settings::default()
        };
        broken.shortcut.key = "Escape".into();
        broken.image_shortcut.key = String::new();

        assert_eq!(broken.repaired(), Settings::default());
    }

    #[test]
    fn an_image_is_told_from_a_clip_by_its_name() {
        let format = |name: &str| ImageFormat::of(Path::new(name));

        assert_eq!(format("ShoClip.png"), Some(ImageFormat::Png));
        assert_eq!(format("ShoClip.jpg"), Some(ImageFormat::Jpeg));
        assert_eq!(format("ShoClip.mp4"), None);
        assert_eq!(format("ShoClip.gif"), None);
    }

    #[test]
    fn the_shortcuts_are_never_the_same() {
        let settings = Settings {
            shortcut: Shortcut::image(),
            ..Settings::default()
        };
        assert_eq!(settings.repaired().image_shortcut, Shortcut::video());

        let settings = Settings {
            image_shortcut: Shortcut::trash(),
            ..Settings::default()
        };
        assert_eq!(settings.repaired().trash_shortcut, Shortcut::image());
    }
}
