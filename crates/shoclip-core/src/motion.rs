//! 処理をしている間、メニューバーのカニを動かす進み具合。

use std::time::{Duration, Instant};

/// 1回りの長さ。
const TURN: Duration = Duration::from_millis(1200);
/// 1回りのコマの数。`apps/desktop/scripts/icons.ts` と揃える。最初のコマは、止まった形と同じ。
pub const FRAMES: u32 = 36;

#[derive(Debug, Clone, Copy)]
pub struct Motion {
    began: Instant,
    /// 処理が終わった時刻
    ended: Option<Instant>,
}

impl Motion {
    #[must_use]
    pub const fn start(now: Instant) -> Self {
        Self {
            began: now,
            ended: None,
        }
    }

    /// 処理が続いているかを伝える。止まる前に次の処理が始まったら、続けて動く。
    pub fn set(&mut self, works: bool, now: Instant) {
        self.ended = (!works).then(|| self.ended.unwrap_or(now));
    }

    /// 今出すコマ。止まった形に戻ったら `None`。
    ///
    /// 終わっても、その回りの最後までは動く。一瞬で終わる処理でも動いたことが分かり、途中の形から跳ばない。
    #[must_use]
    pub fn frame(&self, now: Instant) -> Option<usize> {
        let turns = |at: Instant| (at - self.began).as_secs_f64() / TURN.as_secs_f64();
        let at = turns(now);
        let last = self.ended.map(|ended| turns(ended).ceil().max(1.0));
        if last.is_some_and(|last| at >= last) {
            return None;
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Some((at.fract() * f64::from(FRAMES)) as usize)
    }

    /// 次のコマまで待つ長さ。
    #[must_use]
    pub fn wait() -> Duration {
        TURN / FRAMES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_moves_to_the_end_of_the_turn() {
        let began = Instant::now();
        let at = |turns: f64| began + TURN.mul_f64(turns);
        let mut motion = Motion::start(began);
        assert_eq!(motion.frame(began), Some(0));
        assert_eq!(motion.frame(at(3.51)), Some(18));

        motion.set(false, at(3.51));
        motion.set(false, at(3.8));
        assert_eq!(motion.frame(at(3.8)), Some(28));
        assert_eq!(motion.frame(at(4.01)), None);
    }

    #[test]
    fn short_work_still_shows_one_turn_and_new_work_goes_on() {
        let began = Instant::now();
        let mut motion = Motion::start(began);
        motion.set(false, began);
        assert_eq!(motion.frame(began + TURN / 2), Some(18));
        assert_eq!(motion.frame(began + TURN), None);

        motion.set(true, began + TURN / 2);
        assert!(motion.frame(began + TURN * 3).is_some());
    }
}
