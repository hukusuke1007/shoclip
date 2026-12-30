//! 範囲のそばに出す知らせの文。

use std::path::{Path, PathBuf};

use objc2_core_graphics::CGImage;
use shoclip_mac::overlay::{Message, Press};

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
        reason: &'a str,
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

const COPIED: &str = "クリップボードに入りました";

/// 文を、出している間だけ持つ。
pub struct Text {
    title: String,
    text: String,
    file: String,
    has_progress: bool,
    buttons: &'static [(&'static str, Press)],
}

impl Notice<'_> {
    pub fn text(&self) -> Text {
        let name = |file: &Path| {
            file.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        let text = |title: &str, text: String, file: String| Text {
            title: title.into(),
            text,
            file,
            has_progress: false,
            buttons: &[],
        };
        match self {
            Self::Converting => Text {
                has_progress: true,
                ..text(
                    "GIF に変換中",
                    "終わるとクリップボードに入ります".into(),
                    String::new(),
                )
            },
            Self::Saved { folder, file, note } => Text {
                // 画像はエージェントがそのまま見られるので、作り直さない。
                buttons: if is_image(file) {
                    &[("Finder で表示", Press::Reveal)]
                } else {
                    &[
                        ("Finder で表示", Press::Reveal),
                        ("エージェント用にコピー", Press::CopyForAgent),
                    ]
                },
                ..text(
                    COPIED,
                    match note {
                        None => format!("「{folder}」に保存しました"),
                        Some(Note::Cut(Cut::Longest { minutes })) => {
                            format!("{minutes}分で止め、「{folder}」に保存しました")
                        }
                        Some(Note::Cut(Cut::Full)) => {
                            "ディスクの空きが少ないので、止めて保存しました".into()
                        }
                        Some(Note::FellBack) => "GIF にできず、MP4 で保存しました".into(),
                    },
                    name(file),
                )
            },
            Self::Unsaved { folder } => Text {
                buttons: &[("別の場所に保存…", Press::SaveElsewhere)],
                ..text(
                    "保存できませんでした",
                    format!("「{folder}」に書き込めません"),
                    "撮ったものは残っています".into(),
                )
            },
            Self::NotRecorded { reason } => {
                text("撮れませんでした", (*reason).into(), String::new())
            }
            Self::Lost => text(
                "見つかりませんでした",
                "撮ったものは、もう残っていません".into(),
                String::new(),
            ),
            Self::Copied { file } => text(COPIED, name(file), String::new()),
            Self::MakingFrames => text(
                "エージェント用にコピー中",
                "動画から、変わった所のコマを選んでいます".into(),
                String::new(),
            ),
            Self::ForAgent { files: [_] } => text(
                COPIED,
                "コマの画像を作れず、動画だけが入りました".into(),
                String::new(),
            ),
            Self::ForAgent { files } => text(
                "エージェントに貼り付けられます",
                format!("動画と、コマの画像 {}枚が入りました", files.len() - 1),
                String::new(),
            ),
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
            Self::Saved { .. } | Self::Copied { .. } | Self::ForAgent { .. } | Self::Lost => {
                Some(6)
            }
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
            file: &self.file,
            progress: self.has_progress.then_some(0.0),
            buttons: self.buttons,
        }
    }
}
