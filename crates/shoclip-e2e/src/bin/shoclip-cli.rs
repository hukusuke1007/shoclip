//! アプリを起動せずに、`shoclip` コマンドだけを動かす。受付の場所は `SHOCLIP_SOCKET` で受け取る。

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let socket = std::env::var_os("SHOCLIP_SOCKET").unwrap_or_default();
    shoclip_cli::run(&PathBuf::from(socket))
}
