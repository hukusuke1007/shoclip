//! 撮影1回分の、画面に出しているもの。撮り始めてから、撮った後の知らせが消えるまで持つ。

use std::path::PathBuf;
use std::time::Instant;

use shoclip_core::geometry::{Point, Rect};
use shoclip_mac::capture::Recording;
use shoclip_mac::overlay::{Frame, Hud, Screen, Spot};
use shoclip_mac::thumbnail::Thumbnail;

use crate::notice::Cut;
use crate::store::Job;

#[derive(Default)]
pub struct Stage {
    /// 撮った場所。なければ、知らせをメニューバーの下に出す
    pub place: Option<(Screen, Rect)>,
    /// 撮っている間だけある
    pub reel: Option<Reel>,
    /// 停止ボタンか知らせ
    pub hud: Option<Hud>,
    /// 利用者が、停止ボタンか知らせを動かした先
    pub spot: Option<Spot>,
    /// 今の知らせの番号。前の知らせのための時間切れで、今の知らせを消さない
    pub notice: u64,
    /// 今の知らせを、Esc で閉じられるか
    pub can_escape: bool,
    /// 知らせが差し出しているものを、ゴミ箱に入れられるか
    pub can_trash: bool,
    /// 知らせが差し出しているもの
    pub file: Option<PathBuf>,
    /// その写真
    pub thumbnail: Option<Thumbnail>,
    /// 頼まれる前に止めた理由
    pub cut: Option<Cut>,
}

/// 撮っている途中の録画。
pub struct Reel {
    pub job: Job,
    pub frame: Frame,
    pub recording: Recording,
    pub began: Option<Instant>,
    /// 撮影範囲をつかんだときの、範囲と停止ボタンの場所
    pub grabbed: Option<(Rect, Spot)>,
}

impl Reel {
    /// 経過時間。
    pub fn time(&self) -> String {
        let seconds = self.began.map_or(0, |began| began.elapsed().as_secs());
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

impl Stage {
    pub fn at(place: Option<(Screen, Rect)>) -> Self {
        Self {
            place,
            ..Self::default()
        }
    }

    /// 停止ボタンか知らせを片付ける。次に出すものは、利用者が動かした先か、前の知らせと同じ所に出す。
    pub fn clear(&mut self) {
        let Some(hud) = self.hud.take() else { return };
        let is_notice = self.reel.is_none();
        self.spot = if is_notice {
            hud.spot()
        } else {
            hud.chosen_spot()
        }
        .or(self.spot);
        self.can_escape = false;
        self.can_trash = false;
        self.file = None;
        self.thumbnail = None;
    }

    pub fn grab(&mut self) {
        let spot = self.hud.as_ref().and_then(Hud::spot);
        if let (Some(reel), Some((_, region))) = (&mut self.reel, self.place) {
            reel.grabbed = Some(region).zip(spot);
        }
    }

    /// 撮影範囲を、つかんだ所から `by` だけ動かす。停止ボタンも付いていく。
    pub fn carry(&mut self, by: Point) {
        let (Some(reel), Some((screen, region))) = (&self.reel, &mut self.place) else {
            return;
        };
        let Some((from, spot)) = reel.grabbed else {
            return;
        };
        *region = from.moved(by, screen.size);
        reel.frame.move_to(screen, *region);
        reel.recording.move_to(region.x, region.y);
        if let Some(hud) = &self.hud {
            let (x, y) = (region.x - from.x, region.y - from.y);
            hud.carry(spot, Point { x, y });
        }
    }
}
