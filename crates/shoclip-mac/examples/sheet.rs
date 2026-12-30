//! 動画のコマを並べた画像を作る。`cargo run -p shoclip-mac --example sheet -- <動画> <置き場所>`

#[cfg(target_os = "macos")]
fn main() {
    let arguments: Vec<_> = std::env::args()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect();
    let name = arguments[0]
        .file_stem()
        .expect("動画を渡す")
        .to_string_lossy();
    let began = std::time::Instant::now();
    let sheets = shoclip_mac::sheet::draw(&arguments[0], &arguments[1], &name, |seconds| {
        format!("{name}  {seconds:.1} s")
    });
    println!("{sheets:?} {:?}", began.elapsed());
}

#[cfg(not(target_os = "macos"))]
fn main() {}
