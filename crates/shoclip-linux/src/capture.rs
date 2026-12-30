//! 画面の範囲を撮って、MP4 に書く。
//!
//! 画面が変わったときだけ書くので、フレームの間隔は変わる。画面が止まっている間も `HEARTBEAT` ごとに同じ画像を
//! 書き、間隔が空きすぎて再生できないアプリが出ないようにする。
//!
//! MP4 の大きさは途中で変えられない。範囲の大きさを変えたら、次のファイルに続きを書く。撮り終えた後に
//! `join` でまとめる。

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use shoclip_core::geometry::{Frame, Point, Rect, frame};
use shoclip_core::trouble::Trouble;

use crate::cast::Cursor;
use crate::movie::Movie;
use crate::picture::Picture;
use crate::source::{FIRST_LIMIT, Source};

const HEARTBEAT: Duration = Duration::from_millis(500);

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
    /// 書き終わったか、書けなかった
    Ended(Result<Take, Trouble>),
}

enum Order {
    Stop,
    Move(f64, f64),
    Resize(Rect),
}

/// 撮っている最中の録画。
pub struct Recording(Sender<Order>);

/// 撮り始める。知らせは、専用のスレッドから届く。
#[must_use]
pub fn start(shot: Shot, notify: impl Fn(Notice) + Send + 'static) -> Recording {
    let (orders, received) = channel();
    thread::spawn(move || {
        let taken = record(&shot, &received, || notify(Notice::Started));
        notify(Notice::Ended(taken));
    });
    Recording(orders)
}

impl Recording {
    /// 止める。書き終わると `Notice::Ended` が届く。
    pub fn stop(&self) {
        let _ = self.0.send(Order::Stop);
    }

    /// 撮る場所を変える。
    pub fn move_to(&self, x: f64, y: f64) {
        let _ = self.0.send(Order::Move(x, y));
    }

    /// 撮る場所と大きさを変える。
    pub fn resize_to(&self, region: Rect) {
        let _ = self.0.send(Order::Resize(region));
    }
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
    /// 頼まれたとおりに変える。止めるように言われたら `false` を返す。
    fn follow(&mut self, orders: &Receiver<Order>, scale: f64) -> bool {
        loop {
            match orders.try_recv() {
                Ok(Order::Move(x, y)) => {
                    let source = &mut self.frame.source;
                    (source.x, source.y) = (x, y);
                }
                Ok(Order::Resize(region)) => {
                    let old = self.frame.source;
                    self.frame = frame(region, scale);
                    self.turn += 1;
                    self.at.x += region.x - old.x;
                    self.at.y += region.y - old.y;
                }
                Ok(Order::Stop) | Err(TryRecvError::Disconnected) => return false,
                Err(TryRecvError::Empty) => return true,
            }
        }
    }
}

fn record(shot: &Shot, orders: &Receiver<Order>, begun: impl Fn()) -> Result<Take, Trouble> {
    let source = Source::open(shot.display, Cursor::Shown)?;
    let mut view = View {
        frame: shot.frame,
        turn: 0,
        at: Point { x: 0.0, y: 0.0 },
    };
    let mut work = Work {
        shot,
        source: &source,
        first: None,
        reel: None,
        parts: Vec::new(),
    };
    let taken = work.run(&mut view, orders, begun);
    if taken.is_err() {
        work.discard();
    }
    taken
}

struct Work<'a> {
    shot: &'a Shot,
    source: &'a Source,
    /// 最初の1枚を書いた時刻
    first: Option<Instant>,
    /// 今書いているファイル
    reel: Option<Reel>,
    /// 書き終えた分
    parts: Vec<Part>,
}

/// 書いている途中のファイル。
struct Reel {
    file: PathBuf,
    movie: Movie,
    view: View,
    /// 全体の中で始まる時刻
    began: Duration,
}

