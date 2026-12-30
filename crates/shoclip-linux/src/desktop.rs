//! ほかのアプリに頼むこと。

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gdkx11::{X11Window, x11_get_server_time};
use gtk::gdk::EventMask;
use gtk::gio::prelude::*;
use gtk::gio::{self, AppInfo, AppLaunchContext, BusType, DBusCallFlags, File};
use gtk::glib;
use gtk::glib::variant::ToVariant;
use gtk::prelude::*;

use crate::portal::{self, NONE, SOON, ask, milliseconds};

/// フォルダを選ぶのを待つ長さ。
const PICKING: Duration = Duration::from_secs(60 * 60);

/// フォルダを選んでもらう。`now` から始め、決めるボタンを `button` にする。取り消したら `None`。
///
/// 閉じるまで待つので、画面のスレッドから呼ばない。
#[must_use]
pub fn pick_folder(now: &Path, button: &str) -> Option<PathBuf> {
    let mut options = vec![
        ("directory", true.to_variant()),
        ("accept_label", button.to_variant()),
    ];
    if now.is_dir() {
        // 終わりの印まで含めて渡す決まり。
        let mut now = now.as_os_str().as_encoded_bytes().to_vec();
        now.push(0);
        options.push(("current_folder", now.to_variant()));
    }
    let first = ["".to_variant(), "ShoClip".to_variant()];
    let interface = "org.freedesktop.portal.FileChooser";
    let picked = ask(interface, "OpenFile", &first, &options, PICKING);
    match picked {
        Ok(picked) => {
            let uris: Vec<String> = picked.lookup("uris").ok().flatten()?;
            File::for_uri(uris.first()?).path()
        }
        Err(portal::Refused::ByUser) => None,
        Err(portal::Refused::Failed(why)) => {
            eprintln!("フォルダを選ぶ窓を開けませんでした: {why}");
            None
        }
    }
}

/// 「ファイル」で、`file` を選んだ形で開く。
pub fn reveal(file: &Path) {
    let uris = vec![String::from(File::for_path(file).uri())];
    let Ok(bus) = gio::bus_get_sync(BusType::Session, NONE) else {
        return;
    };
    let folder = file.parent().map(Path::to_owned);
    bus.call(
        Some("org.freedesktop.FileManager1"),
        "/org/freedesktop/FileManager1",
        "org.freedesktop.FileManager1",
        "ShowItems",
        Some(&(uris, "").to_variant()),
        None,
        DBusCallFlags::NONE,
        milliseconds(SOON),
        NONE,
        move |done| {
            // この頼み方に応えないファイルマネージャーでも、フォルダは開く。
            if let (Err(error), Some(folder)) = (done, folder) {
                eprintln!("ファイルを見せられませんでした: {error}");
                open(&File::for_path(folder).uri());
            }
        },
    );
}

/// 既定のアプリで開く。
pub fn open(uri: &str) {
    let context = gtk::gdk::Display::default().and_then(|display| display.app_launch_context());
    let context = context.map(|context| context.upcast::<AppLaunchContext>());
    if let Err(error) = AppInfo::launch_default_for_uri(uri, context.as_ref()) {
        eprintln!("{uri} を開けませんでした: {error}");
    }
}

/// ショートカットのキーを変える、デスクトップの設定を開く。
pub fn open_shortcuts() {
    let opened = Command::new("gnome-control-center")
        .args(["applications", crate::APP])
        .spawn();
    leave_alone(opened);
}

/// シェルの命令を、ターミナルで実行する。終わるのは待たない。終わった後も、結果を見られるように閉じない。
///
/// # Errors
/// ターミナルが見つからないとき。
pub fn run_in_terminal(script: &Path) -> io::Result<()> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let quoted = |text: &str| format!("'{}'", text.replace('\'', r"'\''"));
    let script = script.display().to_string();
    let command = format!("{}; exec {}", quoted(&script), quoted(&shell));
    // 利用者のシェルが読む設定で、コマンドの場所（PATH）が決まる。
    let run = [shell.as_str(), "-ic", &command];
    let opened = Command::new("xdg-terminal-exec")
        .args(run)
        .spawn()
        .or_else(|_| {
            let mut other = Command::new("x-terminal-emulator");
            other.arg("-e").args(run).spawn()
        })?;
    leave_alone(Ok(opened));
    Ok(())
}

/// 開いたアプリが終わるのを、別のスレッドで待つ。待たないと、終わった後もプロセスの一覧に残る。
fn leave_alone(opened: io::Result<std::process::Child>) {
    match opened {
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(error) => eprintln!("アプリを開けませんでした: {error}"),
    }
}

/// .deb を入れる。管理者のパスワードは、デスクトップの確認の窓が尋ねる。答えるまで待つ。
///
/// # Errors
/// 断られたとき、または入れられなかったとき。
pub fn install(package: &[u8]) -> io::Result<()> {
    let mut file = tempfile::Builder::new().suffix(".deb").tempfile()?;
    file.write_all(package)?;
    let status = Command::new("pkexec")
        .args(["dpkg", "--install"])
        .arg(file.path())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("pkexec dpkg: {status}")))
    }
}

/// 窓を、ほかのアプリの窓より手前に出す。
///
/// GNOME は、利用者が最後に操作した時刻より前に頼まれた窓を、後ろに出す。ほかのアプリやトレイを操作した後でも手前に
/// 出るように、今の時刻で頼む。
pub fn raise(window: &(impl IsA<gtk::Window> + IsA<gtk::Widget>)) {
    window.realize();
    // 時刻は、属性の変化を受け取る窓にしか届かない。
    window.add_events(EventMask::PROPERTY_CHANGE_MASK);
    let shown = window.window().and_downcast::<X11Window>();
    let time = shown.map_or(0, |shown| {
        let time = x11_get_server_time(&shown);
        shown.set_user_time(time);
        time
    });
    // 中の画面も出す。`present` だけでは、枠しか出ない。
    window.show_all();
    window.present_with_time(time);
}

/// OS の言語（`ja_JP.UTF-8` など）。
#[must_use]
pub fn language() -> String {
    let names = glib::language_names();
    names.first().map(ToString::to_string).unwrap_or_default()
}

/// 画面の動きを減らす設定か。
#[must_use]
pub fn reduces_motion() -> bool {
    gtk::Settings::default().is_some_and(|settings| !settings.is_gtk_enable_animations())
}
