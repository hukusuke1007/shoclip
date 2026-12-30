//! 範囲のそばに出す知らせの文。

use std::path::Path;

use objc2_core_graphics::CGImage;
use shoclip_mac::overlay::{Message, Press};

pub enum Notice<'a> {
    Converting,
    Saved {
        folder: &'a str,
        file: &'a Path,
        note: Option<Note>,
    },
    Unsaved {
        folder: &'a str,
    },
    NotRecorded {
        reason: &'a str,
    },
    Copied {
        file: &'a Path,
    },
    MakingFrames,
    ForAgent {
        frames: usize,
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
                buttons: &[
                    ("Finder で表示", Press::Reveal),
                    ("エージェント用にコピー", Press::CopyForAgent),
                ],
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
                    "録画は残っています".into(),
                )
            },
            Self::NotRecorded { reason } => {
                text("録画できませんでした", (*reason).into(), String::new())
            }
            Self::Copied { file } => text(COPIED, name(file), String::new()),
            Self::MakingFrames => text(
                "エージェント用にコピー中",
                "動画から、変わった所のコマを選んでいます".into(),
                String::new(),
            ),
            Self::ForAgent { frames: 0 } => text(
                COPIED,
                "コマの画像を作れず、動画だけが入りました".into(),
                String::new(),
            ),
            Self::ForAgent { frames } => text(
                "エージェントに貼り付けられます",
                format!("動画と、コマの画像 {frames}枚が入りました"),
                String::new(),
            ),
        }
    }

    /// 出しておく長さ。`None` なら、次の知らせまで出しておく。
    pub const fn seconds(&self) -> Option<u64> {
        match self {
            Self::Converting | Self::MakingFrames => None,
            // 読んで、押すまでの時間を取る。閉じても、メニューから保存できる。
            Self::Unsaved { .. } | Self::NotRecorded { .. } => Some(20),
            Self::Saved { .. } | Self::Copied { .. } | Self::ForAgent { .. } => Some(6),
        }
    }
}

impl Text {
    pub fn message<'a>(&'a self, thumbnail: Option<&'a CGImage>) -> Message<'a> {
        Message {
            thumbnail,
            title: &self.title,
            text: &self.text,
            file: &self.file,
            progress: self.has_progress.then_some(0.0),
            buttons: self.buttons,
        }
    }
}
