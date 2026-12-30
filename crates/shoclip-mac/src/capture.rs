//! 画面の範囲を撮って、H.264 の MP4 に書く。
//!
//! 届いた画像をそのまま書くので、フレームの間隔は画面の変わり方で変わる。画面が止まっている間も
//! `HEARTBEAT` ごとに同じ画像を書き、間隔が空きすぎて再生できないアプリが出ないようにする。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained, DispatchTime};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_app_kit::NSNormalWindowLevel;
use objc2_av_foundation::{
    AVAssetWriter, AVAssetWriterInput, AVAssetWriterInputPixelBufferAdaptor, AVAssetWriterStatus,
    AVFileTypeMPEG4, AVMediaTypeVideo, AVVideoAllowFrameReorderingKey, AVVideoAverageBitRateKey,
    AVVideoCodecKey, AVVideoCodecTypeH264, AVVideoCompressionPropertiesKey,
    AVVideoExpectedSourceFrameRateKey, AVVideoHeightKey, AVVideoMaxKeyFrameIntervalDurationKey,
    AVVideoProfileLevelH264HighAutoLevel, AVVideoProfileLevelKey, AVVideoWidthKey,
};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::kCGColorSpaceITUR_709;
use objc2_core_media::{CMClock, CMSampleBuffer, CMTime};
use objc2_core_video::{CVImageBuffer, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange};
use objc2_foundation::{
    NSArray, NSDictionary, NSError, NSNumber, NSObject, NSObjectProtocol, NSString, NSURL,
};
use objc2_screen_capture_kit::{
    SCContentFilter, SCFrameStatus, SCRunningApplication, SCShareableContent, SCStream,
    SCStreamConfiguration, SCStreamDelegate, SCStreamFrameInfoStatus, SCStreamOutput,
    SCStreamOutputType, SCWindow,
};
use shoclip_core::geometry::{Frame, Rect};
use shoclip_core::trouble::Trouble;

use crate::dictionary::dictionary;

const HEARTBEAT: f64 = 0.5;
/// 1ピクセルの1フレームに使う量の目安（ビット）。画面の録画はほとんど動かないので、実際はずっと小さくなる。
const BITS_PER_PIXEL: f64 = 0.1;
/// 許可の確認などで、撮り始めの返事が来ないことがある。
const START_LIMIT: Duration = Duration::from_secs(10);
const STOP_LIMIT: Duration = Duration::from_secs(3);
const FINISH_LIMIT: Duration = Duration::from_secs(60);

