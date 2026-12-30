//! 撮ったときの音。

use std::path::Path;

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::NSString;

/// macOS が持っている音の置き場所。
const FOLDER: &str =
    "/System/Library/Components/CoreAudio.component/Contents/SharedSupport/SystemSounds/system";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// 画像を保存した。macOS のスクリーンショットと同じ音
    Shutter,
    /// 録画が始まった
    Start,
    /// 動画を保存した
    End,
}

type Loaded = Option<Retained<NSSound>>;

thread_local! {
    /// 鳴り終わる前に手放すと、音が途切れる。
    static SOUNDS: [Loaded; 3] = [Sound::Shutter, Sound::Start, Sound::End].map(Sound::load);
}

impl Sound {
    /// 鳴らし始めて、終わるのを待たない。音のファイルがなければ、何もしない。
    pub fn play(self) {
        SOUNDS.with(|sounds| {
            if let Some(sound) = &sounds[self as usize] {
                // 続けて撮ったら、初めから鳴らし直す。
                sound.stop();
                sound.play();
            }
        });
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Shutter => "Screen Capture.aif",
            Self::Start => "begin_record.caf",
            Self::End => "end_record.caf",
        }
    }

    fn load(self) -> Loaded {
        let file = Path::new(FOLDER).join(self.name());
        let file = NSString::from_str(file.to_str()?);
        NSSound::initWithContentsOfFile_byReference(NSSound::alloc(), &file, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_has_the_sounds() {
        for sound in [Sound::Shutter, Sound::Start, Sound::End] {
            assert!(
                sound.load().is_some_and(|loaded| loaded.duration() > 0.0),
                "{sound:?}"
            );
        }
    }
}
