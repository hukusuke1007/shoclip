//! 画面の範囲を撮り、できたファイルと、かかった時間を出す。実機で確かめるときに使う。
//!
//! `cargo run --release -p shoclip-mac --example record -- <画面の番号> <x> <y> <幅> <高さ> <倍率> <fps> <秒> <書き先.mp4> [gif]`
//!
//! `WIDEN="<x> <y> <幅> <高さ> / …"` を渡すと、秒数をその数で割り、範囲をその順に変えていく。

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
        scale: number(5),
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
                let widen = std::env::var("WIDEN").unwrap_or_default();
                let regions: Vec<Rect> = widen
                    .split('/')
                    .filter_map(|one| {
                        let sides: Vec<f64> = one.split_whitespace().flat_map(str::parse).collect();
                        let [x, y, width, height] = sides[..] else {
                            return None;
                        };
                        Some(Rect::new(x, y, width, height))
                    })
                    .collect();
                #[allow(clippy::cast_precision_loss)]
                let each = Duration::from_secs_f64(number(7) / (regions.len() + 1) as f64);
                for region in regions {
                    std::thread::sleep(each);
                    recording.resize_to(region);
                }
                std::thread::sleep(each);
                asked = Instant::now();
                recording.stop();
            }
            Notice::Ended(result) => {
                if let Ok(take) = &result
                    && take.parts.len() > 1
                {
                    let (whole, began) = (file.with_extension("whole.mp4"), Instant::now());
                    let of = (shot.scale, shot.rate);
                    let joined = shoclip_mac::join::join(take, of, &whole, |_| {});
                    println!("まとめる {joined:?} {:?}", began.elapsed());
                }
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