/// 撮る画面、範囲、書き先。
#[derive(Debug, Clone)]
pub struct Shot {
    pub display: u32,
    pub frame: Frame,
    pub rate: u32,
    /// まだないファイル
    pub file: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Take {
    pub seconds: f64,
}

#[derive(Debug, Clone)]
pub enum Notice {
    /// 最初の1枚が撮れた
    Started,
    /// 書き終わったか、書けなかった。最初の1回だけを使う
    Ended(Result<Take, Trouble>),
}

/// 撮っている最中の録画。
pub struct Recording(Arc<Shared>);

struct Shared {
    shot: Shot,
    /// 撮った画像と、下の `Work` を触る処理は、すべてここで順に動かす
    queue: DispatchRetained<DispatchQueue>,
    work: Mutex<Held<Work>>,
    notify: Box<dyn Fn(Notice) + Send + Sync>,
}

/// Objective-C のオブジェクトを、別のスレッドへ渡す。
pub(crate) struct Held<T>(pub T);
// SAFETY: 渡した側はもう使わない。録画では `Shared::queue` の上で、`work` を借りた1つの処理だけが使う。
unsafe impl<T> Send for Held<T> {}

#[derive(Default)]
struct Work {
    parts: Option<Parts>,
    /// 最初と最後に書いた時刻
    first: Option<CMTime>,
    last: Option<(CFRetained<CVImageBuffer>, CMTime)>,
    phase: Phase,
    /// 撮りたい範囲と、ScreenCaptureKit に頼んで受け入れられた範囲
    wanted: Option<Rect>,
    used: Option<Rect>,
    /// 範囲を変えるように頼み、返事を待っている
    is_moving: bool,
}

struct Parts {
    stream: Retained<SCStream>,
    writer: Retained<AVAssetWriter>,
    input: Retained<AVAssetWriterInput>,
    adaptor: Retained<AVAssetWriterInputPixelBufferAdaptor>,
    /// `stream` は弱い参照しか持たない
    _output: Retained<Output>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Phase {
    #[default]
    Running,
    /// 止めるように頼み、返事を待っている
    Stopping,
    /// ファイルを閉じている、または閉じ終わった
    Closed,
}

/// 撮り始める。知らせは、専用のスレッドから届く。
#[must_use]
pub fn start(shot: Shot, notify: impl Fn(Notice) + Send + Sync + 'static) -> Recording {
    let shared = Arc::new(Shared {
        shot,
        queue: DispatchQueue::new("app.product.shoclip.capture", None),
        work: Mutex::new(Held(Work::default())),
        notify: Box::new(notify),
    });

    let asking = shared.clone();
    let found = RcBlock::new(
        move |content: *mut SCShareableContent, error: *mut NSError| {
            // SAFETY: 渡されるのは、有効なオブジェクトか null。
            let (content, error) = unsafe { (Retained::retain(content), error.as_ref()) };
            let content = content.map(Held).ok_or_else(|| describe(error));
            let shared = asking.clone();
            asking.queue.exec_async(move || match content {
                Ok(content) => shared.begin(&{ content }.0),
                Err(error) => shared.fail(error),
            });
        },
    );
    // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
    unsafe {
        SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(
            false, false, &found,
        );
    }

    let waiting = shared.clone();
    shared.after(START_LIMIT, move || {
        if waiting.work().0.first.is_none() {
            waiting.fail(Trouble::NoPicture);
        }
    });
    Recording(shared)
}

impl Recording {
    /// 止める。書き終わると `Notice::Ended` が届く。
    pub fn stop(&self) {
        let shared = self.0.clone();
        self.0.queue.exec_async(move || shared.stop());
    }

    /// 撮る場所を変える。大きさは変えられない。
    pub fn move_to(&self, x: f64, y: f64) {
        let shared = self.0.clone();
        self.0.queue.exec_async(move || {
            let source = shared.shot.frame.source;
            shared.work().0.wanted = Some(Rect { x, y, ..source });
            shared.follow();
        });
    }
}

impl Shared {
    fn work(&self) -> MutexGuard<'_, Held<Work>> {
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn after(&self, wait: Duration, run: impl FnOnce() + Send + 'static) {
        if let Ok(when) = DispatchTime::try_from(wait) {
            let _ = self.queue.after(when, run);
        }
    }

    fn begin(self: &Arc<Self>, content: &SCShareableContent) {
        if self.work().0.phase != Phase::Running {
            return;
        }
        let parts = match self.build(content) {
            Ok(parts) => parts,
            Err(error) => return self.fail(error),
        };
        let stream = parts.stream.clone();
        self.work().0.parts = Some(parts);

        let shared = self.clone();
        let started = RcBlock::new(move |error: *mut NSError| {
            // SAFETY: 渡されるのは、有効なオブジェクトか null。
            if let Some(error) = unsafe { error.as_ref() } {
                let (failing, error) = (shared.clone(), describe(Some(error)));
                shared.queue.exec_async(move || failing.fail(error));
            }
        });
        // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
        unsafe { stream.startCaptureWithCompletionHandler(Some(&started)) };
    }

