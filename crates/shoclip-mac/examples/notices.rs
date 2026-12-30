//! 知らせを、使っている窓の後ろに出す。ガラスは、画面に出さないと描かれない。
//! `cargo run -p shoclip-mac --example notices -- <言語> <動画か画像> <ディスプレイの順番> <秒数>`

#[cfg(target_os = "macos")]
fn main() {
    use std::path::PathBuf;
    use std::rc::Rc;

    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
    use objc2_foundation::{NSDate, NSRunLoop};
    use shoclip_core::geometry::Rect;
    use shoclip_core::language::Language;
    use shoclip_mac::overlay::{Content, Film, Hud, Message, Mood, Press, Screen, stay_behind};
    use shoclip_mac::thumbnail::Thumbnail;
    use shoclip_service::texts::{Texts, fill};

    let mtm = MainThreadMarker::new().expect("メインスレッドで動かす");
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let texts = Texts::of(Language::of(&arguments[0]));
    let say = &texts.notice;
    let thumbnail = Thumbnail::of(arguments[1].as_ref()).expect("読めない");
    let screens = Screen::all(mtm);
    let screen = &screens[arguments[2].parse::<usize>().expect("順番は数で")];
    let seconds = arguments[3].parse().expect("秒数は数で");

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    stay_behind();
    let files = [PathBuf::from("clip")];
    let image = || Message {
        thumbnail: Some(thumbnail.image()),
        files: &files,
        tip: &texts.screen.drag,
        reveal: Some(&say.show),
        trash: Some(&say.trash),
        ..Message::default()
    };
    let video = || Message {
        film: Some(Film {
            seconds: Some(12.0),
            play: &say.play,
            pause: &say.pause,
        }),
        ..image()
    };
    let bare = |mood, title| Message {
        mood,
        title: Some(title),
        reveal: None,
        trash: None,
        ..image()
    };
    let stopped = fill(&say.stopped, &[("minutes", "10")]);
    let kept = || Message {
        mood: Mood::Sad,
        title: Some(&say.not_trashed),
        ..video()
    };
    let put = |right: f64, row: f64, message: Message<'_>| {
        let region = Rect::new(right, screen.area.y + 20.0 + row * 260.0, 0.0, 0.0);
        let content = Content::Message(message);
        Hud::show(screen, region, None, &[], &content, Rc::new(|_| ()), mtm)
    };
    let shown = [
        put(236.0, 0.0, image()),
        put(476.0, 0.0, video()),
        put(
            716.0,
            0.0,
            Message {
                title: Some(&stopped),
                ..video()
            },
        ),
        put(
            956.0,
            0.0,
            Message {
                progress: Some(0.62),
                ..bare(Mood::Busy, &say.converting)
            },
        ),
        put(
            1286.0,
            0.0,
            Message {
                button: Some((&say.save_elsewhere, Press::SaveElsewhere)),
                ..bare(Mood::Sad, &say.not_saved)
            },
        ),
        put(236.0, 1.0, kept()),
        put(476.0, 1.0, video()),
        put(956.0, 1.0, video()),
        put(
            1484.0,
            1.0,
            Message {
                thumbnail: None,
                files: &[],
                ..bare(Mood::Sad, &texts.trouble.no_picture)
            },
        ),
    ];
    shown[6].zoom(-1.0);
    shown[7].zoom(1.0);
    let until = NSDate::dateWithTimeIntervalSinceNow(seconds);
    NSRunLoop::currentRunLoop().runUntilDate(&until);
}

#[cfg(not(target_os = "macos"))]
fn main() {}
