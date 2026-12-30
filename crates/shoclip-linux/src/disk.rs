//! ディスクの空きと、ゴミ箱。

use std::path::Path;

use gtk::gio::prelude::*;
use gtk::gio::{Cancellable, File};

const FREE: &str = "filesystem::free";

/// `folder` のあるディスクの空き（バイト）。分からなければ `None`。
#[must_use]
pub fn free(folder: &Path) -> Option<u64> {
    let known = File::for_path(folder)
        .query_filesystem_info(FREE, None::<&Cancellable>)
        .ok()?;
    known
        .has_attribute(FREE)
        .then(|| known.attribute_uint64(FREE))
}

/// ゴミ箱に入れる。もうなければ、入れたことにする。
#[must_use]
pub fn trash(file: &Path) -> bool {
    if matches!(file.try_exists(), Ok(false)) {
        return true;
    }
    match File::for_path(file).trash(None::<&Cancellable>) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("ゴミ箱に入れられませんでした: {error}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_room_and_a_missing_one_is_unknown() {
        assert!(free(Path::new("/")).is_some_and(|bytes| bytes > 0));
        assert_eq!(free(Path::new("/ない")), None);
    }
}