    fn build(self: &Arc<Self>, content: &SCShareableContent) -> Result<Parts, Trouble> {
        let shot = &self.shot;
        let stream_of = |output: &Output| {
            // SAFETY: どれも、今の画面の一覧から取った有効なオブジェクトを渡す。
            unsafe {
                let filter = everything_but_overlays(content, shot.display)?;
                let stream = SCStream::initWithFilter_configuration_delegate(
                    SCStream::alloc(),
                    &filter,
                    &configuration(shot, shot.frame.source),
                    Some(ProtocolObject::from_ref(output)),
                );
                stream
                    .addStreamOutput_type_sampleHandlerQueue_error(
                        ProtocolObject::from_ref(output),
                        SCStreamOutputType::Screen,
                        Some(&self.queue),
                    )
                    .map_err(|error| describe(Some(&error)))?;
                Ok::<_, Trouble>(stream)
            }
        };
        let output = Output::new(Arc::downgrade(self));
        let stream = stream_of(&output)?;
        let (writer, input, adaptor) = writer(shot)?;
        Ok(Parts {
            stream,
            writer,
            input,
            adaptor,
            _output: output,
        })
    }

    /// 撮る場所を、頼まれた所に合わせる。前の返事を待つ間に何度動かされても、次に頼むのは最後の場所だけにする。
    ///
    /// 断られたら、次の画像が届いたときに頼み直す。
    fn follow(self: &Arc<Self>) {
        let mut guard = self.work();
        let work = &mut guard.0;
        // 撮り始める前に頼むと、断られることがある。
        let can_move = work.phase == Phase::Running && work.first.is_some() && !work.is_moving;
        let (Some(wanted), Some(parts)) = (work.wanted, &work.parts) else {
            return;
        };
        if !can_move || work.used == Some(wanted) {
            return;
        }
        let stream = parts.stream.clone();
        work.is_moving = true;
        drop(guard);

        let shared = self.clone();
        let moved = RcBlock::new(move |error: *mut NSError| {
            let (shared, is_moved) = (shared.clone(), error.is_null());
            shared.clone().queue.exec_async(move || {
                let mut guard = shared.work();
                guard.0.is_moving = false;
                if is_moved {
                    guard.0.used = Some(wanted);
                    drop(guard);
                    shared.follow();
                }
            });
        });
        let configuration = configuration(&self.shot, wanted);
        // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
        unsafe {
            stream.updateConfiguration_completionHandler(&configuration, Some(&moved));
        }
    }

    /// 画像が1枚届いた。
    fn receive(self: &Arc<Self>, sample: &CMSampleBuffer) {
        let mut guard = self.work();
        let work = &mut guard.0;
        if work.phase == Phase::Closed {
            return;
        }
        // SAFETY: 届いた画像は、この関数の間は有効。
        let (time, image) = unsafe { (sample.presentation_time_stamp(), sample.image_buffer()) };
        let image = match (status(sample), image) {
            (Some(SCFrameStatus::Complete), Some(image)) => image,
            (Some(SCFrameStatus::Idle), _) => match &work.last {
                Some((image, last)) if since(*last, time) >= HEARTBEAT => image.clone(),
                _ => return,
            },
            _ => return,
        };
        let is_first = work.first.is_none();
        let is_written = work.write(image, time);
        drop(guard);

        match is_written {
            Ok(()) if is_first => (self.notify)(Notice::Started),
            Ok(()) => {}
            Err(error) => return self.fail(error),
        }
        self.follow();
    }

    fn stop(self: &Arc<Self>) {
        let mut guard = self.work();
        let work = &mut guard.0;
        if work.phase != Phase::Running {
            return;
        }
        work.phase = Phase::Stopping;
        let Some(stream) = work.parts.as_ref().map(|parts| parts.stream.clone()) else {
            drop(guard);
            return self.close();
        };
        drop(guard);

        let shared = self.clone();
        let stopped = RcBlock::new(move |_: *mut NSError| {
            // 止め損ねても、撮れたところまでは書き終える。
            let closing = shared.clone();
            shared.queue.exec_async(move || closing.close());
        });
        // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
        unsafe { stream.stopCaptureWithCompletionHandler(Some(&stopped)) };
        let waiting = self.clone();
        self.after(STOP_LIMIT, move || waiting.close());
    }

