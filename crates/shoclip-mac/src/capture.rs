//! 画面の範囲を撮って、H.264 の MP4 に書く。
//!
//! 届いた画像をそのまま書くので、フレームの間隔は画面の変わり方で変わる。画面が止まっている間も
//! `HEARTBEAT` ごとに同じ画像を書き、間隔が空きすぎて再生できないアプリが出ないようにする。
//!
//! MP4 の大きさは途中で変えられない。範囲の大きさを変えたら、次のファイルに続きを書く。撮り終えた後に
//! `join` でまとめる。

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
use objc2_av_foundation::AVAssetWriterStatus;
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::kCGColorSpaceITUR_709;
use objc2_core_media::{CMClock, CMSampleBuffer, CMTime};
use objc2_core_video::{
    CVImageBuffer, CVPixelBufferGetHeight, CVPixelBufferGetWidth,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_foundation::{
    NSArray, NSDictionary, NSError, NSNumber, NSObject, NSObjectProtocol, NSString,
};
use objc2_screen_capture_kit::{
    SCContentFilter, SCFrameStatus, SCRunningApplication, SCShareableContent, SCStream,
    SCStreamConfiguration, SCStreamDelegate, SCStreamFrameInfoStatus, SCStreamOutput,
    SCStreamOutputType, SCWindow,
};
use shoclip_core::geometry::{Frame, Point, Rect, frame};
use shoclip_core::trouble::Trouble;

use crate::writer::Writer;

const HEARTBEAT: f64 = 0.5;
/// 許可の確認などで、撮り始めの返事が来ないことがある。
const START_LIMIT: Duration = Duration::from_secs(10);
const STOP_LIMIT: Duration = Duration::from_secs(3);
const FINISH_LIMIT: Duration = Duration::from_secs(60);

/// 撮る画面、範囲、書き先。
#[derive(Debug, Clone)]
pub struct Shot {
    pub display: u32,
    pub frame: Frame,
    /// 1ポイントのピクセル数
    pub scale: f64,
    pub rate: u32,
    /// まだないファイル
    pub file: PathBuf,
}

/// 撮れたもの。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Take {
    pub seconds: f64,
    /// 撮った順。範囲の大きさを変えなければ1つ
    pub parts: Vec<Part>,
}

/// 同じ大きさで撮り続けた分。
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub file: PathBuf,
    /// 範囲の大きさと、ほかの分との位置の関係（ポイント）。範囲ごと動かした分は含まない
    pub place: Rect,
    /// 全体の中で始まる時刻（秒）
    pub began: f64,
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

struct Work {
    parts: Option<Parts>,
    /// 今書いているファイル
    reel: Option<Reel>,
    /// 書き終えたか、閉じている途中の分
    done: Vec<Part>,
    /// 閉じている途中のファイルの数
    closing: usize,
    /// 全部の長さ。最後のファイルを閉じ始めたら決まる
    seconds: Option<f64>,
    /// 最初と最後に書いた時刻
    first: Option<CMTime>,
    last: Option<(CFRetained<CVImageBuffer>, CMTime)>,
    phase: Phase,
    /// 撮りたい範囲と、ScreenCaptureKit に受け入れられた範囲
    wanted: View,
    used: View,
    /// 範囲を変えるように頼み、返事を待っている
    asked: Option<View>,
}

/// 撮る範囲。
#[derive(Debug, Clone, Copy, PartialEq)]
struct View {
    frame: Frame,
    /// 大きさを変えるたびに増える番号
    turn: usize,
    /// 左上の位置。大きさを変えたときだけずれ、範囲ごと動かしてもそのまま
    at: Point,
}

impl View {
    /// この範囲を撮った画像か。
    fn fits(&self, image: &CVImageBuffer) -> bool {
        let (width, height) = (CVPixelBufferGetWidth(image), CVPixelBufferGetHeight(image));
        (width, height) == (self.frame.width as usize, self.frame.height as usize)
    }
}

struct Parts {
    stream: Retained<SCStream>,
    /// `stream` は弱い参照しか持たない
    _output: Retained<Output>,
}

/// 書いている途中のファイル。
struct Reel {
    file: PathBuf,
    writer: Writer,
    view: View,
    /// 最初に書いた時刻
    began: Option<CMTime>,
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
        queue: DispatchQueue::new("app.product.shoclip.capture", None),
        work: Mutex::new(Held(Work::new(shot.frame))),
        shot,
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

    /// 撮る場所を変える。
    pub fn move_to(&self, x: f64, y: f64) {
        self.change(move |wanted, _| {
            let source = &mut wanted.frame.source;
            (source.x, source.y) = (x, y);
        });
    }

    /// 撮る場所と大きさを変える。
    pub fn resize_to(&self, region: Rect) {
        self.change(move |wanted, scale| {
            let old = wanted.frame.source;
            wanted.frame = frame(region, scale);
            wanted.turn += 1;
            wanted.at.x += region.x - old.x;
            wanted.at.y += region.y - old.y;
        });
    }

