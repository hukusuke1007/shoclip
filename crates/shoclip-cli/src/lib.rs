//! `shoclip` コマンド。撮るのは起動中の ShoClip で、ここは頼みごとを渡して、結果を出す。
//!
//! 標準出力には結果だけを出し、案内と失敗の理由は標準エラーに出す。表示は英語だけにする。

mod record;

use std::ffi::OsString;
use std::fmt::Display;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use shoclip_core::settings::ImageFormat;
use shoclip_mcp::{Ask, Region, Target, ask, serve};

const RECORDING: &str = if cfg!(target_os = "linux") {
    "Example: shoclip record --region 0,0,1280,720 -o demo.mp4 -- npm test"
} else {
    "Example: shoclip record --window MyApp -o demo.mp4 -- npm test"
};

/// Capture your screen from the terminal
///
/// ShoClip has to be running, with “Allow capturing via MCP and commands” on in Settings > Agents.
/// What it captures is deleted after 7 days. Pass -o to save it somewhere else too.
#[derive(Parser)]
#[command(name = "shoclip", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List what can be captured, with the IDs
    List {
        /// Print JSON
        #[arg(long)]
        json: bool,
    },
    /// Take a screenshot and print the path of the PNG
    ///
    /// By default, it captures the main display.
    Shot {
        #[command(flatten)]
        place: Place,
    },
    /// Record the screen as an MP4 while a command runs
    ///
    /// By default, it records the main display. Exits with the command’s own exit code, and prints the path
    /// of the MP4 to standard error.
    #[command(after_help = RECORDING)]
    Record {
        #[command(flatten)]
        place: Place,
        /// The command to run
        #[arg(last = true, required = true)]
        command: Vec<OsString>,
    },
    /// Print the path of the last thing the user captured with ShoClip themselves
    Last {
        /// For a video, print images that show the moments when the screen changed
        #[arg(long)]
        frames: bool,
    },
    /// Print the folders where captures are saved
    Folders {
        /// Print JSON
        #[arg(long)]
        json: bool,
    },
    /// Run the MCP server, for agents
    Mcp,
}

#[derive(Args)]
struct Place {
    /// A window’s ID, or a part of its app name or title. “record” runs the command first if it isn’t open
    /// yet, and starts when it appears
    // Linux では、渡すと、できないことを伝えて断る。
    #[arg(long, value_name = "ID|NAME", conflicts_with = "display", hide = cfg!(target_os = "linux"))]
    window: Option<String>,
    /// A display’s ID
    #[arg(long, value_name = "ID")]
    display: Option<u32>,
    /// Only this part of the target, in points from its top-left corner
    #[arg(long, value_name = "X,Y,WIDTH,HEIGHT", value_parser = region)]
    region: Option<Region>,
    /// Also save it to this file, replacing any file with the same name
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,
}

/// うまくいかなかった理由と、終了コード。
struct Failure {
    code: u8,
    text: String,
}

impl Failure {
    /// 指定の間違い
    fn misused(text: impl Into<String>) -> Self {
        let text = text.into();
        Self { code: 2, text }
    }
}

/// 撮れなかった
impl From<String> for Failure {
    fn from(text: String) -> Self {
        Self { code: 1, text }
    }
}

/// 引数を読んで実行する。`socket` は、起動中の ShoClip の受付。
pub fn run(socket: &Path) -> ExitCode {
    let done = match Cli::parse().command {
        Command::List { json } => list(socket, json),
        Command::Shot { place } => shot(socket, &place),
        Command::Record { place, command } => match record::run(socket, &place, &command) {
            Ok(code) => return code.into(),
            Err(failure) => Err(failure),
        },
        Command::Last { frames } => last(socket, frames),
        Command::Folders { json } => folders(socket, json),
        Command::Mcp => serve(socket.into()).map_err(|error| error.to_string().into()),
    };
    done.map_or_else(
        |failure| {
            tell(failure.text);
            failure.code.into()
        },
        |()| ExitCode::SUCCESS,
    )
}

