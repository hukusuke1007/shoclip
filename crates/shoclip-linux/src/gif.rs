//! GIF は、Linux では作らない（docs/LINUX.md）。

use std::path::Path;

/// # Errors
/// いつも。使う側は、MP4 のまま保存する。
pub fn convert(_: &Path, _: (u32, u32), _: &Path, _: impl Fn(f64)) -> Result<(), String> {
    Err("Linux では GIF を作れません".into())
}
