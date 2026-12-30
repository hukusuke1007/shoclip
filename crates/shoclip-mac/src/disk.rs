//! ディスクの空きと、ゴミ箱。

use std::path::Path;

use objc2_foundation::{NSFileManager, NSFileSystemFreeSize, NSNumber, NSString, NSURL};

/// `folder` のあるディスクの空き（バイト）。分からなければ `None`。
#[must_use]
pub fn free(folder: &Path) -> Option<u64> {
    let path = NSString::from_str(folder.to_str()?);
    let known = NSFileManager::defaultManager()
        .attributesOfFileSystemForPath_error(&path)
        .ok()?;
    // SAFETY: 決まったキーの文字列を読むだけ。
    let size = known.objectForKey(unsafe { NSFileSystemFreeSize })?;
    Some(size.downcast::<NSNumber>().ok()?.unsignedLongLongValue())
}

/// ゴミ箱に入れる。もうなければ、入れたことにする。
#[must_use]
pub fn trash(file: &Path) -> bool {
    if matches!(file.try_exists(), Ok(false)) {
        return true;
    }
    let Some(path) = file.to_str() else {
        return false;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    match NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None) {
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
