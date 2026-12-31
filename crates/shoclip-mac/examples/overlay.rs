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
    let cancel = Content::Cancel {
        title: &screen.cancel_button,
        tip: &screen.cancel_recording,
    };
    save("cancel.png", draw_hud(&cancel, mtm));
    for (x, y) in [(3.0, 20.0), (20.0, 20.0), (40.0, 4.0), (60.0, 36.0)] {
        assert_eq!(
            shoclip_mac::overlay::part_at(&cancel, x, y, mtm),
            "ShoClipButton"
        );
    }
    save("catch.png", draw_catch(293.0, 190.0, mtm));
    let file = [std::path::PathBuf::from("clip")];
    let video = Message {
        film: Some(Film {
            seconds: Some(12.0),
            play: &notice.play,
            pause: &notice.pause,
            grow: &notice.grow,
            shrink: &notice.shrink,
        }),
        files: &file,
        reveal: Some(&notice.show),
        trash: Some(&notice.trash),
        close: Some(&notice.keep),
        is_saved: true,
        ..Message::default()
    };
    check_parts(&Content::Message(video), mtm);

    let area = Screen::pretend(720.0, 450.0);
    let hint = [screen.record.as_str(), &screen.cancel];
    save("before.png", draw_selection(area, &hint, None, mtm));
    let drag = (Point { x: 90.0, y: 80.0 }, Point { x: 560.0, y: 330.0 });
    save("drag.png", draw_selection(area, &[], Some(drag), mtm));
}

/// 札、絵、ハサミの上は写真、カニの体は窓を動かす面、右上と下の左右はボタン。カーソルも、つかめる所に合わせる。
#[cfg(target_os = "macos")]
fn check_parts(content: &shoclip_mac::overlay::Content<'_>, mtm: objc2::MainThreadMarker) {
    use objc2::rc::Retained;
    use objc2_app_kit::{
        NSCursor, NSCursorFrameResizeDirections, NSCursorFrameResizePosition as At,
    };
    use shoclip_mac::overlay::{cursor_at, part_at};

    let resize = |at| {
        let ways = NSCursorFrameResizeDirections::All;
        Some(NSCursor::frameResizeCursorFromPosition_inDirections(
            at, ways,
        ))
    };
    let hand = || Some(NSCursor::openHandCursor());
    let finger = || Some(NSCursor::pointingHandCursor());
    let look = |cursor: Option<Retained<NSCursor>>| {
        cursor.map(|one| (one.hotSpot(), one.image().TIFFRepresentation()))
    };
    let (photo, grip, button) = ("ShoClipHandle", "ShoClipGrip", "ShoClipButton");
    for (x, y, part, cursor) in [
        (30.0, 62.0, photo, hand()),
        (150.0, 92.0, photo, hand()),
        (80.0, 147.0, photo, hand()),
        (108.0, 166.0, photo, hand()),
        (4.0, 40.0, photo, resize(At::TopLeft)),
        (108.0, 38.0, photo, resize(At::Top)),
        (212.0, 102.0, photo, resize(At::Right)),
        (4.0, 102.0, photo, resize(At::Left)),
        (212.0, 166.0, photo, resize(At::BottomRight)),
        (194.0, 57.0, photo, hand()),
        (202.0, 14.0, button, finger()),
        (108.0, 14.0, grip, None),
        (108.0, 202.0, grip, hand()),
        (50.0, 197.0, grip, None),
        (16.0, 198.0, button, finger()),
        (200.0, 198.0, button, finger()),
        (16.0, 240.0, button, finger()),
        (200.0, 240.0, button, finger()),
        (80.0, 240.0, "ShoClipSlider", finger()),
        (150.0, 240.0, grip, hand()),
    ] {
        assert_eq!(part_at(content, x, y, mtm), part, "{x}, {y}");
        let found = look(cursor_at(content, x, y, mtm));
        assert!(found == look(cursor), "{x}, {y} のカーソル");
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
