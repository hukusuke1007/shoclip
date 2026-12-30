//! デスクトップに頼むこと。

use std::fs;
use std::path::{Path, PathBuf};

use shoclip_linux::clipboard::Board;
use shoclip_linux::{APP, permission};
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update};

pub use shoclip_linux::desktop::{language, open, pick_folder, reveal};

use super::keys;
use crate::control::{Signal, post};
use crate::os::MainThreadMarker;
use crate::windows;

/// 許可がないときに、エージェントに見せる文。
pub const NO_PERMISSION: &str = "The user hasn’t allowed ShoClip to capture the screen yet. Ask the user \
                                 to choose Screenshot in ShoClip’s menu, and to share the screen when \
                                 the desktop asks.";

/// ターミナルで実行するファイルの名前。
pub const SCRIPT: &str = "shoclip-mcp.sh";

/// 許可は、すぐに効く。開き直さなくてよい。
pub const fn has_asked() -> bool {
    false
}

/// 画面を撮る許可を頼む。もらえたら、ショートカットも頼む。
pub fn ask_permission(_: &AppHandle) {
    permission::ask(|is_allowed| {
        if is_allowed {
            post(Signal::Show(|app| {
                windows::close_permission(app);
                keys::ask(app);
            }));
        }
    });
}

/// アプリの設定を置く場所。窓口（`tauri`）を使わずに求める。
pub fn config() -> PathBuf {
    let known = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let known = known.filter(|folder| folder.is_absolute());
    let home = || std::env::home_dir().unwrap_or_default().join(".config");
    known.unwrap_or_else(home).join(APP)
}

/// ログインしたときに開くアプリの一覧の、自分の分。
fn autostart() -> PathBuf {
    let file = format!("autostart/{APP}.desktop");
    config().with_file_name(file)
}

pub fn opens_at_login() -> bool {
    // 利用者がほかのアプリで切ると、ファイルを残したまま、印だけが付く。
    let is_off = |line: &str| {
        let line = line.replace(' ', "");
        line == "Hidden=true" || line == "X-GNOME-Autostart-enabled=false"
    };
    fs::read_to_string(autostart()).is_ok_and(|text| !text.lines().any(is_off))
}

pub fn open_at_login(opens: bool) -> Result<(), String> {
    let file = autostart();
    if !opens {
        return match fs::remove_file(file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=ShoClip\nExec=\"{}\"\nIcon=shoclip\n",
        program.display()
    );
    let folder = file.parent().unwrap_or(&file);
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&file, text))
        .map_err(|error| error.to_string())
}

/// 更新を入れる。
///
/// プラグインに任せると、管理者の確認を断ったときに、別の窓がもう一度パスワードを尋ねる。
pub fn install(_: &Update, package: &[u8]) -> Result<(), Error> {
    shoclip_linux::desktop::install(package).map_err(Error::Io)
}

/// 書いてある命令を、ターミナルで実行する。
pub fn run_in_terminal(script: &Path) -> Result<(), String> {
    shoclip_linux::desktop::run_in_terminal(script).map_err(|error| error.to_string())
}

/// アプリの窓を前に出す。開いているフォルダを選ぶ窓は、デスクトップのもので、前に出せない。
pub const fn activate(_: MainThreadMarker) {}

pub const fn pasteboard() -> Board {
    Board
}