/// 結果を出す。相手が途中で読むのをやめても、失敗にしない。
fn print(line: impl Display) {
    let _ = writeln!(io::stdout(), "{line}");
}

/// 案内を出す。
fn tell(line: impl Display) {
    let _ = writeln!(io::stderr(), "shoclip: {line}");
}

fn region(text: &str) -> Result<Region, String> {
    let numbers: Result<Vec<f64>, _> = text.split(',').map(|one| one.trim().parse()).collect();
    match numbers.as_deref() {
        Ok(&[x, y, width, height]) => Ok(Region {
            x,
            y,
            width,
            height,
        }),
        _ => Err("expected four numbers, like 0,0,640,480".into()),
    }
}

/// 頼んで、答えの文を受け取る。
fn hear(socket: &Path, wanted: &Ask) -> Result<String, String> {
    let answer = ask(socket, wanted);
    if answer.is_error {
        Err(answer.text)
    } else {
        Ok(answer.text)
    }
}

fn read<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| format!("Couldn’t read ShoClip’s answer: {error}"))
}

#[derive(Deserialize)]
struct Targets {
    displays: Vec<Screen>,
    windows: Vec<Window>,
}

#[derive(Deserialize)]
struct Screen {
    id: u32,
    is_main: bool,
    width: f64,
    height: f64,
}

#[derive(Deserialize, PartialEq)]
struct Window {
    id: u32,
    app: String,
    title: String,
    width: f64,
    height: f64,
}

/// ほかのアプリが決めた文字。端末を操作する文字や、列を崩す文字を除く。
fn plain(text: &str) -> String {
    let plain = |one: char| if one.is_control() { ' ' } else { one };
    text.chars().map(plain).collect()
}

fn list(socket: &Path, json: bool) -> Result<(), Failure> {
    let text = hear(socket, &Ask::List)?;
    if json {
        print(text);
        return Ok(());
    }
    let targets: Targets = read(&text)?;
    for one in targets.displays {
        let main = if one.is_main { "main" } else { "" };
        print(format!(
            "display\t{}\t{}x{}\t{main}",
            one.id, one.width, one.height
        ));
    }
    for one in targets.windows {
        let (app, title) = (plain(&one.app), plain(&one.title));
        let size = format!("{}x{}", one.width, one.height);
        print(format!("window\t{}\t{size}\t{app}\t{title}", one.id));
    }
    Ok(())
}

/// `name` に当てはまる窓。2つ以上あれば、撮らずに候補を伝える。
fn window(socket: &Path, name: &str) -> Result<Option<Window>, String> {
    #[derive(Deserialize)]
    struct Found {
        windows: Vec<Window>,
    }
    let wanted = Ask::Find {
        name: name.into(),
        // macOS が、開いたアプリに渡す。ターミナルから動かしたものは、ターミナルのものを受け継ぐ。
        host: env::var("__CFBundleIdentifier").ok(),
    };
    let mut windows = read::<Found>(&hear(socket, &wanted)?)?.windows;
    if windows.len() < 2 {
        return Ok(windows.pop());
    }
    let lines = windows
        .iter()
        .map(|one| format!("\n  {}\t{}\t{}", one.id, plain(&one.app), plain(&one.title)));
    Err(format!(
        "“{name}” matches {} windows. Pass one of these IDs to --window:{}",
        windows.len(),
        lines.collect::<String>()
    ))
}

/// 書く先。撮る前に、書ける形かを確かめる。
fn output(file: Option<&Path>, extension: &str) -> Result<Option<PathBuf>, Failure> {
    let Some(file) = file else { return Ok(None) };
    let has_extension = file
        .extension()
        .is_some_and(|one| one.eq_ignore_ascii_case(extension));
    if !has_extension {
        return Err(Failure::misused(format!(
            "The file name has to end in .{extension}: {}",
            file.display()
        )));
    }
    // 録画の間に、コマンドが作業フォルダを消すことがある。
    let file = std::path::absolute(file).map_err(|error| error.to_string())?;
    if file.is_dir() || !file.parent().is_some_and(Path::is_dir) {
        return Err(Failure::misused(format!(
            "Can’t save there, because the folder doesn’t exist or the path is a folder: {}",
            file.display()
        )));
    }
    Ok(Some(file))
}

