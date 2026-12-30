//! ファイルをクリップボードに入れる。
//!
//! Ubuntu の「ファイル」でコピーしたのと同じ形にする。ブラウザーや Slack には動画が付き、ターミナルには
//! パスが入る。

use std::fs;
use std::path::{Path, PathBuf};

use gtk::gdk::SELECTION_CLIPBOARD;
use gtk::gio::File;
use gtk::gio::prelude::*;
use gtk::{Clipboard, SelectionData, TargetEntry, TargetFlags};
use shoclip_core::settings::ImageFormat;

use crate::post;

/// 画像の中身。
pub struct Picture {
    data: Vec<u8>,
    format: ImageFormat,
}

/// 入れる先。
#[derive(Debug, Clone, Copy)]
pub struct Board;

/// 画像を読む。画像でなければ `None`。ネットワークの先だと待つので、画面のスレッドから呼ばない。
#[must_use]
pub fn read(file: &Path) -> Option<Picture> {
    let format = ImageFormat::of(file)?;
    let data = fs::read(file).ok()?;
    Some(Picture { data, format })
}

/// 渡す形。番号は、求められたときに見分けるためのもの。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// ファイルの場所
    Files = 1,
    /// 「ファイル」が、写すのか移すのかを見分ける形
    Copied,
    /// パスの文字
    Text,
    Picture,
}

pub(crate) const FILES: &str = "text/uri-list";

fn uri(file: &Path) -> String {
    File::for_path(file).uri().into()
}

/// ほかのアプリに渡す、ファイルの場所の並び。
pub(crate) fn uris(files: &[PathBuf]) -> Vec<u8> {
    let lines = files.iter().map(|file| uri(file) + "\r\n");
    lines.collect::<String>().into_bytes()
}

/// ターミナルに貼ったときに、そのまま使えるパスの並び。
fn paths(files: &[PathBuf]) -> String {
    let shown = |file: &PathBuf| file.display().to_string();
    files.iter().map(shown).collect::<Vec<_>>().join("\n")
}

fn data(kind: Kind, files: &[PathBuf], picture: Option<&[u8]>) -> Vec<u8> {
    match kind {
        Kind::Files => uris(files),
        Kind::Copied => {
            let uris = files.iter().map(|file| uri(file));
            let lines = std::iter::once("copy".to_owned()).chain(uris);
            lines.collect::<Vec<_>>().join("\n").into_bytes()
        }
        Kind::Text => paths(files).into_bytes(),
        Kind::Picture => picture.unwrap_or_default().to_owned(),
    }
}

/// 画像を1枚、ファイルとしても、画像としても貼れるように入れる。入れられたら `true` を返す。
#[must_use]
pub fn copy_image(file: &Path, picture: &Picture, _: &Board) -> bool {
    let kind = match picture.format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
    };
    offer(vec![file.to_owned()], Some((kind, picture.data.clone())))
}

/// 文字を入れる。どのスレッドから呼んでもよい。
#[must_use]
pub fn copy_text(text: &str, _: &Board) -> bool {
    let text = text.to_owned();
    post(move || Clipboard::get(&SELECTION_CLIPBOARD).set_text(&text));
    true
}

/// 入れられたら `true` を返す。
#[must_use]
pub fn copy(files: &[&Path], _: &Board) -> bool {
    offer(files.iter().map(|file| (*file).to_owned()).collect(), None)
}

fn offer(files: Vec<PathBuf>, picture: Option<(&'static str, Vec<u8>)>) -> bool {
    let mut names = vec![
        (Kind::Files, FILES),
        (Kind::Copied, "x-special/gnome-copied-files"),
        (Kind::Text, "text/plain;charset=utf-8"),
        (Kind::Text, "UTF8_STRING"),
    ];
    names.extend(picture.iter().map(|(name, _)| (Kind::Picture, *name)));
    let targets: Vec<_> = names
        .iter()
        .map(|(kind, name)| TargetEntry::new(name, TargetFlags::empty(), *kind as u32))
        .collect();
    let give = move |_: &Clipboard, selection: &SelectionData, wanted: u32| {
        let kinds = [Kind::Files, Kind::Copied, Kind::Text, Kind::Picture];
        if let Some(kind) = kinds.into_iter().find(|kind| *kind as u32 == wanted) {
            let picture = picture.as_ref().map(|(_, data)| data.as_slice());
            selection.set(&selection.target(), 8, &data(kind, &files, picture));
        }
    };
    let clipboard = Clipboard::get(&SELECTION_CLIPBOARD);
    clipboard.set_with_data(&targets, give)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_offered_in_the_way_the_file_manager_does() {
        let files = [PathBuf::from("/home/me/録画 1.mp4")];
        let text = |kind| String::from_utf8(data(kind, &files, None)).unwrap();
        let place = "file:///home/me/%E9%8C%B2%E7%94%BB%201.mp4";
        assert_eq!(text(Kind::Files), format!("{place}\r\n"));
        assert_eq!(text(Kind::Copied), format!("copy\n{place}"));
        assert_eq!(text(Kind::Text), "/home/me/録画 1.mp4");
        assert_eq!(data(Kind::Picture, &files, Some(b"png")), b"png");
    }
}
