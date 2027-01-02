//! 撮影1回分の、画面に出しているもの。撮り始めてから、撮った後の知らせが消えるまで持つ。

use std::path::PathBuf;
use std::time::{Duration, Instant};

use shoclip_core::clock::clock;
use shoclip_core::geometry::{Point, Rect, Side};

use crate::notice::Cut;
use crate::os::capture::Recording;
use crate::os::overlay::{Frame, Hud, Screen, Spot};
use crate::os::thumbnail::Thumbnail;
use crate::store::Job;

#[derive(Default)]
pub struct Stage {
    /// 撮った場所。なければ、知らせをメニューバーの下に出す
    pub place: Option<(Screen, Rect)>,
    /// 撮っている間だけある
    pub reel: Option<Reel>,
    /// 撮影範囲か、知らせの写真をつかんだときの場所
    pub grabbed: Option<Grabbed>,
    /// 停止ボタンか知らせ
    pub hud: Option<Hud>,
    /// 録画を中断するボタン。停止ボタンと一緒に出す
    pub cancel: Option<Hud>,
    /// 利用者が、停止ボタンか知らせを動かした先
    pub spot: Option<Spot>,
    /// 今の知らせの番号。前の知らせのための時間切れで、今の知らせを消さない
    pub notice: u64,
    /// 今の知らせを出した時刻。処理中のものなら `None`
    pub said: Option<Instant>,
    /// 今の知らせを、Esc で閉じられるか
    pub can_escape: bool,
    /// 知らせが差し出しているものを、ゴミ箱に入れられるか
    pub can_trash: bool,
    /// 知らせの中で再生できるか
    pub can_play: bool,
    /// 知らせの中で再生したか。見ているものなので、自動では閉じない
    pub was_played: bool,
    /// 知らせが差し出しているもの
    pub file: Option<PathBuf>,
    /// その写真
    pub thumbnail: Option<Thumbnail>,
    /// 録画を中断したか。止まったら、保存せずに捨てる
    pub is_dropped: bool,
    /// 頼まれる前に止めた理由
    pub cut: Option<Cut>,
}

/// つかんだときの場所。
#[derive(Clone, Copy)]
pub struct Grabbed {
    region: Option<Rect>,
    hud: Spot,
    cancel: Option<Spot>,
}

/// 撮っている途中の録画。
pub struct Reel {
    pub job: Job,
    pub frame: Frame,
    pub recording: Recording,
    pub began: Option<Instant>,
    /// 利用者が最後に触れた時刻。始めたときと、枠を放したとき。この後、ほかのアプリを使うまでの Esc で中断する
    pub held: Option<Instant>,
    /// 長さの上限。始めたときに決め、途中で設定を変えても変えない
    pub longest: Option<Duration>,
    /// 停止ボタンの隣で、時間のために空けてある字数
    pub room: usize,
}

impl Reel {
    /// 経過時間。
    pub fn time(&self) -> String {
        clock(self.began.map_or(0, |began| began.elapsed().as_secs()))
    }
}

impl Stage {
    pub fn at(place: Option<(Screen, Rect)>) -> Self {
        Self {
            place,
            ..Self::default()
        }
    }

    /// 今出ている窓。
    pub fn huds(&self) -> impl Iterator<Item = &Hud> {
        self.hud.iter().chain(&self.cancel)
    }

    /// 停止ボタンか知らせを片付ける。次に出すものは、利用者が動かした先か、前の知らせと同じ所に出す。
    pub fn clear(&mut self) {
        self.cancel = None;
        let Some(hud) = self.hud.take() else { return };
        let is_notice = self.reel.is_none();
        self.spot = if is_notice {
            hud.spot()
        } else {
            hud.chosen_spot()
        }
        .or(self.spot);
        self.grabbed = None;
        self.said = None;
        self.can_escape = false;
        self.can_trash = false;
        self.can_play = false;
        self.file = None;
        self.thumbnail = None;
    }

    pub fn grab(&mut self) {
        let spot = |hud: &Option<Hud>| hud.as_ref().and_then(Hud::spot);
        self.grabbed = spot(&self.hud).map(|hud| Grabbed {
            region: self.place.map(|(_, region)| region),
            hud,
            cancel: spot(&self.cancel),
        });
    }

    /// 撮影範囲を、つかんだ所から `by` だけ動かす。
    pub fn carry(&mut self, by: Point) {
        self.reshape(|from, screen| from.moved(by, screen.size));
        if let (Some(reel), Some((_, region))) = (&self.reel, self.place) {
            reel.recording.move_to(region.x, region.y);
        }
    }

    /// 撮影範囲の `side` の端を、つかんだ所から `by` だけ動かす。録画の大きさは、放したときに変える。
    pub fn stretch(&mut self, side: Side, by: Point) {
        self.reshape(|from, screen| from.stretched(side, by, screen.size));
    }

    /// 赤い枠を、つかんだときの範囲から変える。停止ボタンは右下の角に、中断するボタンは左下の角に
    /// 付いていく。
    fn reshape(&mut self, change: impl FnOnce(Rect, &Screen) -> Rect) {
        let (Some(reel), Some((screen, region))) = (&self.reel, &mut self.place) else {
            return;
        };
        let Some(grabbed) = self.grabbed else { return };
        let Some(from) = grabbed.region else { return };
        *region = change(from, screen);
        reel.frame.move_to(screen, *region);
        if let Some(hud) = &self.hud {
            let (x, y) = (
                region.right() - from.right(),
                region.bottom() - from.bottom(),
            );
            hud.carry(grabbed.hud, Point { x, y });
            // macOS では、撮るときに除ける。
            #[cfg(target_os = "linux")]
            hud.keep_off(screen, *region);
            if let (Some(cancel), Some(from)) = (&self.cancel, grabbed.cancel) {
                cancel.follow(screen, *region, hud, from, y);
            }
        }
    }

    /// つかんでいた端か角を放した。
    pub fn release(&mut self) {
        let from = self.grabbed.take().and_then(|grabbed| grabbed.region);
        if let Some(reel) = &mut self.reel {
            reel.held = Some(Instant::now());
        }
        if let (Some(reel), Some((_, region))) = (&self.reel, self.place)
            && from.is_some_and(|from| from != region)
        {
            reel.recording.resize_to(region);
        }
    }

    /// 知らせの写真の `side` の角を、つかんだ所から `by` だけ動かす。
    pub fn size(&self, side: Side, by: Point) {
        if let (Some(hud), Some(grabbed)) = (&self.hud, self.grabbed) {
            hud.size(grabbed.hud, side, by);
        }
    }
}
