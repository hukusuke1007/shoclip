//! 画像を撮ったときの音。

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::NSString;

/// macOS のスクリーンショットと同じ音。
const SHUTTER: &str = "/System/Library/Components/CoreAudio.component/Contents/SharedSupport/SystemSounds/system/Screen Capture.aif";

thread_local! {
    /// 鳴り終わる前に手放すと、音が途切れる。
    static SOUND: Option<Retained<NSSound>> = load();
}

/// 鳴らし始めて、終わるのを待たない。音のファイルがなければ、何もしない。
pub fn shutter() {
    SOUND.with(|sound| {
        if let Some(sound) = sound {
            // 続けて撮ったら、初めから鳴らし直す。
            sound.stop();
            sound.play();
        }
    });
}

fn load() -> Option<Retained<NSSound>> {
    let file = NSString::from_str(SHUTTER);
    NSSound::initWithContentsOfFile_byReference(NSSound::alloc(), &file, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_has_the_sound() {
        assert!(load().is_some_and(|sound| sound.duration() > 0.0));
    }
}
