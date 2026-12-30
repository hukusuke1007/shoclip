//! 動画の画像を、縮めながら1枚ずつ取り出す。

use std::path::Path;

use objc2::rc::{Retained, autoreleasepool};
use objc2_av_foundation::{
    AVAssetReader, AVAssetReaderStatus, AVAssetReaderTrackOutput, AVMediaTypeVideo, AVURLAsset,
};
use objc2_core_foundation::CFRetained;
use objc2_core_video::{
    CVImageBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetHeight, CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress,
    CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress, kCVPixelBufferHeightKey,
    kCVPixelBufferPixelFormatTypeKey, kCVPixelBufferWidthKey, kCVPixelFormatType_32BGRA,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, kCVReturnSuccess,
};
use objc2_foundation::{NSNumber, NSString, NSURL};

use crate::dictionary::{dictionary, key};

pub(crate) struct Video {
    reader: Retained<AVAssetReader>,
    output: Retained<AVAssetReaderTrackOutput>,
    pub size: (u32, u32),
    /// 全体の長さ
    pub seconds: f64,
}

pub(crate) struct Picture {
    /// 1画素は BGRA の4バイト。行の間に余りはない
    pub pixels: Vec<u8>,
    /// 出す時刻
    pub seconds: f64,
}

impl Video {
    /// `next` で取り出す。`fit` は、元の大きさから取り出す大きさを決める。
    pub fn open(file: &Path, fit: impl FnOnce((f64, f64)) -> (u32, u32)) -> Result<Self, String> {
        Self::read(file, kCVPixelFormatType_32BGRA, fit)
    }

    /// `next_image` で取り出す。形は、撮ったときと同じ。
    pub fn open_as_taken(file: &Path, size: (u32, u32)) -> Result<Self, String> {
        let format = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
        Self::read(file, format, |_| size)
    }

    fn read(
        file: &Path,
        format: u32,
        fit: impl FnOnce((f64, f64)) -> (u32, u32),
    ) -> Result<Self, String> {
        let unreadable = || "撮った動画を読めませんでした".to_string();
        let path = file.to_str().ok_or_else(unreadable)?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        // SAFETY: 設定の値は、キーが求める型に合わせてある。
        unsafe {
            let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
            #[allow(deprecated)]
            let track = asset
                .tracksWithMediaType(AVMediaTypeVideo.ok_or_else(unreadable)?)
                .firstObject()
                .ok_or_else(unreadable)?;
            let natural = track.naturalSize();
            let size = fit((natural.width, natural.height));
            let settings = dictionary(&[
                (
                    Some(key(kCVPixelBufferPixelFormatTypeKey)),
                    NSNumber::new_u32(format).into(),
                ),
                (
                    Some(key(kCVPixelBufferWidthKey)),
                    NSNumber::new_u32(size.0).into(),
                ),
                (
                    Some(key(kCVPixelBufferHeightKey)),
                    NSNumber::new_u32(size.1).into(),
                ),
            ]);
            let output = AVAssetReaderTrackOutput::assetReaderTrackOutputWithTrack_outputSettings(
                &track,
                Some(&settings),
            );
            output.setAlwaysCopiesSampleData(false);
            let reader = AVAssetReader::assetReaderWithAsset_error(&asset)
                .map_err(|error| error.localizedDescription().to_string())?;
            if !reader.canAddOutput(&output) {
                return Err(unreadable());
            }
            reader.addOutput(&output);
            if !reader.startReading() {
                return Err(unreadable());
            }
            let seconds = asset.duration().seconds();
            Ok(Self {
                reader,
                output,
                size,
                seconds,
            })
        }
    }

    pub fn next(&mut self) -> Result<Option<Picture>, String> {
        autoreleasepool(|_| {
            let Some((image, seconds)) = self.next_image()? else {
                return Ok(None);
            };
            let pixels = copy(&image, self.size)?;
            Ok(Some(Picture { pixels, seconds }))
        })
    }

    /// 画像と、出す時刻。続けて呼ぶときは、1回ごとに `autoreleasepool` で囲む。
    pub fn next_image(&mut self) -> Result<Option<(CFRetained<CVImageBuffer>, f64)>, String> {
        // SAFETY: 読み始めた後に、1つのスレッドから順に呼ぶ。
        unsafe {
            while let Some(sample) = self.output.copyNextSampleBuffer() {
                if let Some(image) = sample.image_buffer() {
                    return Ok(Some((image, sample.presentation_time_stamp().seconds())));
                }
            }
            if self.reader.status() == AVAssetReaderStatus::Completed {
                Ok(None)
            } else {
                Err("撮った動画を最後まで読めませんでした".into())
            }
        }
    }
}

fn copy(image: &CVImageBuffer, size: (u32, u32)) -> Result<Vec<u8>, String> {
    let (width, height) = (size.0 as usize, size.1 as usize);
    if (CVPixelBufferGetWidth(image), CVPixelBufferGetHeight(image)) != (width, height) {
        return Err("動画を縮められませんでした".into());
    }
    // SAFETY: 固定している間だけ、`高さ × 1行のバイト数` の中を読む。
    unsafe {
        if CVPixelBufferLockBaseAddress(image, CVPixelBufferLockFlags::ReadOnly) != kCVReturnSuccess
        {
            return Err("動画の画像を読めませんでした".into());
        }
        let stride = CVPixelBufferGetBytesPerRow(image);
        let first = CVPixelBufferGetBaseAddress(image).cast::<u8>();
        let mut pixels = Vec::with_capacity(width * height * 4);
        if !first.is_null() && stride >= width * 4 {
            for row in 0..height {
                pixels.extend_from_slice(std::slice::from_raw_parts(
                    first.add(row * stride),
                    width * 4,
                ));
            }
        }
        CVPixelBufferUnlockBaseAddress(image, CVPixelBufferLockFlags::ReadOnly);
        if pixels.is_empty() {
            Err("動画の画像を読めませんでした".into())
        } else {
            Ok(pixels)
        }
    }
}
