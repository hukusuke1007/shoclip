//! ディスクの空き。

use std::path::Path;

use objc2_foundation::{NSFileManager, NSFileSystemFreeSize, NSNumber, NSString};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_has_room_and_a_missing_one_is_unknown() {
        assert!(free(Path::new("/")).is_some_and(|bytes| bytes > 0));
        assert_eq!(free(Path::new("/ない")), None);
    }
}
