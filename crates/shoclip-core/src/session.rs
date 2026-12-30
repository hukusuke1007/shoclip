//! 録画と撮影の状態の遷移。`specs/Recording.tla` と対応させる。
//!
//! 撮り始めと書き終わりは遅れて届く。番号（`Id`）で、どの録画の知らせかを見分ける。

use serde::{Deserialize, Serialize};

pub type Id = u64;

/// 撮るもの。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Video,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Idle,
    /// 範囲を選んでいる
    Selecting {
        kind: Kind,
    },
    /// 撮り始めを待っている。`stops` なら、始まったらすぐ止める
    Starting {
        id: Id,
        stops: bool,
    },
    Recording {
        id: Id,
    },
    /// 書き終わりを待っている
    Stopping {
        id: Id,
    },
    /// 画像を撮る、変換、保存、クリップボードへのコピーをしている
    Storing {
        id: Id,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// ショートカット、またはメニューの項目
    Shortcut(Kind),
    /// Esc
    Cancel,
    /// ドラッグを離した
    Selected,
    /// エージェントが、範囲を決めて録画を頼んだ
    Asked,
    /// 停止ボタン、メニューバーのクリック、長さの上限
    Stop,
    /// 最初の1枚が撮れた
    Started(Id),
    /// 録画のファイルが閉じた。頼んで止めたときも、途中で止まったときも届く
    Ended(Id),
    /// 保存が終わった。失敗したときも届く
    Stored(Id),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ShowSelection(Kind),
    HideSelection,
    /// 画像を撮って、保存する
    Shoot(Id),
    Start(Id),
    /// 時間を進め始める
    ShowTime(Id),
    Stop(Id),
    Store(Id),
}

#[derive(Debug, Default)]
pub struct Session {
    state: State,
    last: Id,
}

impl Session {
    #[must_use]
    pub const fn state(&self) -> State {
        self.state
    }

    /// 録画の枠を出している間か。
    #[must_use]
    pub const fn is_recording(&self) -> bool {
        matches!(self.state, State::Starting { .. } | State::Recording { .. })
    }

    /// `id` の録画が、撮っている途中か。
    #[must_use]
    pub fn is_taking(&self, id: Id) -> bool {
        let (State::Starting { id: now, .. }
        | State::Recording { id: now }
        | State::Stopping { id: now }) = self.state
        else {
            return false;
        };
        now == id
    }

