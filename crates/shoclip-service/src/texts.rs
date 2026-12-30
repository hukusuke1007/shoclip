//! 画面に出す文。`locales/<言語>.json` を、設定と許可の窓（React）と一緒に使う。

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::Deserialize;
use shoclip_core::language::Language;
use shoclip_core::settings::Folder;

/// Rust 側で使う文。React だけが使うものは読まない。
#[derive(Debug, Deserialize)]
pub struct Texts {
    /// 保存先の名前
    pub folders: Folders,
    /// メニューバーのメニュー
    pub menu: Menu,
    /// 画面に重ねて出すもの
    pub screen: Screen,
    /// 範囲のそばに出す知らせ
    pub notice: Notice,
    /// 撮れなかった理由
    pub trouble: Trouble,
    /// エージェントに渡す画像
    pub frames: Frames,
    pub settings: Settings,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folders {
    pub desktop: String,
    pub movies: String,
    pub downloads: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Menu {
    pub shoot: String,
    pub record: String,
    pub stop_all: String,
    pub save_unsaved: String,
    pub show_image: String,
    pub show_video: String,
    pub nothing: String,
    pub settings: String,
    pub quit: String,
    pub close: String,
    pub about: String,
    pub hide: String,
    pub hide_others: String,
    pub file: String,
    pub update: String,
    pub check_update: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    pub shoot: String,
    pub record: String,
    pub cancel: String,
    pub stop: String,
    pub carry: String,
    pub drag: String,
    pub save_here: String,
    pub run_here: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub stopped: String,
    pub stopped_full: String,
    pub fell_back: String,
    pub converting: String,
    pub joining: String,
    pub show: String,
    pub trash: String,
    pub not_trashed: String,
    pub play: String,
    pub pause: String,
    pub close: String,
    pub keep: String,
    pub grow: String,
    pub shrink: String,
    pub not_saved: String,
    pub save_elsewhere: String,
    pub lost: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trouble {
    pub no_screen: String,
    pub no_picture: String,
    pub not_written: String,
    pub unsupported: String,
    pub full: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frames {
    pub title: String,
}

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub title: String,
}

impl Texts {
    /// # Panics
    /// 訳のファイルが壊れているとき。テストで、すべての言語を読んで確かめている。
    #[must_use]
    pub fn of(language: Language) -> &'static Self {
        static ALL: [OnceLock<Texts>; Language::ALL.len()] =
            [const { OnceLock::new() }; Language::ALL.len()];
        ALL[language as usize]
            .get_or_init(|| serde_json::from_str(source(language)).expect("訳のファイルを読めない"))
    }

    /// 画面に出す、保存先の名前。選んだフォルダは、ホームを `~` にしたパスで見せる。
    #[must_use]
    pub fn folder(&self, folder: &Folder) -> String {
        match folder {
            Folder::Desktop => self.folders.desktop.clone(),
            Folder::Movies => self.folders.movies.clone(),
            Folder::Downloads => self.folders.downloads.clone(),
            Folder::Other(folder) => {
                let home = std::env::home_dir().unwrap_or_default();
                short(folder, &home).display().to_string()
            }
        }
    }
}

fn short(folder: &Path, home: &Path) -> PathBuf {
    match folder.strip_prefix(home) {
        // ホームが分からないと空になり、どのパスにも当てはまる。
        Ok(rest) if home.is_absolute() => Path::new("~")
            .components()
            .chain(rest.components())
            .collect(),
        _ => folder.into(),
    }
}

/// `text` の `{name}` を、`values` の値に替える。
#[must_use]
pub fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let Some((name, after)) = after.split_once('}') else {
            break;
        };
        filled.push_str(before);
        let value = values.iter().find(|(one, _)| *one == name);
        filled.push_str(value.map_or("", |(_, value)| value));
        rest = after;
    }
    filled + rest
}

const fn source(language: Language) -> &'static str {
    macro_rules! read {
        ($name:literal) => {
            include_str!(concat!("../../../locales/", $name, ".json"))
        };
    }
    match language {
        Language::En => read!("en"),
        Language::Fr => read!("fr"),
        Language::Pt => read!("pt"),
        Language::It => read!("it"),
        Language::Es => read!("es"),
        Language::Ja => read!("ja"),
        Language::Ko => read!("ko"),
        Language::ZhHans => read!("zh-Hans"),
        Language::ZhHant => read!("zh-Hant"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, Value};

    /// 文の名前と、その中の `{…}`。
    fn shape(language: Language) -> Vec<(String, Vec<String>)> {
        let all: Map<String, Value> = serde_json::from_str(source(language)).unwrap();
        let mut shape = Vec::new();
        for (section, texts) in &all {
            for (key, text) in texts.as_object().unwrap() {
                let text = text.as_str().unwrap();
                assert!(!text.is_empty(), "{language:?} {section}.{key}");
                let names = text.split('{').skip(1);
                let mut names: Vec<_> = names
                    .filter_map(|rest| Some(rest.split_once('}')?.0.to_owned()))
                    .collect();
                names.sort();
                shape.push((format!("{section}.{key}"), names));
            }
        }
        shape
    }

    #[test]
    fn every_language_has_the_same_texts() {
        for language in Language::ALL {
            let _ = Texts::of(language);
            assert_eq!(shape(language), shape(Language::En), "{language:?}");
        }
        assert_eq!(Texts::of(Language::ZhHant).menu.close, "關閉");
    }

    #[test]
    fn a_folder_in_the_home_starts_with_a_tilde() {
        let home = Path::new("/Users/me");
        for (folder, shown) in [
            ("/Users/me/Movies/clips", "~/Movies/clips"),
            ("/Users/me", "~"),
            ("/Users/meg/clips", "/Users/meg/clips"),
            ("/Volumes/disk", "/Volumes/disk"),
        ] {
            assert_eq!(short(Path::new(folder), home), Path::new(shown));
        }
        let unknown = Path::new("");
        assert_eq!(short(Path::new("/tmp"), unknown), Path::new("/tmp"));
    }

    #[test]
    fn values_are_put_in_as_they_are() {
        let filled = fill("{a} と {b}。{a}", &[("a", "{b}"), ("b", "2")]);

        assert_eq!(filled, "{b} と 2。{b}");
    }
}