    /// 撮れたところまでを書き終える。
    fn close(self: &Arc<Self>) {
        let mut guard = self.work();
        let work = &mut guard.0;
        if work.phase == Phase::Closed {
            return;
        }
        work.phase = Phase::Closed;
        let (Some(first), Some((image, last)), Some(parts)) =
            (work.first, work.last.take(), work.parts.take())
        else {
            work.discard();
            drop(guard);
            return self.lose(Trouble::NoPicture);
        };
        drop(guard);

        // SAFETY: 書き始めた後で、まだ閉じていない。時刻は最後に書いたものより後にする。
        let seconds = unsafe {
            let end = CMClock::host_time_clock().time();
            if since(last, end) > 0.0 {
                // 止まった画面の最後の1枚にも、止めるまでの長さを持たせる。
                if parts.input.isReadyForMoreMediaData() {
                    parts
                        .adaptor
                        .appendPixelBuffer_withPresentationTime(&image, end);
                }
                parts.input.markAsFinished();
                parts.writer.endSessionAtSourceTime(end);
                since(first, end)
            } else {
                parts.input.markAsFinished();
                since(first, last)
            }
        };
        let (shared, writer) = (self.clone(), Held(parts.writer.clone()));
        let finished = RcBlock::new(move || {
            let writer = &writer;
            // SAFETY: 書き終わりの知らせの中なので、ほかでは使っていない。
            let (status, error) = unsafe { (writer.0.status(), writer.0.error()) };
            if status == AVAssetWriterStatus::Completed {
                (shared.notify)(Notice::Ended(Ok(Take { seconds })));
            } else {
                shared.lose(describe(error.as_deref()));
            }
        });
        // SAFETY: ブロックは、呼ばれるまで AVFoundation が持つ。
        unsafe { parts.writer.finishWritingWithCompletionHandler(&finished) };
        // 書き終わった後に届いても、受け取る側が捨てる。
        let waiting = self.clone();
        self.after(FINISH_LIMIT, move || {
            (waiting.notify)(Notice::Ended(Err(Trouble::NotWritten)));
        });
    }

    /// 書き続けられないので、捨てて終わる。
    fn fail(&self, error: Trouble) {
        let mut guard = self.work();
        if guard.0.phase == Phase::Closed {
            return;
        }
        guard.0.phase = Phase::Closed;
        guard.0.discard();
        drop(guard);
        self.lose(error);
    }

    /// 使えないファイルを片付けて、撮れなかったことを知らせる。
    fn lose(&self, error: Trouble) {
        remove(&self.shot.file);
        (self.notify)(Notice::Ended(Err(error)));
    }
}

impl Work {
    fn write(&mut self, image: CFRetained<CVImageBuffer>, time: CMTime) -> Result<(), Trouble> {
        let Some(parts) = &self.parts else {
            return Ok(());
        };
        if self
            .last
            .as_ref()
            .is_some_and(|(_, last)| since(*last, time) <= 0.0)
        {
            return Ok(());
        }
        // SAFETY: 書き始めた後で、まだ閉じていない。時刻は進む一方。
        unsafe {
            if self.first.is_none() {
                parts.writer.startSessionAtSourceTime(time);
                self.first = Some(time);
            }
            // 書き込みが追いつかないときは、この1枚を飛ばす。画面がこのまま止まれば、後の書き足しで入る。
            if parts.input.isReadyForMoreMediaData() {
                if !parts
                    .adaptor
                    .appendPixelBuffer_withPresentationTime(&image, time)
                {
                    return Err(describe(parts.writer.error().as_deref()));
                }
                self.last = Some((image, time));
            } else {
                let written = self.last.as_ref().map_or(time, |(_, last)| *last);
                self.last = Some((image, written));
            }
        }
        Ok(())
    }