    fn change(&self, change: impl FnOnce(&mut View, f64) + Send + 'static) {
        let shared = self.0.clone();
        self.0.queue.exec_async(move || {
            change(&mut shared.work().0.wanted, shared.shot.scale);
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
        let view = self.work().0.used;
        let built = self
            .build(content)
            .and_then(|parts| Ok((parts, self.reel(view)?)));
        let (parts, reel) = match built {
            Ok(built) => built,
            Err(error) => return self.fail(error),
        };
        let stream = parts.stream.clone();
        let mut guard = self.work();
        guard.0.parts = Some(parts);
        guard.0.reel = Some(reel);
        drop(guard);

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
                    &configuration(shot, shot.frame),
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
        Ok(Parts {
            stream,
            _output: output,
        })
    }

    /// `view` を書くファイルを作る。
    fn reel(&self, view: View) -> Result<Reel, Trouble> {
        let first = &self.shot.file;
        let file = match view.turn {
            0 => first.clone(),
            turn => first.with_extension(format!("{turn}.mp4")),
        };
        let size = (view.frame.width, view.frame.height);
        Ok(Reel {
            writer: Writer::new(&file, size, self.shot.rate, true)?,
            file,
            view,
            began: None,
        })
    }

    /// 撮る場所を、頼まれた所に合わせる。前の返事を待つ間に何度動かされても、次に頼むのは最後の場所だけにする。
    ///
    /// 断られたら、次の画像が届いたときに頼み直す。
    fn follow(self: &Arc<Self>) {
        let mut guard = self.work();
        let work = &mut guard.0;
        // 撮り始める前に頼むと、断られることがある。
        let can_move = work.phase == Phase::Running && work.first.is_some() && work.asked.is_none();
        let (wanted, Some(parts)) = (work.wanted, &work.parts) else {
            return;
        };
        if !can_move || work.used == wanted {
            return;
        }
        let stream = parts.stream.clone();
        work.asked = Some(wanted);
        drop(guard);

        let shared = self.clone();
        let moved = RcBlock::new(move |error: *mut NSError| {
            let (shared, is_moved) = (shared.clone(), error.is_null());
            shared.clone().queue.exec_async(move || {
                let mut guard = shared.work();
                guard.0.asked = None;
                if is_moved {
                    guard.0.used = wanted;
                    drop(guard);
                    shared.follow();
                }
            });
        });
        let configuration = configuration(&self.shot, wanted.frame);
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
        let mut next = None;
        let image = match (status(sample), image) {
            (Some(SCFrameStatus::Complete), Some(image)) => {
                let Some(view) = work.view_of(&image) else {
                    return;
                };
                next = Some(view).filter(|view| Some(view.turn) != work.turn());
                image
            }
            (Some(SCFrameStatus::Idle), _) => match &work.last {
                Some((image, last)) if since(*last, time) >= HEARTBEAT => image.clone(),
                _ => return,
            },
            _ => return,
        };
        let is_first = work.first.is_none();
        let is_written = match next {
            Some(view) => self.reel(view).and_then(|reel| {
                self.turn(work, reel, time);
                work.write(image, time)
            }),
            None => work.write(image, time),
        };
        drop(guard);

        match is_written {
            Ok(()) if is_first => (self.notify)(Notice::Started),
            Ok(()) => {}
            Err(error) => return self.fail(error),
        }
        self.follow();
    }

    /// 今のファイルを `time` までで閉じて、`next` に続ける。
    fn turn(self: &Arc<Self>, work: &mut Work, next: Reel, time: CMTime) {
        work.last = None;
        if let Some(old) = work.reel.replace(next) {
            self.put_away(work, old, time);
        }
    }

    /// `reel` を `end` までで閉じる。全部を閉じ終わると、知らせが届く。
    fn put_away(self: &Arc<Self>, work: &mut Work, reel: Reel, end: CMTime) {
        let (Some(first), Some(began)) = (work.first, reel.began) else {
            return;
        };
        let source = reel.view.frame.source;
        let Point { x, y } = reel.view.at;
        work.done.push(Part {
            file: reel.file,
            place: Rect { x, y, ..source },
            began: since(first, began),
        });
        work.closing += 1;
        let Writer { writer, input, .. } = reel.writer;
        // SAFETY: 書き始めた後で、まだ閉じていない。`end` は、最後に書いた時刻より前にならない。
        unsafe {
            input.markAsFinished();
            writer.endSessionAtSourceTime(end);
        }
        let (shared, held) = (self.clone(), Held(writer.clone()));
        let finished = RcBlock::new(move || {
            let writer = &held;
            // SAFETY: 書き終わりの知らせの中なので、ほかでは使っていない。
            let (status, error) = unsafe { (writer.0.status(), writer.0.error()) };
            let result = if status == AVAssetWriterStatus::Completed {
                Ok(())
            } else {
                Err(describe(error.as_deref()))
            };
            let telling = shared.clone();
            shared.queue.exec_async(move || telling.closed(result));
        });
        // SAFETY: ブロックは、呼ばれるまで AVFoundation が持つ。
        unsafe { writer.finishWritingWithCompletionHandler(&finished) };
    }

    /// ファイルを1つ閉じ終わった。
    fn closed(&self, result: Result<(), Trouble>) {
        if let Err(error) = result {
            // 途中の分を書けなければ、続きも撮らない。
            let mut guard = self.work();
            guard.0.phase = Phase::Closed;
            guard.0.discard();
            drop(guard);
            return self.lose(error);
        }
        let mut guard = self.work();
        let work = &mut guard.0;
        work.closing -= 1;
        if let (0, Some(seconds)) = (work.closing, work.seconds) {
            let parts = std::mem::take(&mut work.done);
            drop(guard);
            (self.notify)(Notice::Ended(Ok(Take { seconds, parts })));
        }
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
        let (Some(first), Some((image, last)), Some(reel)) =
            (work.first, work.last.take(), work.reel.take())
        else {
            work.discard();
            drop(guard);
            return self.lose(Trouble::NoPicture);
        };
        work.parts = None;
        // SAFETY: 時計を読むだけ。
        let now = unsafe { CMClock::host_time_clock().time() };
        let end = if since(last, now) > 0.0 {
            let Writer { input, adaptor, .. } = &reel.writer;
            // 止まった画面の最後の1枚にも、止めるまでの長さを持たせる。
            // SAFETY: 書き始めた後で、まだ閉じていない。時刻は最後に書いたものより後にする。
            unsafe {
                if input.isReadyForMoreMediaData() {
                    adaptor.appendPixelBuffer_withPresentationTime(&image, now);
                }
            }
            now
        } else {
            last
        };
        work.seconds = Some(since(first, end));
        self.put_away(work, reel, end);
        drop(guard);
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
    const fn new(frame: Frame) -> Self {
        let view = View {
            frame,
            turn: 0,
            at: Point { x: 0.0, y: 0.0 },
        };
        Self {
            parts: None,
            reel: None,
            done: Vec::new(),
            closing: 0,
            seconds: None,
            first: None,
            last: None,
            phase: Phase::Running,
            wanted: view,
            used: view,
            asked: None,
        }
    }

    fn turn(&self) -> Option<usize> {
        self.reel.as_ref().map(|reel| reel.view.turn)
    }

    /// `image` に写っている範囲。変えるように頼んだ範囲の画像は、受け入れた返事より先に届くことがある。
    fn view_of(&self, image: &CVImageBuffer) -> Option<View> {
        let views = [Some(self.used), self.asked];
        views.into_iter().flatten().find(|view| view.fits(image))
    }

    fn write(&mut self, image: CFRetained<CVImageBuffer>, time: CMTime) -> Result<(), Trouble> {
        let Some(reel) = &mut self.reel else {
            return Ok(());
        };
        let Writer {
            writer,
            input,
            adaptor,
        } = &reel.writer;
        if self
            .last
            .as_ref()
            .is_some_and(|(_, last)| since(*last, time) <= 0.0)
        {
            return Ok(());
        }
        // SAFETY: 書き始めた後で、まだ閉じていない。時刻は進む一方。
        unsafe {
            if reel.began.is_none() {
                writer.startSessionAtSourceTime(time);
                reel.began = Some(time);
            }
            self.first.get_or_insert(time);
            // 書き込みが追いつかないときは、この1枚を飛ばす。画面がこのまま止まれば、後の書き足しで入る。
            if input.isReadyForMoreMediaData() {
                if !adaptor.appendPixelBuffer_withPresentationTime(&image, time) {
                    return Err(describe(writer.error().as_deref()));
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
        // SAFETY: どちらも、すでに終わっていても呼べる。
        unsafe {
            if let Some(parts) = self.parts.take() {
                parts.stream.stopCaptureWithCompletionHandler(None);
            }
            if let Some(Reel { writer, .. }) = self.reel.take()
                && writer.writer.status() == AVAssetWriterStatus::Writing
            {
                writer.writer.cancelWriting();
            }
        }
    }
}

/// 書きかけの動画を、続きのファイルも含めて消す。書き込みに失敗した AVFoundation は、`<名前>.sb-…` も残す。
fn remove(file: &Path) {
    let (Some(folder), Some(name)) = (file.parent(), file.file_stem()) else {
        return;
    };
    let start = format!("{}.", name.to_string_lossy());
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let other = entry.file_name();
        if other.to_string_lossy().starts_with(&start) {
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

fn configuration(shot: &Shot, frame: Frame) -> Retained<SCStreamConfiguration> {
    let Frame {
        source,
        width,
        height,
    } = frame;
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
        for name in ["1.mp4", "1.mp4.sb-abc", "1.2.mp4", "11.mp4", "2.mp4"] {
            fs::write(root.path().join(name), "").unwrap();
        }
        remove(&root.path().join("1.mp4"));

        let entries = fs::read_dir(root.path()).unwrap().flatten();
        let mut left: Vec<_> = entries.map(|one| one.file_name()).collect();
        left.sort();
        assert_eq!(left, ["11.mp4", "2.mp4"]);
    }
}
