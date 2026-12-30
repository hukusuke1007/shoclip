//! ファイルをクリップボードに入れる。
//!
//! Finder でコピーしたのと同じ形なので、Slack や X には動画が付き、ターミナルにはパスが入る。
//! 文字のパスは足さない。文字があると、ファイルの代わりに文字を貼るアプリがあるため。

use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSPasteboard, NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardTypePNG,
    NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSData, NSDataReadingOptions, NSString, NSURL};

/// 画像を1枚、ファイルとしても、画像としても貼れるように入れる。入れられたら `true` を返す。
///
/// ファイルを受け取らず、画像だけを受け取るアプリがある。両方あるとき、ブラウザーとターミナルはファイルを選ぶ。
#[must_use]
pub fn copy_image(file: &Path, pasteboard: &NSPasteboard) -> bool {
    let Some(url) = url(file) else { return false };
    // 読み込まずに、ファイルを直に見せる。読むと、画面全体では1枚で 10 MB 近くになる。
    let options = NSDataReadingOptions::MappedIfSafe;
    let Ok(data) = NSData::dataWithContentsOfURL_options_error(&url, options) else {
        return false;
    };
    let item = NSPasteboardItem::new();
    // SAFETY: どちらも AppKit が持つ定数。
    let (as_file, as_png) = unsafe { (NSPasteboardTypeFileURL, NSPasteboardTypePNG) };
    let Some(address) = url.absoluteString() else {
        return false;
    };
    item.setString_forType(&address, as_file)
        && item.setData_forType(&data, as_png)
        && write(&[ProtocolObject::from_ref(&*item)], pasteboard)
}

/// 入れられたら `true` を返す。
#[must_use]
pub fn copy(files: &[&Path], pasteboard: &NSPasteboard) -> bool {
    let urls: Option<Vec<_>> = files.iter().map(|file| url(file)).collect();
    let Some(urls) = urls else { return false };
    let items: Vec<&ProtocolObject<dyn NSPasteboardWriting>> = urls
        .iter()
        .map(|url| ProtocolObject::from_ref(&**url))
        .collect();
    write(&items, pasteboard)
}

fn write(items: &[&ProtocolObject<dyn NSPasteboardWriting>], pasteboard: &NSPasteboard) -> bool {
    pasteboard.clearContents();
    pasteboard.writeObjects(&NSArray::from_slice(items))
}

pub(crate) fn url(file: &Path) -> Option<Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(file.to_str()?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_app_kit::NSPasteboardTypeString;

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

    #[test]
    fn an_image_can_be_pasted_as_a_file_and_as_a_picture() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("画像 1.png");
        std::fs::write(&file, b"PNG").unwrap();
        let pasteboard = NSPasteboard::pasteboardWithUniqueName();
        assert!(copy_image(&file, &pasteboard));

        let items = pasteboard.pasteboardItems().unwrap();
        assert_eq!(items.count(), 1);
        let item = items.firstObject().unwrap();
        // SAFETY: どちらも AppKit が持つ定数。
        let (as_file, as_png) = unsafe { (NSPasteboardTypeFileURL, NSPasteboardTypePNG) };
        let url = NSURL::URLWithString(&item.stringForType(as_file).unwrap()).unwrap();
        assert_eq!(url.to_file_path().unwrap(), file);
        assert_eq!(item.dataForType(as_png).unwrap().to_vec(), b"PNG");
        // SAFETY: このテストが作り、ほかでは使っていない。
        let _: () = unsafe { objc2::msg_send![&pasteboard, releaseGlobally] };
    }
}
