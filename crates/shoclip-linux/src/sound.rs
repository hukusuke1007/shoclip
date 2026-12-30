//! 撮ったときの音。

use std::cell::RefCell;
use std::path::Path;

use gstreamer::prelude::*;
use gstreamer::{Element, ElementFactory, State};

use crate::source::ready;

/// 多くのデスクトップに入っている音の置き場所。
const FOLDER: &str = "/usr/share/sounds/freedesktop/stereo";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// 画像を保存した
    Shutter,
    /// 録画が始まった
    Start,
    /// 動画を保存した
    End,
}

thread_local! {
    /// 鳴り終わる前に手放すと、音が途切れる。
    static PLAYER: RefCell<Option<Element>> = const { RefCell::new(None) };
}

impl Sound {
    /// 鳴らし始めて、終わるのを待たない。音のファイルがなければ、何もしない。
    pub fn play(self) {
        let file = Path::new(FOLDER).join(self.name());
        if ready().is_err() || !file.exists() {
            return;
        }
        PLAYER.with_borrow_mut(|player| {
            if player.is_none() {
                *player = ElementFactory::make("playbin").build().ok();
            }
            if let Some(player) = player {
                // 続けて撮ったら、初めから鳴らし直す。
                let _ = player.set_state(State::Null);
                player.set_property("uri", format!("file://{}", file.display()));
                let _ = player.set_state(State::Playing);
            }
        });
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Shutter => "camera-shutter.oga",
            Self::Start => "device-added.oga",
            Self::End => "complete.oga",
        }
    }
}
