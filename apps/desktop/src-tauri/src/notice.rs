//! 撮った後の知らせの文。写真に載せる札の1行だけにし、いつもどおり撮れたときは何も書かない。

use std::path::PathBuf;

use shoclip_core::trouble::Trouble;
use shoclip_mac::overlay::{Film, Message, Mood, Press};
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
    MakingFrames,
    /// 動画と、コマの画像
    ForAgent {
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
    title: Option<String>,
    texts: &'static Texts,
}

impl Notice<'_> {
    pub fn text(&self, texts: &'static Texts) -> Text {
        let say = &texts.notice;
        let title = match self {
            Self::Converting => Some(say.converting.clone()),
            Self::Saved { note: None, .. } => None,
            Self::Saved {
                note: Some(note), ..
            } => Some(match note {
                Note::Cut(Cut::Longest { minutes }) => {
                    fill(&say.stopped, &[("minutes", &minutes.to_string())])
                }
                Note::Cut(Cut::Full) => say.stopped_full.clone(),
                Note::FellBack => say.fell_back.clone(),
            }),
            Self::Unsaved { .. } => Some(say.not_saved.clone()),
            Self::NotRecorded { trouble } => Some(reason(trouble, texts).into()),
            Self::Lost => Some(say.lost.clone()),
            Self::MakingFrames => Some(say.making_frames.clone()),
            Self::ForAgent { files: [_] } => Some(say.only_video.clone()),
            Self::ForAgent { .. } => Some(say.copied_for_agent.clone()),
        };
        Text { title, texts }
    }

    pub fn message<'a>(&'a self, text: &'a Text, thumbnail: Option<&'a Thumbnail>) -> Message<'a> {
        let say = &text.texts.notice;
        let mood = match self {
            Self::Converting | Self::MakingFrames => Mood::Busy,
            Self::Unsaved { .. } | Self::NotRecorded { .. } | Self::Lost => Mood::Sad,
            Self::Saved { .. } | Self::ForAgent { .. } => Mood::Done,
        };
        let is_video = !matches!(self.files(), [file, ..] if is_image(file));
        let is_gif = matches!(self.files(), [file, ..] if file.extension().is_some_and(|kind| kind == "gif"));
        let button = match self {
            Self::Unsaved { .. } => Some((say.save_elsewhere.as_str(), Press::SaveElsewhere)),
            _ => None,
        };
        Message {
            thumbnail: thumbnail.map(Thumbnail::image),
            film: (mood == Mood::Done && is_video).then_some(Film {
                // GIF の写真は変換前の動画から作るので、長さを持っている。
                seconds: thumbnail.and_then(Thumbnail::seconds).filter(|_| !is_gif),
                play: &say.play,
                pause: &say.pause,
            }),
            files: self.files(),
            tip: &text.texts.screen.drag,
            title: text.title.as_deref(),
            mood,
            progress: matches!(self, Self::Converting).then_some(0.0),
            reveal: (mood == Mood::Done).then_some(&say.show),
            button,
        }
    }

    /// 写真をドラッグしたときに渡すもの。
    pub fn files(&self) -> &[PathBuf] {
        match self {
            Self::Saved { file, .. } | Self::Unsaved { file } => std::slice::from_ref(*file),
            Self::ForAgent { files } => files,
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
            Self::Saved { .. } | Self::ForAgent { .. } => Some(10),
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