    /// 起きたことを受けて、次にすることを返す。今の状態と関係のない知らせは捨てる。
    pub fn on(&mut self, event: Event) -> Option<Action> {
        use State::{Idle, Recording, Selecting, Starting, Stopping, Storing};

        let (next, action) = match (self.state, event) {
            (Idle, Event::Shortcut(kind)) => (Selecting { kind }, Action::ShowSelection(kind)),
            // もう片方のショートカットなら、撮るものを替えて選び直す。
            (Selecting { kind: now }, Event::Shortcut(kind)) if kind != now => {
                (Selecting { kind }, Action::ShowSelection(kind))
            }
            (Selecting { .. }, Event::Shortcut(_) | Event::Cancel) => (Idle, Action::HideSelection),
            (Selecting { kind: Kind::Image }, Event::Selected) => {
                self.last += 1;
                (Storing { id: self.last }, Action::Shoot(self.last))
            }
            (Selecting { kind: Kind::Video }, Event::Selected) | (Idle, Event::Asked) => {
                self.last += 1;
                (
                    Starting {
                        id: self.last,
                        stops: false,
                    },
                    Action::Start(self.last),
                )
            }

            (Starting { id, .. }, Event::Shortcut(Kind::Video) | Event::Stop) => {
                self.state = Starting { id, stops: true };
                return None;
            }
            (Starting { id, stops: false }, Event::Started(of)) if of == id => {
                (Recording { id }, Action::ShowTime(id))
            }
            (Starting { id, stops: true }, Event::Started(of)) if of == id => {
                (Stopping { id }, Action::Stop(id))
            }
            (Recording { id }, Event::Shortcut(Kind::Video) | Event::Stop) => {
                (Stopping { id }, Action::Stop(id))
            }

            (Starting { id, .. } | Recording { id } | Stopping { id }, Event::Ended(of))
                if of == id =>
            {
                (Storing { id }, Action::Store(id))
            }
            (Storing { id }, Event::Stored(of)) if of == id => {
                self.state = Idle;
                return None;
            }
            _ => return None,
        };
        self.state = next;
        Some(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::{Cancel, Ended, Selected, Started, Stop, Stored};

    const VIDEO: Event = Event::Shortcut(Kind::Video);
    const IMAGE: Event = Event::Shortcut(Kind::Image);

    fn run(events: &[Event]) -> (State, Vec<Action>) {
        let mut session = Session::default();
        let actions = events
            .iter()
            .filter_map(|event| session.on(*event))
            .collect();
        (session.state(), actions)
    }

    #[test]
    fn drag_then_stop_stores_one_clip() {
        let (state, actions) = run(&[VIDEO, Selected, Started(1), VIDEO, Ended(1), Stored(1)]);

        assert_eq!(state, State::Idle);
        assert_eq!(
            actions,
            [
                Action::ShowSelection(Kind::Video),
                Action::Start(1),
                Action::ShowTime(1),
                Action::Stop(1),
                Action::Store(1),
            ]
        );
    }

    /// 利用者が選んでいる途中や撮っている途中に、割り込ませない。
    #[test]
    fn an_agent_can_only_start_when_nothing_is_going_on() {
        let (state, actions) = run(&[Event::Asked, Started(1), VIDEO]);
        assert_eq!(state, State::Stopping { id: 1 });
        assert_eq!(
            actions,
            [Action::Start(1), Action::ShowTime(1), Action::Stop(1)]
        );
        for before in [&[VIDEO][..], &[VIDEO, Selected], &[IMAGE, Selected]] {
            let (expected, _) = run(before);
            let (state, _) = run(&[before, &[Event::Asked]].concat());
            assert_eq!(state, expected);
        }
    }

    #[test]
    fn escape_and_the_shortcut_both_leave_the_selection() {
        for leave in [Cancel, VIDEO] {
            let (state, actions) = run(&[VIDEO, leave]);
            assert_eq!(state, State::Idle);
            assert_eq!(
                actions,
                [Action::ShowSelection(Kind::Video), Action::HideSelection]
            );
        }
    }

    /// 撮り始めを待つ間に止めても、押したことを忘れない。
    #[test]
    fn a_stop_before_the_first_frame_is_remembered() {
        let (state, actions) = run(&[VIDEO, Selected, Stop, Started(1)]);

        assert_eq!(state, State::Stopping { id: 1 });
        assert_eq!(actions.last(), Some(&Action::Stop(1)));
    }

    /// ディスプレイを抜いた、macOS のメニューから共有を止めたなど。
    #[test]
    fn a_recording_that_ends_by_itself_is_stored_once() {
        let (state, actions) = run(&[
            VIDEO,
            Selected,
            Started(1),
            Ended(1),
            Stop,
            Ended(1),
            Stored(1),
        ]);

        assert_eq!(state, State::Idle);
        assert_eq!(
            actions
                .iter()
                .filter(|one| **one == Action::Store(1))
                .count(),
            1
        );
        assert!(!actions.contains(&Action::Stop(1)));
    }

    #[test]
    fn pressing_stop_twice_stops_once() {
        let (_, actions) = run(&[VIDEO, Selected, Started(1), Stop, Stop, VIDEO]);

        assert_eq!(
            actions
                .iter()
                .filter(|one| **one == Action::Stop(1))
                .count(),
            1
        );
    }

    #[test]
    fn a_late_notice_from_the_last_recording_is_ignored() {
        let first = [VIDEO, Selected, Started(1), Ended(1), Stored(1)];
        let late = [VIDEO, Selected, Started(1), Ended(1), Stored(1)];
        let (state, _) = run(&[first, late].concat());

        assert_eq!(
            state,
            State::Starting {
                id: 2,
                stops: false
            }
        );
    }

    #[test]
    fn a_new_selection_waits_until_the_clip_is_stored() {
        let (state, _) = run(&[VIDEO, Selected, Started(1), Stop, Ended(1), VIDEO]);

        assert_eq!(state, State::Storing { id: 1 });
    }

    #[test]
    fn an_image_is_taken_and_stored_at_once() {
        let (state, actions) = run(&[IMAGE, Selected]);
        assert_eq!(state, State::Storing { id: 1 });
        assert_eq!(
            actions,
            [Action::ShowSelection(Kind::Image), Action::Shoot(1)]
        );

        let (state, _) = run(&[IMAGE, Selected, Stored(1)]);
        assert_eq!(state, State::Idle);
    }

    #[test]
    fn the_other_shortcut_changes_what_is_taken() {
        let (state, actions) = run(&[VIDEO, IMAGE]);

        assert_eq!(state, State::Selecting { kind: Kind::Image });
        assert_eq!(actions.last(), Some(&Action::ShowSelection(Kind::Image)));
    }

    #[test]
    fn the_image_shortcut_does_not_stop_a_recording() {
        let (state, _) = run(&[VIDEO, Selected, Started(1), IMAGE]);

        assert_eq!(state, State::Recording { id: 1 });
    }
}