/// 答えの中のファイルを、頼まれた場所にも置いて、最後に置いた場所を返す。注意が付いていたら伝える。
fn keep(answer: &str, output: Option<&Path>) -> Result<PathBuf, String> {
    #[derive(Deserialize)]
    struct Captured {
        file: PathBuf,
        note: Option<String>,
    }
    let Captured { file, note } = read(answer)?;
    if let Some(note) = note {
        tell(note);
    }
    let Some(output) = output else {
        return Ok(file);
    };
    fs::copy(&file, output).map_err(|error| {
        format!(
            "Couldn’t save to {}: {error}. The capture is still at {}",
            output.display(),
            file.display()
        )
    })?;
    Ok(output.into())
}

fn shot(socket: &Path, place: &Place) -> Result<(), Failure> {
    let output = output(place.output.as_deref(), "png")?;
    let window = match &place.window {
        Some(name) => Some(window(socket, name)?.ok_or_else(|| {
            format!("No window matches “{name}”. Run “shoclip list” to see the open windows.")
        })?),
        None => None,
    };
    let target = Target {
        window: window.map(|one| one.id),
        display: place.display,
        region: place.region,
    };
    let answer = hear(
        socket,
        &Ask::Shoot {
            target,
            only_file: true,
        },
    )?;
    print(keep(&answer, output.as_deref())?.display());
    Ok(())
}

fn last(socket: &Path, frames: bool) -> Result<(), Failure> {
    let answer = ask(socket, &Ask::Last { only_file: !frames });
    if answer.is_error {
        return Err(answer.text.into());
    }
    let file = keep(&answer.text, None)?;
    if !frames || ImageFormat::of(&file).is_some() {
        print(file.display());
        return Ok(());
    }
    if answer.images.is_empty() {
        return Err(format!("Couldn’t read the video: {}", file.display()).into());
    }
    for image in answer.images {
        print(image.display());
    }
    Ok(())
}

fn folders(socket: &Path, json: bool) -> Result<(), Failure> {
    #[derive(Deserialize)]
    struct Folder {
        path: Option<PathBuf>,
        exists: bool,
    }
    #[derive(Deserialize)]
    struct Captures {
        path: PathBuf,
        kept_days: u64,
    }
    #[derive(Deserialize)]
    struct Folders {
        images: Folder,
        videos: Folder,
        captures: Captures,
    }
    let text = hear(socket, &Ask::Folders)?;
    if json {
        print(text);
        return Ok(());
    }
    let folders: Folders = read(&text)?;
    for (name, folder) in [("images", folders.images), ("videos", folders.videos)] {
        let note = if folder.exists { "" } else { "\tnot found" };
        let path = folder.path.unwrap_or_default();
        print(format!("{name}\t{}{note}", path.display()));
    }
    let Captures { path, kept_days } = folders.captures;
    print(format!(
        "captures\t{}\tdeleted after {kept_days} days",
        path.display()
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn the_arguments_are_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn a_region_is_four_numbers() {
        let expected = Region {
            x: 1.0,
            y: 2.5,
            width: 300.0,
            height: 400.0,
        };
        assert_eq!(region("1, 2.5,300,400"), Ok(expected));
        for strange in ["", "1,2,3", "1,2,3,4,5", "1,2,3,x"] {
            assert!(region(strange).is_err(), "{strange}");
        }
    }

    #[test]
    fn a_title_cannot_move_the_cursor_or_break_a_line() {
        assert_eq!(plain("a\tb\nc\u{1b}[2J日本"), "a b c [2J日本");
    }
}
