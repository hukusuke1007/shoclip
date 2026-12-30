//! H.264 の MP4 に書く。

use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_av_foundation::{
    AVAssetWriter, AVAssetWriterInput, AVAssetWriterInputPixelBufferAdaptor, AVFileTypeMPEG4,
    AVMediaTypeVideo, AVVideoAllowFrameReorderingKey, AVVideoAverageBitRateKey, AVVideoCodecKey,
    AVVideoCodecTypeH264, AVVideoCompressionPropertiesKey, AVVideoExpectedSourceFrameRateKey,
    AVVideoHeightKey, AVVideoMaxKeyFrameIntervalDurationKey, AVVideoProfileLevelH264HighAutoLevel,
    AVVideoProfileLevelKey, AVVideoWidthKey,
};
use objc2_core_video::{
    kCVPixelBufferHeightKey, kCVPixelBufferPixelFormatTypeKey, kCVPixelBufferWidthKey,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_foundation::{NSNumber, NSString, NSURL};
use shoclip_core::trouble::Trouble;

use crate::capture::describe;
use crate::dictionary::{dictionary, key};

/// 1ピクセルの1フレームに使う量の目安（ビット）。画面の録画はほとんど動かないので、実際はずっと小さくなる。
const BITS_PER_PIXEL: f64 = 0.1;

pub(crate) struct Writer {
    pub writer: Retained<AVAssetWriter>,
    pub input: Retained<AVAssetWriterInput>,
    pub adaptor: Retained<AVAssetWriterInputPixelBufferAdaptor>,
}

impl Writer {
    /// 書き始める。`is_live` は、撮りながら書くか。
    pub fn new(
        file: &Path,
        (width, height): (u32, u32),
        rate: u32,
        is_live: bool,
    ) -> Result<Self, Trouble> {
        let number = |value: f64| -> Retained<AnyObject> { NSNumber::new_f64(value).into() };
        let text = |value: Option<&'static NSString>| -> Retained<AnyObject> {
            value.map_or_else(
                || NSString::new().into(),
                |value| NSString::to_owned(value).into(),
            )
        };
        let pixels = f64::from(width) * f64::from(height);
        let path = file.to_str().ok_or(Trouble::NotWritten)?;

        // SAFETY: 設定の値は、キーが求める型に合わせてある。
        unsafe {
            let compression = dictionary(&[
                (
                    AVVideoAverageBitRateKey,
                    number((pixels * f64::from(rate) * BITS_PER_PIXEL).round()),
                ),
                (AVVideoExpectedSourceFrameRateKey, number(f64::from(rate))),
                (AVVideoMaxKeyFrameIntervalDurationKey, number(5.0)),
                (
                    AVVideoAllowFrameReorderingKey,
                    NSNumber::new_bool(false).into(),
                ),
                (
                    AVVideoProfileLevelKey,
                    text(AVVideoProfileLevelH264HighAutoLevel),
                ),
            ]);
            let settings = dictionary(&[
                (AVVideoCodecKey, text(AVVideoCodecTypeH264)),
                (AVVideoWidthKey, number(f64::from(width))),
                (AVVideoHeightKey, number(f64::from(height))),
                (AVVideoCompressionPropertiesKey, compression.into()),
            ]);
            let (Some(mp4), Some(video)) = (AVFileTypeMPEG4, AVMediaTypeVideo) else {
                return Err(Trouble::Unsupported);
            };
            let url = NSURL::fileURLWithPath(&NSString::from_str(path));
            let writer = AVAssetWriter::assetWriterWithURL_fileType_error(&url, mp4)
                .map_err(|error| describe(Some(&error)))?;
            // Web で開いたときに、全部を読み終わる前から再生できるようにする。
            writer.setShouldOptimizeForNetworkUse(true);
            let input = AVAssetWriterInput::assetWriterInputWithMediaType_outputSettings(
                video,
                Some(&settings),
            );
            input.setExpectsMediaDataInRealTime(is_live);
            // 自分で画像を作るときに、`pixelBufferPool` から取り出す形。
            let format = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
            let buffers = dictionary(&[
                (
                    Some(key(kCVPixelBufferPixelFormatTypeKey)),
                    NSNumber::new_u32(format).into(),
                ),
                (
                    Some(key(kCVPixelBufferWidthKey)),
                    NSNumber::new_u32(width).into(),
                ),
                (
                    Some(key(kCVPixelBufferHeightKey)),
                    NSNumber::new_u32(height).into(),
                ),
            ]);
            let buffers = (!is_live).then_some(&*buffers);
            let adaptor = AVAssetWriterInputPixelBufferAdaptor::assetWriterInputPixelBufferAdaptorWithAssetWriterInput_sourcePixelBufferAttributes(&input, buffers);
            if !writer.canAddInput(&input) {
                return Err(Trouble::Unsupported);
            }
            writer.addInput(&input);
            if !writer.startWriting() {
                return Err(describe(writer.error().as_deref()));
            }
            Ok(Self {
                writer,
                input,
                adaptor,
            })
        }
    }
}
