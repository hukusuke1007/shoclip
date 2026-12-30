//! 重ねて出す画面を、出さずに PNG に描く。`cargo run -p shoclip-mac --example overlay -- <置き場所> [動画]`

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadMarker;
    use shoclip_core::geometry::Point;
    use shoclip_mac::overlay::{Content, Message, Press, Screen, draw_hud, draw_selection};

    let mtm = MainThreadMarker::new().expect("メインスレッドで動かす");
    let arguments: Vec<_> = std::env::args()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect();
    let save = |name: &str, png: Option<Vec<u8>>| {
        std::fs::write(arguments[0].join(name), png.expect("描けない")).expect("書けない");
    };
    let thumbnail = arguments
        .get(1)
        .and_then(|clip| shoclip_mac::thumbnail::frame_at(clip, 0.0, Some(224.0)));
    let thumbnail = thumbnail.as_deref();
    let file = "ShoClip 2026-01-02 14.32.08.mp4";

    save(
        "bar.png",
        draw_hud(
            &Content::Recording {
                time: "0:07",
                shortcut: "⇧⌘6",
            },
            mtm,
        ),
    );
    let messages = [
        (
            "done.png",
            Message {
                thumbnail,
                title: "クリップボードに入りました",
                text: "「デスクトップ」に保存しました",
                file,
                buttons: &[
                    ("Finder で表示", Press::Reveal),
                    ("エージェント用にコピー", Press::CopyForAgent),
                ],
                ..Message::default()
            },
        ),
        (
            "gif.png",
            Message {
                thumbnail,
                title: "GIF に変換中",
                text: "終わるとクリップボードに入ります",
                progress: Some(0.62),
                ..Message::default()
            },
        ),
        (
            "failed.png",
            Message {
                thumbnail,
                title: "保存できませんでした",
                text: "「デスクトップ」に書き込めません",
                file: "録画は残っています",
                buttons: &[("別の場所に保存…", Press::SaveElsewhere)],
                ..Message::default()
            },
        ),
    ];
    for (name, message) in messages {
        save(name, draw_hud(&Content::Message(message), mtm));
    }
    let screen = Screen::pretend(720.0, 450.0);
    save(
        "before.png",
        draw_selection(screen, "ドラッグして離すと、録画が始まる", None, mtm),
    );
    let drag = (Point { x: 90.0, y: 80.0 }, Point { x: 560.0, y: 330.0 });
    save("drag.png", draw_selection(screen, "", Some(drag), mtm));
}

#[cfg(not(target_os = "macos"))]
fn main() {}