    fn discard(&mut self) {
        self.last = None;
        if let Some(parts) = self.parts.take() {
            // SAFETY: どちらも、すでに終わっていても呼べる。
            unsafe {
                parts.stream.stopCaptureWithCompletionHandler(None);
                if parts.writer.status() == AVAssetWriterStatus::Writing {
                    parts.writer.cancelWriting();
                }
            }
        }
    }
}

/// 書きかけの動画を消す。書き込みに失敗した AVFoundation は、`<名前>.sb-…` も残す。
fn remove(file: &Path) {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let other = entry.file_name();
        let other = other.to_string_lossy();
        if other == name || other.starts_with(&format!("{name}.sb-")) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// `display` に見えているもの。撮るために重ねた自分の窓（選択画面、枠、停止ボタン、知らせ）は外す。
pub(crate) fn everything_but_overlays(
    content: &SCShareableContent,
    display: u32,
) -> Result<Retained<SCContentFilter>, Trouble> {
    // SAFETY: どれも、今の画面の一覧から取った有効なオブジェクトを渡す。
    unsafe {
        let displays = content.displays();
        let display = displays
            .iter()
            .find(|one| one.displayID() == display)
            .ok_or(Trouble::NoScreen)?;
        Ok(
            SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(
                SCContentFilter::alloc(),
                &display,
                &own_application(content),
                &own_windows(content),
            ),
        )
    }
}

/// 設定など、ほかのアプリの窓と同じ高さに出す自分の窓。重ねて出すものは、どれもこれより手前にある。
///
/// 重ねて出す窓も、画面に出るまでは同じ高さとして載る。数えると、枠や停止ボタンが映る。
fn own_windows(content: &SCShareableContent) -> Retained<NSArray<SCWindow>> {
    let own = i32::try_from(std::process::id()).unwrap_or(0);
    // SAFETY: 今の画面の一覧から取った、有効なオブジェクトだけを使う。
    unsafe {
        let all = content.windows();
        let is_own = |window: &Retained<SCWindow>| {
            window.isOnScreen()
                && window.windowLayer() == NSNormalWindowLevel
                && window
                    .owningApplication()
                    .is_some_and(|app| app.processID() == own)
        };
        NSArray::from_retained_slice(&all.iter().filter(is_own).collect::<Vec<_>>())
    }
}

fn own_application(content: &SCShareableContent) -> Retained<NSArray<SCRunningApplication>> {
    let own = i32::try_from(std::process::id()).unwrap_or(0);
    // SAFETY: 今の画面の一覧から取った、有効なオブジェクトだけを使う。
    unsafe {
        let all = content.applications();
        let own: Vec<_> = all.iter().filter(|one| one.processID() == own).collect();
        NSArray::from_retained_slice(&own)
    }
}

fn configuration(shot: &Shot, source: Rect) -> Retained<SCStreamConfiguration> {
    let Frame { width, height, .. } = shot.frame;
    // SAFETY: 値はどれも、範囲の中にある数。
    unsafe {
        let configuration = SCStreamConfiguration::new();
        configuration.setSourceRect(CGRect::new(
            CGPoint::new(source.x, source.y),
            CGSize::new(source.width, source.height),
        ));
        configuration.setWidth(width as usize);
        configuration.setHeight(height as usize);
        // 偶数に丸めたときの1ピクセルに満たないずれで、黒い帯を付けない。
        configuration.setPreservesAspectRatio(false);
        configuration.setMinimumFrameInterval(CMTime::new(1, rate(shot.rate)));
        configuration.setPixelFormat(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange);
        configuration.setColorSpaceName(kCGColorSpaceITUR_709);
        configuration.setShowsCursor(true);
        configuration.setQueueDepth(6);
        configuration
    }
}

type Writer = (
    Retained<AVAssetWriter>,
    Retained<AVAssetWriterInput>,
    Retained<AVAssetWriterInputPixelBufferAdaptor>,
);

fn writer(shot: &Shot) -> Result<Writer, Trouble> {
    let (width, height) = (shot.frame.width, shot.frame.height);
    let number = |value: f64| -> Retained<AnyObject> { NSNumber::new_f64(value).into() };
    let text = |value: Option<&'static NSString>| -> Retained<AnyObject> {
        value.map_or_else(
            || NSString::new().into(),
            |value| NSString::to_owned(value).into(),
        )
    };
    let pixels = f64::from(width) * f64::from(height);
    let path = shot.file.to_str().ok_or(Trouble::NotWritten)?;

    // SAFETY: 設定の値は、キーが求める型に合わせてある。
    unsafe {
        let compression = dictionary(&[
            (
                AVVideoAverageBitRateKey,
                number((pixels * f64::from(shot.rate) * BITS_PER_PIXEL).round()),
            ),
            (
                AVVideoExpectedSourceFrameRateKey,
                number(f64::from(shot.rate)),
            ),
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
        input.setExpectsMediaDataInRealTime(true);
        let adaptor = AVAssetWriterInputPixelBufferAdaptor::assetWriterInputPixelBufferAdaptorWithAssetWriterInput_sourcePixelBufferAttributes(&input, None);
        if !writer.canAddInput(&input) {
            return Err(Trouble::Unsupported);
        }
        writer.addInput(&input);
        if !writer.startWriting() {
            return Err(describe(writer.error().as_deref()));
        }
        Ok((writer, input, adaptor))
    }
}

fn rate(rate: u32) -> i32 {
    i32::try_from(rate).unwrap_or(30)
}

/// 秒数。`to` のほうが前なら負になる。
fn since(from: CMTime, to: CMTime) -> f64 {
    // SAFETY: 値だけの計算。
    unsafe { to.subtract(from).seconds() }
}

fn status(sample: &CMSampleBuffer) -> Option<SCFrameStatus> {
    // SAFETY: ScreenCaptureKit は、画像ごとに `NSDictionary` を1つ付ける。
    unsafe {
        let attachments = sample.sample_attachments_array(false)?;
        let attachments = &*std::ptr::from_ref(&*attachments)
            .cast::<NSArray<NSDictionary<NSString, AnyObject>>>();
        let status = attachments
            .firstObject()?
            .objectForKey(SCStreamFrameInfoStatus)?;
        let status = status.downcast::<NSNumber>().ok()?;
        Some(SCFrameStatus(status.integerValue()))
    }
}

pub(crate) fn describe(error: Option<&NSError>) -> Trouble {
    error.map_or(Trouble::NoPicture, |error| {
        let text = error.localizedDescription();
        Trouble::Os(format!("{text} ({} {})", error.domain(), error.code()))
    })
}

define_class!(
    // SAFETY: `NSObject` に継承の決まりはなく、`Drop` も実装しない。
    #[unsafe(super(NSObject))]
    #[name = "ShoClipOutput"]
    #[ivars = Weak<Shared>]
    struct Output;

    unsafe impl NSObjectProtocol for Output {}

    unsafe impl SCStreamOutput for Output {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn received(&self, _stream: &SCStream, sample: &CMSampleBuffer, _kind: SCStreamOutputType) {
            if let Some(shared) = self.ivars().upgrade() {
                shared.receive(sample);
            }
        }
    }

    unsafe impl SCStreamDelegate for Output {
        /// ディスプレイを抜いた、macOS のメニューから共有を止めたなど。撮れたところまでを残す。
        #[unsafe(method(stream:didStopWithError:))]
        fn stopped(&self, _stream: &SCStream, _error: &NSError) {
            if let Some(shared) = self.ivars().upgrade() {
                let closing = shared.clone();
                shared.queue.exec_async(move || closing.close());
            }
        }
    }
);

impl Output {
    fn new(shared: Weak<Shared>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(shared);
        // SAFETY: `NSObject` の `init` を呼ぶだけ。
        unsafe { msg_send![super(this), init] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_recording_leaves_no_files() {
        let root = tempfile::tempdir().unwrap();
        for name in ["1.mp4", "1.mp4.sb-abc", "11.mp4", "2.mp4"] {
            fs::write(root.path().join(name), "").unwrap();
        }
        remove(&root.path().join("1.mp4"));

        let entries = fs::read_dir(root.path()).unwrap().flatten();
        let mut left: Vec<_> = entries.map(|one| one.file_name()).collect();
        left.sort();
        assert_eq!(left, ["11.mp4", "2.mp4"]);
    }
}
