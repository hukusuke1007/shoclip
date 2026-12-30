//! この Mac に入っているアプリの絵。

use objc2_app_kit::{NSBitmapImageFileType, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

use crate::canvas;

/// 24pt で出すので、Retina に合わせて倍にする。
const SIDE: f64 = 48.0;

#[must_use]
pub fn is_installed(bundle: &str) -> bool {
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle))
        .is_some()
}

/// アプリの絵を PNG にする。入っていなければ `None`。
#[must_use]
pub fn png(bundle: &str) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle))?;
    let path = app.path()?;
    let icon = workspace.iconForFile(&path);
    let bitmap = canvas::empty(SIDE, SIDE)?;
    canvas::paint(&bitmap, || {
        icon.drawInRect(NSRect::new(NSPoint::ZERO, NSSize::new(SIDE, SIDE)));
    })?;
    // SAFETY: 追加の設定はない。
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    Some(png?.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installed_app_has_a_picture() {
        assert!(png("com.apple.finder").unwrap().starts_with(b"\x89PNG"));
        assert!(is_installed("com.apple.finder"));
        assert_eq!(png("app.product.nothing"), None);
        assert!(!is_installed("app.product.nothing"));
    }
}
