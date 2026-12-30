//! 重ねて出す画面を、出さずに PNG に描く。
//! `cargo run -p shoclip-mac --example overlay -- <置き場所> <言語> [動画]`

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use shoclip_core::geometry::Point;
    use shoclip_core::language::Language;
    use shoclip_mac::overlay::{Content, Message, Press, Screen, draw_hud, draw_selection};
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
        .and_then(|clip| shoclip_mac::thumbnail::frame_at(clip.as_ref(), 0.0, Some(224.0)));
    let thumbnail = thumbnail.as_deref();

    let recording = Content::Recording {
        time: "0:07",
        shortcut: "⇧⌘7",
        stop: &screen.stop,
        carry: &screen.carry,
    };
    save("bar.png", draw_hud(&recording, mtm));
    let desktop = [
        ("folder", texts.folders.desktop.as_str()),
        ("minutes", "10"),
    ];
    let show = (notice.show.as_str(), Press::Reveal);
    let done = |text: &str| {
        let message = Message {
            thumbnail,
            title: &notice.copied,
            text,
            more: &screen.drag,
            buttons: &[show, (&notice.copy_for_agent, Press::CopyForAgent)],
            ..Message::default()
        };
        draw_hud(&Content::Message(message), mtm)
    };
    save("done.png", done(&fill(&notice.saved, &desktop)));
    save("stopped.png", done(&fill(&notice.stopped, &desktop)));
    let gif = Message {
        thumbnail,
        title: &notice.converting,
        text: &notice.converting_text,
        progress: Some(0.62),
        ..Message::default()
    };
    save("gif.png", draw_hud(&Content::Message(gif), mtm));
    let failed = Message {
        thumbnail,
        title: &notice.not_saved,
        text: &fill(&notice.not_saved_text, &desktop),
        more: &notice.kept,
        buttons: &[(&notice.save_elsewhere, Press::SaveElsewhere)],
        ..Message::default()
    };
    save("failed.png", draw_hud(&Content::Message(failed), mtm));

    let area = Screen::pretend(720.0, 450.0);
    let hint = [screen.record.as_str(), &screen.cancel];
    save("before.png", draw_selection(area, &hint, None, mtm));
    let drag = (Point { x: 90.0, y: 80.0 }, Point { x: 560.0, y: 330.0 });
    save("drag.png", draw_selection(area, &[], Some(drag), mtm));
}

#[cfg(not(target_os = "macos"))]
fn main() {}
