//! 動画を GIF にする。`cargo run -p shoclip-mac --example gif -- <動画> <幅> <高さ> <書き先>`

#[cfg(target_os = "macos")]
fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let side = |at: usize| arguments[at].parse().expect("幅と高さを渡す");
    let began = std::time::Instant::now();
    let size = (side(1), side(2));
    let made =
        shoclip_mac::gif::convert(arguments[0].as_ref(), size, arguments[3].as_ref(), |_| {});
    println!("{made:?} {:?}", began.elapsed());
}

#[cfg(not(target_os = "macos"))]
fn main() {}
