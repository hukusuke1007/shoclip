//! 重ねて出す画面を、出さずに PNG に描く。撮った後の知らせはガラスが描かれないので、つかめる所だけを
//! 確かめる。見た目は `notices` で見る。
//! `cargo run -p shoclip-mac --example overlay -- <置き場所> <言語>`

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use shoclip_core::geometry::Point;
    use shoclip_core::language::Language;
    use shoclip_mac::overlay::{
        Content, Film, Message, Screen, draw_catch, draw_hud, draw_selection,
    };
    use shoclip_service::texts::Texts;

    let mtm = MainThreadMarker::new().expect("メインスレッドで動かす");
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let folder = std::path::Path::new(&arguments[0]);
    let texts = Texts::of(Language::of(&arguments[1]));
    let (notice, screen) = (&texts.notice, &texts.screen);
    let save = |name: &str, png: Option<Vec<u8>>| {
        std::fs::write(folder.join(name), png.expect("描けない")).expect("書けない");
    };
    let recording = Content::Recording {
        time: "0:07",
        stop: &screen.stop,
        carry: &screen.carry,
    };
    save("bar.png", draw_hud(&recording, mtm));
    save("catch.png", draw_catch(293.0, 190.0, mtm));
    let file = [std::path::PathBuf::from("clip")];
    let video = Message {
        film: Some(Film {
            seconds: Some(12.0),
            play: &notice.play,
            pause: &notice.pause,
        }),
        files: &file,
        reveal: Some(&notice.show),
        trash: Some(&notice.trash),
        ..Message::default()
    };
    check_parts(&Content::Message(video), mtm);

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
