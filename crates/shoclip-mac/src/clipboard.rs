//! ファイルをクリップボードに入れる。
//!
//! Finder でコピーしたのと同じ形なので、Slack や X には動画が付き、ターミナルにはパスが入る。
//! 文字のパスは足さない。文字があると、ファイルの代わりに文字を貼るアプリがあるため。

use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSPasteboard, NSPasteboardWriting};
use objc2_foundation::{NSArray, NSString, NSURL};

/// 入れられたら `true` を返す。
#[must_use]
pub fn copy(files: &[&Path], pasteboard: &NSPasteboard) -> bool {
    let urls: Option<Vec<Retained<NSURL>>> = files
        .iter()
        .map(|file| Some(NSURL::fileURLWithPath(&NSString::from_str(file.to_str()?))))
        .collect();
    let Some(urls) = urls else { return false };
    let items: Vec<&ProtocolObject<dyn NSPasteboardWriting>> = urls
        .iter()
        .map(|url| ProtocolObject::from_ref(&**url))
        .collect();
    pasteboard.clearContents();
    pasteboard.writeObjects(&NSArray::from_slice(&items))
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_app_kit::{NSPasteboardTypeFileURL, NSPasteboardTypeString};

    #[test]
    fn files_are_copied_without_text() {
        let root = tempfile::tempdir().unwrap();
        let files = ["録画 1.mp4", "録画 1 frames.png"].map(|name| root.path().join(name));
        for file in &files {
            std::fs::write(file, "").unwrap();
        }
        // 使っている人のクリップボードには触らない。
        let pasteboard = NSPasteboard::pasteboardWithUniqueName();
        assert!(copy(&[&files[0], &files[1]], &pasteboard));

        let items = pasteboard.pasteboardItems().unwrap();
        // SAFETY: どちらも AppKit が持つ定数。
        let (url, text) = unsafe { (NSPasteboardTypeFileURL, NSPasteboardTypeString) };
        let names: Vec<_> = items
            .iter()
            .map(|item| NSURL::URLWithString(&item.stringForType(url).unwrap()).unwrap())
            .map(|url| url.lastPathComponent().unwrap().to_string())
            .collect();
        assert_eq!(names, ["録画 1.mp4", "録画 1 frames.png"]);
        assert!(items.iter().all(|item| item.stringForType(text).is_none()));
        // SAFETY: このテストが作り、ほかでは使っていない。
        let _: () = unsafe { objc2::msg_send![&pasteboard, releaseGlobally] };
    }
}
