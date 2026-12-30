//! 範囲のそばに出す知らせの文。

use std::path::{Path, PathBuf};

use objc2_core_graphics::CGImage;
use shoclip_core::trouble::Trouble;
use shoclip_mac::overlay::{Message, Press};
use shoclip_service::texts::{Texts, fill};

use crate::store::is_image;

pub enum Notice<'a> {
    Converting,
    Saved {
        folder: &'a str,
        file: &'a PathBuf,
        note: Option<Note>,
    },
    Unsaved {
        folder: &'a str,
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
    text: String,
    more: String,
    has_progress: bool,
    buttons: Vec<(&'static str, Press)>,
    tip: &'static str,
}

impl Notice<'_> {
    pub fn text(&self, texts: &'static Texts) -> Text {
        let name = |file: &Path| {
            file.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        let say = &texts.notice;
        let text = |title: &str, text: String, more: String| Text {
            title: title.into(),
            text,
            more,
            has_progress: false,
            buttons: Vec::new(),
            tip: &texts.screen.drag,
        };
        let plain = |title: &str, body: &str| text(title, body.into(), String::new());
        // 縮小画像をつかめることは、見ただけでは分からない。
        let can_drag =
            |title: &str, body: &str| text(title, body.into(), texts.screen.drag.clone());
        match self {
            Self::Converting => Text {
                has_progress: true,
                ..plain(&say.converting, &say.converting_text)
            },
            Self::Saved { folder, file, note } => {
                let mut buttons = vec![(say.show.as_str(), Press::Reveal)];
                // 画像はエージェントがそのまま見られるので、作り直さない。
                if !is_image(file) {
                    buttons.push((&say.copy_for_agent, Press::CopyForAgent));
                }
                let how = match note {
                    None => fill(&say.saved, &[("folder", folder)]),
                    Some(Note::Cut(Cut::Longest { minutes })) => {
                        let minutes = minutes.to_string();
                        fill(&say.stopped, &[("folder", folder), ("minutes", &minutes)])
                    }
                    Some(Note::Cut(Cut::Full)) => say.stopped_full.clone(),
                    Some(Note::FellBack) => say.fell_back.clone(),
                };
                Text {
                    buttons,
                    ..can_drag(&say.copied, &how)
                }
            }
            Self::Unsaved { folder } => Text {
                buttons: vec![(&say.save_elsewhere, Press::SaveElsewhere)],
                ..text(
                    &say.not_saved,
                    fill(&say.not_saved_text, &[("folder", folder)]),
                    say.kept.clone(),
                )
            },
            Self::NotRecorded { trouble } => plain(&say.not_taken, reason(trouble, texts)),
            Self::Lost => plain(&say.lost, &say.lost_text),
            Self::Copied { file } => can_drag(&say.copied, &name(file)),
            Self::MakingFrames => plain(&say.making_frames, &say.making_frames_text),
            Self::ForAgent { files: [_] } => can_drag(&say.copied, &say.only_video),
            Self::ForAgent { files } => {
                let count = (files.len() - 1).to_string();
                can_drag(
                    &say.for_agent,
                    &fill(&say.for_agent_text, &[("count", &count)]),
                )
            }
        }
    }

    /// 縮小画像をドラッグしたときに渡すもの。
    pub fn files(&self) -> &[PathBuf] {
        match self {
            Self::Saved { file, .. } | Self::Copied { file } => std::slice::from_ref(*file),
            Self::ForAgent { files } => files,
            Self::Converting
            | Self::Unsaved { .. }
            | Self::NotRecorded { .. }
            | Self::Lost
            | Self::MakingFrames => &[],
        }
    }

    /// 出しておく長さ。`None` なら、次の知らせまで出しておく。
    pub const fn seconds(&self) -> Option<u64> {
        match self {
            Self::Converting | Self::MakingFrames => None,
            // 読んで、押すまでの時間を取る。閉じても、メニューから保存できる。
            Self::Unsaved { .. } | Self::NotRecorded { .. } => Some(20),
            // 渡す先のアプリを探して、つかむまでの時間を取る。
            Self::Saved { .. } | Self::Copied { .. } | Self::ForAgent { .. } => Some(10),
            Self::Lost => Some(6),
        }
    }
}

impl Text {
    pub fn message<'a>(
        &'a self,
        thumbnail: Option<&'a CGImage>,
        files: &'a [PathBuf],
    ) -> Message<'a> {
        Message {
            thumbnail,
            files,
            title: &self.title,
            text: &self.text,
            more: &self.more,
            progress: self.has_progress.then_some(0.0),
            buttons: &self.buttons,
            tip: self.tip,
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
