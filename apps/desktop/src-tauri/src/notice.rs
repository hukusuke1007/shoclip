//! 撮った後の知らせの文。写真に載せる札の1行だけにし、いつもどおり撮れたときは何も書かない。

use std::path::PathBuf;

use shoclip_core::shortcut::Shortcut;
use shoclip_core::trouble::Trouble;
use shoclip_service::texts::{Texts, fill};

use crate::os::keys;
use crate::os::overlay::{Film, Message, Mood, Press};
use crate::os::thumbnail::Thumbnail;
use crate::store::is_image;

pub enum Notice<'a> {
    Converting,
    /// 範囲の大きさを変えた録画を、1つにまとめている
    Joining,
    Saved {
        file: &'a PathBuf,
        note: Option<Note>,
    },
    Unsaved {
        file: &'a PathBuf,
    },
    NotRecorded {
        trouble: &'a Trouble,
    },
    /// 別の場所に保存しようとしたら、もうなかった
    Lost,
}

#[derive(Clone, Copy)]
pub enum Note {
    Cut(Cut),
    /// GIF にできなかった
    FellBack,
    /// ゴミ箱に入れられなかった
    NotTrashed,
}

/// 頼まれる前に止めた理由。
#[derive(Clone, Copy)]
pub enum Cut {
    Longest {
        minutes: u64,
    },
    /// ディスクの空きが少ない
    Full,
}

/// 文を、出している間だけ持つ。
pub struct Text {
    title: Option<String>,
    /// ゴミ箱のボタンの案内
    trash: String,
    /// 閉じるボタンの案内
    close: String,
    texts: &'static Texts,
}

impl Notice<'_> {
    /// `key` は、ゴミ箱に入れるショートカット。
    pub fn text(&self, texts: &'static Texts, key: &Shortcut) -> Text {
        let say = &texts.notice;
        let title = match self {
            Self::Converting => Some(say.converting.clone()),
            Self::Joining => Some(say.joining.clone()),
            Self::Saved { note: None, .. } => None,
            Self::Saved {
                note: Some(note), ..
            } => Some(match note {
                Note::Cut(Cut::Longest { minutes }) => {
                    fill(&say.stopped, &[("minutes", &minutes.to_string())])
                }
                Note::Cut(Cut::Full) => say.stopped_full.clone(),
                Note::FellBack => say.fell_back.clone(),
                Note::NotTrashed => say.not_trashed.clone(),
            }),
            Self::Unsaved { .. } => Some(say.not_saved.clone()),
            Self::NotRecorded { trouble } => Some(reason(trouble, texts).into()),
            Self::Lost => Some(say.lost.clone()),
        };
        let is_saved = matches!(self, Self::Saved { .. });
        let close = if is_saved { &say.keep } else { &say.close };
        Text {
            title,
            trash: if keys::CATCHES {
                format!("{} {key}", say.trash)
            } else {
                say.trash.clone()
            },
            close: format!("{close} esc"),
            texts,
        }
    }

    pub fn message<'a>(&'a self, text: &'a Text, thumbnail: Option<&'a Thumbnail>) -> Message<'a> {
        let say = &text.texts.notice;
        let mood = match self {
            Self::Converting | Self::Joining => Mood::Busy,
            Self::Unsaved { .. }
            | Self::NotRecorded { .. }
            | Self::Lost
            | Self::Saved {
                note: Some(Note::NotTrashed),
                ..
            } => Mood::Sad,
            Self::Saved { .. } => Mood::Done,
        };
        let is_saved = matches!(self, Self::Saved { .. });
        let is_video = !matches!(self.files(), [file, ..] if is_image(file));
        let is_gif = matches!(self.files(), [file, ..] if file.extension().is_some_and(|kind| kind == "gif"));
        let button = match self {
            Self::Unsaved { .. } => Some((say.save_elsewhere.as_str(), Press::SaveElsewhere)),
            _ => None,
        };
        Message {
            thumbnail: thumbnail.map(Thumbnail::image),
            film: (is_saved && is_video).then_some(Film {
                // GIF の写真は変換前の動画から作るので、長さを持っている。
                seconds: thumbnail.and_then(Thumbnail::seconds).filter(|_| !is_gif),
                play: &say.play,
                pause: &say.pause,
                grow: &say.grow,
                shrink: &say.shrink,
            }),
            files: self.files(),
            tip: &text.texts.screen.drag,
            title: text.title.as_deref(),
            mood,
            progress: matches!(self, Self::Converting | Self::Joining).then_some(0.0),
            reveal: is_saved.then_some(&say.show),
            trash: is_saved.then_some(&text.trash),
            close: self.can_close().then_some(text.close.as_str()),
            is_saved,
            button,
        }
    }

    /// 写真をドラッグしたときに渡すもの。
    pub fn files(&self) -> &[PathBuf] {
        match self {
            Self::Saved { file, .. } | Self::Unsaved { file } => std::slice::from_ref(*file),
            Self::Converting | Self::Joining | Self::NotRecorded { .. } | Self::Lost => &[],
        }
    }

    /// 処理中のものは、終わるまで閉じない。
    pub const fn can_close(&self) -> bool {
        !matches!(self, Self::Converting | Self::Joining)
    }

    /// 自動で閉じるまでの秒数。`None` なら閉じない。`chosen` は、設定で選んだ秒数。
    pub fn seconds(&self, chosen: Option<u32>) -> Option<u32> {
        /// 読んで、押すまでの時間
        const READING: u32 = 20;
        match self {
            Self::Converting | Self::Joining => None,
            Self::Saved { .. } => chosen,
            // 撮ったものを出しているので、設定に合わせる。閉じても、メニューから保存できる。
            Self::Unsaved { .. } => chosen.map(|seconds| seconds.max(READING)),
            Self::NotRecorded { .. } => Some(READING),
            Self::Lost => Some(6),
        }
    }
}

pub fn reason<'a>(trouble: &'a Trouble, texts: &'a Texts) -> &'a str {
    let why = &texts.trouble;
    match trouble {
        Trouble::NoScreen => &why.no_screen,
        Trouble::NoPicture => &why.no_picture,
        Trouble::NotWritten => &why.not_written,
        Trouble::Unsupported => &why.unsupported,
        Trouble::Full => &why.full,
        Trouble::Os(text) => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capture_stays_as_long_as_the_user_chose() {
        let file = PathBuf::from("ShoClip.png");
        let saved = Notice::Saved {
            file: &file,
            note: None,
        };
        let unsaved = Notice::Unsaved { file: &file };

        assert_eq!(saved.seconds(Some(5)), Some(5));
        // 読む前に消えると、別の場所に保存できることに気づけない。
        assert_eq!(unsaved.seconds(Some(5)), Some(20));
        assert_eq!(unsaved.seconds(Some(60)), Some(60));
        for notice in [saved, unsaved] {
            assert_eq!(notice.seconds(None), None);
            assert!(notice.can_close());
        }
        assert!(!Notice::Converting.can_close());
    }
}
