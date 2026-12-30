//! 画面の範囲を撮り、できたファイルと、かかった時間を出す。実機で確かめるときに使う。
//!
//! `cargo run --release -p shoclip-mac --example record -- <画面の番号> <x> <y> <幅> <高さ> <倍率> <fps> <秒> <書き先.mp4> [gif]`

#[cfg(target_os = "macos")]
fn main() {
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use shoclip_core::geometry::{Rect, frame, gif_size};
    use shoclip_mac::capture::{Notice, Shot, start};

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let number = |at: usize| arguments[at].parse::<f64>().expect("数を渡す");
    let file = PathBuf::from(&arguments[8]);
    let shot = Shot {
        display: arguments[0].parse().expect("画面の番号を渡す"),
        frame: frame(
            Rect::new(number(1), number(2), number(3), number(4)),
            number(5),
        ),
        rate: arguments[6].parse().expect("fps を渡す"),
        file: file.clone(),
    };
    println!("{:?}", shot.frame);

    let (send, notices) = mpsc::channel();
    let began = Instant::now();
    let recording = start(shot.clone(), move |notice| {
        drop(send.send((notice, Instant::now())))
    });
    let mut asked = began;
    for (notice, at) in &notices {
        match notice {
            Notice::Started => {
                println!("最初の1枚まで {:?}", at - began);
                std::thread::sleep(Duration::from_secs_f64(number(7)));
                asked = Instant::now();
                recording.stop();
            }
            Notice::Ended(result) => {
                println!(
                    "止めてから {:?}: {result:?}",
                    at.saturating_duration_since(asked)
                );
                break;
            }
        }
    }
    println!(
        "{} バイト",
        std::fs::metadata(&file).map_or(0, |file| file.len())
    );

    if arguments.get(9).is_some() {
        let gif = file.with_extension("gif");
        let began = Instant::now();
        let result = shoclip_mac::gif::convert(&file, gif_size(shot.frame.source), &gif, |_| {});
        println!(
            "GIF {result:?} {:?} {} バイト",
            began.elapsed(),
            std::fs::metadata(&gif).map_or(0, |file| file.len())
        );
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
