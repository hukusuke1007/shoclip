//! ファイルをクリップボードに入れる。
//!
//! Finder でコピーしたのと同じ形なので、Slack や X には動画が付き、ターミナルにはパスが入る。
//! 文字のパスは足さない。文字があると、ファイルの代わりに文字を貼るアプリがあるため。

use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSPasteboard, NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardTypeString,
    NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSData, NSDataReadingOptions, NSString, NSURL};
use shoclip_core::settings::ImageFormat;

/// macOS での、形式の呼び名。
pub(crate) const fn kind(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "public.png",
        ImageFormat::Jpeg => "public.jpeg",
    }
}

/// 画像の中身。
pub struct Picture {
    data: Retained<NSData>,
    format: ImageFormat,
}

// SAFETY: 中身は `NSMutableData` ではなく、作った後に変わらない。どのスレッドからも読める。
unsafe impl Send for Picture {}

/// 画像を読む。画像でなければ `None`。ネットワークの先だと待つので、画面のスレッドから呼ばない。
///
/// 手元のディスクなら、読み込まずにファイルを直に見せる。読むと、画面全体では1枚で 10 MB 近くになる。
#[must_use]
pub fn read(file: &Path) -> Option<Picture> {
    let format = ImageFormat::of(file)?;
    let options = NSDataReadingOptions::MappedIfSafe;
    let data = NSData::dataWithContentsOfURL_options_error(&*url(file)?, options);
    data.ok().map(|data| Picture { data, format })
}

/// 画像を1枚、ファイルとしても、画像としても貼れるように入れる。入れられたら `true` を返す。
///
/// ファイルを受け取らず、画像だけを受け取るアプリがある。両方あるとき、ブラウザーとターミナルはファイルを選ぶ。
#[must_use]
pub fn copy_image(file: &Path, picture: &Picture, pasteboard: &NSPasteboard) -> bool {
    let Some(url) = url(file) else { return false };
    let item = NSPasteboardItem::new();
    // SAFETY: AppKit が持つ定数。
    let as_file = unsafe { NSPasteboardTypeFileURL };
    let Some(address) = url.absoluteString() else {
        return false;
    };
    item.setString_forType(&address, as_file)
        && item.setData_forType(&picture.data, &NSString::from_str(kind(picture.format)))
        && write(&[ProtocolObject::from_ref(&*item)], pasteboard)
}

/// 文字を入れる。入れられたら `true` を返す。
#[must_use]
pub fn copy_text(text: &str, pasteboard: &NSPasteboard) -> bool {
    pasteboard.clearContents();
    // SAFETY: AppKit が持つ定数。
    let kind = unsafe { NSPasteboardTypeString };
    pasteboard.setString_forType(&NSString::from_str(text), kind)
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

    /// 使っている人のものではない、テスト用のクリップボード。
    ///
    /// `pasteboardWithUniqueName` は、同時に呼ぶと同じものを返すことがある。
    fn own_pasteboard(name: &str) -> Retained<NSPasteboard> {
        let name = format!("app.product.shoclip.test.{}.{name}", std::process::id());
        NSPasteboard::pasteboardWithName(&NSString::from_str(&name))
    }

    #[test]
    fn files_are_copied_without_text() {
        let root = tempfile::tempdir().unwrap();
        let files = ["録画 1.mp4", "録画 1 frames.png"].map(|name| root.path().join(name));
        for file in &files {
            std::fs::write(file, "").unwrap();
        }
        let pasteboard = own_pasteboard("files");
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
        for (name, kind) in [("画像 1.png", "public.png"), ("画像 2.jpg", "public.jpeg")] {
            let file = root.path().join(name);
            std::fs::write(&file, name).unwrap();
            let pasteboard = own_pasteboard(name);
            assert!(copy_image(&file, &read(&file).unwrap(), &pasteboard));

            let items = pasteboard.pasteboardItems().unwrap();
            assert_eq!(items.count(), 1);
            let item = items.firstObject().unwrap();
            // SAFETY: AppKit が持つ定数。
            let as_file = unsafe { NSPasteboardTypeFileURL };
            let url = NSURL::URLWithString(&item.stringForType(as_file).unwrap()).unwrap();
            assert_eq!(url.to_file_path().unwrap(), file);
            let data = item.dataForType(&NSString::from_str(kind)).unwrap();
            assert_eq!(data.to_vec(), name.as_bytes());
            // SAFETY: このテストが作り、ほかでは使っていない。
            let _: () = unsafe { objc2::msg_send![&pasteboard, releaseGlobally] };
        }
    }
}
