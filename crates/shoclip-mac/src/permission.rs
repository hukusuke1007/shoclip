//! 画面収録の許可。

use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};

/// 許可されているか。尋ねるダイアログは出さない。
#[must_use]
pub fn is_allowed() -> bool {
    CGPreflightScreenCaptureAccess()
}

/// macOS に許可を頼む。初めてなら macOS のダイアログが出て、システム設定の一覧にこのアプリが載る。
pub fn ask() {
    CGRequestScreenCaptureAccess();
}