impl Work<'_> {
    fn run(
        &mut self,
        view: &mut View,
        orders: &Receiver<Order>,
        begun: impl Fn(),
    ) -> Result<Take, Trouble> {
        let step = Duration::from_secs(1) / self.shot.rate.max(1);
        let asked = Instant::now();
        let mut next = asked;
        let mut latest: Option<Picture> = None;
        // 最後に書いた範囲と時刻
        let mut last: Option<(View, Duration)> = None;
        loop {
            thread::sleep(next.saturating_duration_since(Instant::now()));
            // 遅れたら、取り戻そうとせずに飛ばす。
            next = (next + step).max(Instant::now());
            let goes_on = view.follow(orders, self.shot.scale) && !self.source.is_over();
            let fresh = self.source.next(Duration::ZERO);
            let is_fresh = fresh.is_some();
            latest = fresh.or(latest);
            let Some(picture) = &latest else {
                if !goes_on || asked.elapsed() > FIRST_LIMIT {
                    return Err(Trouble::NoPicture);
                }
                continue;
            };
            let now = self.now(step);
            // 止まった画面の最後の1枚にも、止めるまでの長さを持たせる。
            let is_due = last.is_none_or(|(shown, at)| {
                let is_late = now >= at + HEARTBEAT || !goes_on;
                now > at && (is_fresh || shown != *view || is_late)
            });
            if is_due {
                self.write(picture, *view, now)?;
                if last.replace((*view, now)).is_none() {
                    begun();
                }
            }
            if !goes_on {
                self.close()?;
                return Ok(Take {
                    seconds: (now + step).as_secs_f64(),
                    parts: std::mem::take(&mut self.parts),
                });
            }
        }
    }

    /// 最初の1枚からの時刻。コマの間隔に揃えて、早すぎるコマや遅すぎるコマを作らない。
    fn now(&self, step: Duration) -> Duration {
        let long = self.first.map_or(Duration::ZERO, |first| first.elapsed());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = (long.as_secs_f64() / step.as_secs_f64()).round() as u32;
        step * steps
    }

    fn write(&mut self, picture: &Picture, view: View, at: Duration) -> Result<(), Trouble> {
        self.first.get_or_insert_with(Instant::now);
        if self
            .reel
            .as_ref()
            .is_none_or(|reel| reel.view.turn != view.turn)
        {
            self.close()?;
            self.reel = Some(self.reel(view, at)?);
        }
        let Some(reel) = &mut self.reel else {
            return Ok(());
        };
        reel.view = view;
        let (width, height) = (view.frame.width as usize, view.frame.height as usize);
        let image = self.source.show(picture, view.frame.source, |found| {
            found.scaled(width, height)
        })?;
        reel.movie.put(image, at.saturating_sub(reel.began))
    }

    /// `view` を書くファイルを作る。
    fn reel(&self, view: View, began: Duration) -> Result<Reel, Trouble> {
        let first = &self.shot.file;
        let file = match view.turn {
            0 => first.clone(),
            turn => first.with_extension(format!("{turn}.mp4")),
        };
        let size = (view.frame.width, view.frame.height);
        Ok(Reel {
            movie: Movie::new(&file, size, self.shot.rate)?,
            file,
            view,
            began,
        })
    }

    /// 今のファイルを閉じる。
    fn close(&mut self) -> Result<(), Trouble> {
        let Some(reel) = self.reel.take() else {
            return Ok(());
        };
        reel.movie.finish()?;
        let Point { x, y } = reel.view.at;
        self.parts.push(Part {
            file: reel.file,
            place: Rect {
                x,
                y,
                ..reel.view.frame.source
            },
            began: reel.began.as_secs_f64(),
        });
        Ok(())
    }

    /// 書きかけの動画を、書き終えた分も含めて消す。
    fn discard(&mut self) {
        if let Some(reel) = self.reel.take() {
            reel.movie.discard();
        }
        for part in &self.parts {
            let _ = fs::remove_file(&part.file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_region_that_was_moved_keeps_its_place_among_parts() {
        let (orders, received) = channel();
        let mut view = View {
            frame: frame(Rect::new(100.0, 100.0, 200.0, 100.0), 2.0),
            turn: 0,
            at: Point { x: 0.0, y: 0.0 },
        };
        orders.send(Order::Move(300.0, 50.0)).unwrap();
        assert!(view.follow(&received, 2.0));
        assert_eq!((view.turn, view.at), (0, Point { x: 0.0, y: 0.0 }));
        assert_eq!(view.frame.source.x, 300.0);

        orders
            .send(Order::Resize(Rect::new(280.0, 50.0, 220.0, 100.0)))
            .unwrap();
        orders.send(Order::Stop).unwrap();
        assert!(!view.follow(&received, 2.0));
        assert_eq!((view.turn, view.at), (1, Point { x: -20.0, y: 0.0 }));
        assert_eq!((view.frame.width, view.frame.height), (440, 200));

        drop(orders);
        assert!(!view.follow(&received, 2.0));
    }
}
