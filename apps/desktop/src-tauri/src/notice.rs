//! 撮った後の知らせの文。写真に載せる札の1行だけにする。

use std::path::PathBuf;

use shoclip_core::attach::Place;
use shoclip_core::trouble::Trouble;
use shoclip_mac::overlay::{Message, Mood, Press};
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_service::texts::{Texts, fill};

use crate::store::is_image;

pub enum Notice<'a> {
    Converting,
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
    Copied {
        file: &'a PathBuf,
    },
    MakingFrames,
    /// 動画と、コマの画像
    ForAgent {
        files: &'a [PathBuf],
    },
    /// 使っているアプリの入力欄に貼った
    Attached {
        place: Place,
        files: &'a [PathBuf],
    },
}

#[derive(Clone, Copy)]
pub enum Note {
    Cut(Cut),
    /// GIF にできなかった
    FellBack,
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
    title: String,
    length: Option<String>,
    texts: &'static Texts,
}

impl Notice<'_> {
    pub fn text(&self, thumbnail: Option<&Thumbnail>, texts: &'static Texts) -> Text {
        let say = &texts.notice;
        let title = match self {
            Self::Converting => say.converting.clone(),
            Self::Saved { note: None, .. } | Self::Copied { .. } => say.copied.clone(),
            Self::Saved {
                note: Some(note), ..
            } => match note {
                Note::Cut(Cut::Longest { minutes }) => {
                    fill(&say.stopped, &[("minutes", &minutes.to_string())])
                }
                Note::Cut(Cut::Full) => say.stopped_full.clone(),
                Note::FellBack => say.fell_back.clone(),
            },
            Self::Unsaved { .. } => say.not_saved.clone(),
            Self::NotRecorded { trouble } => reason(trouble, texts).into(),
            Self::Lost => say.lost.clone(),
            Self::MakingFrames => say.making_frames.clone(),
            Self::ForAgent { files: [_] } => say.only_video.clone(),
            Self::ForAgent { .. } => say.copied_for_agent.clone(),
            Self::Attached { place, .. } => fill(&say.attached, &[("app", place.name())]),
        };
        let seconds = thumbnail.and_then(Thumbnail::seconds);
        Text {
            title,
            length: seconds.map(clock),
            texts,
        }
    }

    pub fn message<'a>(&'a self, text: &'a Text, thumbnail: Option<&'a Thumbnail>) -> Message<'a> {
        let say = &text.texts.notice;
        let mood = match self {
            Self::Converting | Self::MakingFrames => Mood::Busy,
            Self::Unsaved { .. } | Self::NotRecorded { .. } | Self::Lost => Mood::Sad,
            Self::Saved { .. }
            | Self::Copied { .. }
            | Self::ForAgent { .. }
            | Self::Attached { .. } => Mood::Done,
        };
        let is_video = !matches!(self.files(), [file, ..] if is_image(file));
        let button = match self {
            // 画像はエージェントがそのまま見られるので、作り直さない。
            Self::Saved { .. } | Self::Copied { .. } if is_video => {
                Some((say.for_agent.as_str(), Press::CopyForAgent))
            }
            Self::Unsaved { .. } => Some((say.save_elsewhere.as_str(), Press::SaveElsewhere)),
            _ => None,
        };
        Message {
            thumbnail: thumbnail.map(Thumbnail::image),
            length: text.length.as_deref().filter(|_| mood == Mood::Done),
            files: self.files(),
            tip: &text.texts.screen.drag,
            title: &text.title,
            mood,
            progress: matches!(self, Self::Converting).then_some(0.0),
            reveal: (mood == Mood::Done).then_some(&say.show),
            button,
            room: if is_video { &say.for_agent } else { "" },
        }
    }

    /// 写真をドラッグしたときに渡すもの。
    fn files(&self) -> &[PathBuf] {
        match self {
            Self::Saved { file, .. } | Self::Copied { file } | Self::Unsaved { file } => {
                std::slice::from_ref(*file)
            }
            Self::ForAgent { files } | Self::Attached { files, .. } => files,
            Self::Converting | Self::NotRecorded { .. } | Self::Lost | Self::MakingFrames => &[],
        }
    }

    /// 出しておく長さ。`None` なら、次の知らせまで出しておく。
    pub const fn seconds(&self) -> Option<u64> {
        match self {
            Self::Converting | Self::MakingFrames => None,
            // 読んで、押すまでの時間を取る。閉じても、メニューから保存できる。
            Self::Unsaved { .. } | Self::NotRecorded { .. } => Some(20),
            // 渡す先のアプリを探して、つかむまでの時間を取る。
            Self::Saved { .. }
            | Self::Copied { .. }
            | Self::ForAgent { .. }
            | Self::Attached { .. } => Some(10),
            Self::Lost => Some(6),
        }
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn clock(seconds: f64) -> String {
    let seconds = seconds.round().max(1.0) as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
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
