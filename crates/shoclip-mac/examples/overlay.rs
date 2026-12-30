//! 重ねて出す画面を、出さずに PNG に描く。
//! `cargo run -p shoclip-mac --example overlay -- <置き場所> <言語> [動画か画像]`

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use shoclip_core::geometry::Point;
    use shoclip_core::language::Language;
    use shoclip_mac::overlay::{
        Content, Film, Message, Mood, Press, Screen, draw_catch, draw_hud, draw_selection,
        draw_sized,
    };
    use shoclip_mac::thumbnail::Thumbnail;
    use shoclip_service::texts::{Texts, fill};

    let mtm = MainThreadMarker::new().expect("メインスレッドで動かす");
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let folder = std::path::Path::new(&arguments[0]);
    let texts = Texts::of(Language::of(&arguments[1]));
    let (notice, screen) = (&texts.notice, &texts.screen);
    let save = |name: &str, png: Option<Vec<u8>>| {
        std::fs::write(folder.join(name), png.expect("描けない")).expect("書けない");
    };
    let thumbnail = arguments
        .get(2)
        .and_then(|clip| Thumbnail::of(clip.as_ref()));
    let thumbnail = thumbnail.as_ref().map(Thumbnail::image);

    let recording = Content::Recording {
        time: "0:07",
        stop: &screen.stop,
        carry: &screen.carry,
    };
    save("bar.png", draw_hud(&recording, mtm));
    save("catch.png", draw_catch(293.0, 190.0, mtm));
    let file = [std::path::PathBuf::from("clip")];
    let elsewhere = Some((notice.save_elsewhere.as_str(), Press::SaveElsewhere));
    let show = Some(notice.show.as_str());
    let card = |name: &str, title: Option<&str>, message: Message<'_>| {
        let content = Content::Message(Message {
            title,
            tip: &screen.drag,
            ..message
        });
        save(name, draw_hud(&content, mtm));
    };
    let image = || Message {
        thumbnail,
        files: &file,
        reveal: show,
        trash: Some(&notice.trash),
        ..Message::default()
    };
    let video = || Message {
        film: Some(Film {
            seconds: Some(12.0),
            play: &notice.play,
            pause: &notice.pause,
        }),
        ..image()
    };
    card("image.png", None, image());
    card("video.png", None, video());
    check_parts(&Content::Message(video()), mtm);
    let sized = Content::Message(video());
    save("large.png", draw_sized(&sized, 560.0, mtm));
    save("small.png", draw_sized(&sized, 0.0, mtm));
    let title = fill(&notice.stopped, &[("minutes", "10")]);
    card("stopped.png", Some(&title), video());
    let wait = Message {
        mood: Mood::Busy,
        progress: Some(0.62),
        reveal: None,
        trash: None,
        ..image()
    };
    card("wait.png", Some(&notice.converting), wait);
    let fail = Message {
        mood: Mood::Sad,
        button: elsewhere,
        reveal: None,
        trash: None,
        ..image()
    };
    card("fail.png", Some(&notice.not_saved), fail);
    let kept = Message {
        mood: Mood::Sad,
        ..video()
    };
    card("kept.png", Some(&notice.not_trashed), kept);
    let lost = Message {
        mood: Mood::Sad,
        ..Message::default()
    };
    card("lost.png", Some(&texts.trouble.no_picture), lost);

    let area = Screen::pretend(720.0, 450.0);
    let hint = [screen.record.as_str(), &screen.cancel];
    save("before.png", draw_selection(area, &hint, None, mtm));
    let drag = (Point { x: 90.0, y: 80.0 }, Point { x: 560.0, y: 330.0 });
    save("drag.png", draw_selection(area, &[], Some(drag), mtm));
}

/// 札、絵、ハサミの上は写真、カニの体は窓を動かす面、下の左右はボタン。
#[cfg(target_os = "macos")]
fn check_parts(content: &shoclip_mac::overlay::Content<'_>, mtm: objc2::MainThreadMarker) {
    for (x, y, part) in [
        (30.0, 20.0, "ShoClipHandle"),
        (200.0, 60.0, "ShoClipHandle"),
        (80.0, 115.0, "ShoClipHandle"),
        (108.0, 170.0, "ShoClipGrip"),
        (16.0, 166.0, "ShoClipButton"),
        (16.0, 205.0, "ShoClipButton"),
        (200.0, 166.0, "ShoClipButton"),
        (90.0, 205.0, "ShoClipSlider"),
    ] {
        let found = shoclip_mac::overlay::part_at(content, x, y, mtm);
        assert_eq!(found, part, "{x}, {y}");
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
