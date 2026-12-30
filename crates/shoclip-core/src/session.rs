//! 録画の状態の遷移。`specs/Recording.tla` と対応させる。
//!
//! 撮り始めと書き終わりは遅れて届く。番号（`Id`）で、どの録画の知らせかを見分ける。

pub type Id = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Idle,
    /// 範囲を選んでいる
    Selecting,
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
    /// 変換、保存、クリップボードへのコピーをしている
    Storing {
        id: Id,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// ショートカット、またはメニューの「範囲を録画」
    Shortcut,
    /// Esc
    Cancel,
    /// ドラッグを離した
    Selected,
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
    ShowSelection,
    HideSelection,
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

    /// 起きたことを受けて、次にすることを返す。今の状態と関係のない知らせは捨てる。
    pub fn on(&mut self, event: Event) -> Option<Action> {
        use State::{Idle, Recording, Selecting, Starting, Stopping, Storing};

        let (next, action) = match (self.state, event) {
            (Idle, Event::Shortcut) => (Selecting, Action::ShowSelection),
            (Selecting, Event::Shortcut | Event::Cancel) => (Idle, Action::HideSelection),
            (Selecting, Event::Selected) => {
                self.last += 1;
                (
                    Starting {
                        id: self.last,
                        stops: false,
                    },
                    Action::Start(self.last),
                )
            }

            (Starting { id, .. }, Event::Shortcut | Event::Stop) => {
                self.state = Starting { id, stops: true };
                return None;
            }
            (Starting { id, stops: false }, Event::Started(of)) if of == id => {
                (Recording { id }, Action::ShowTime(id))
            }
            (Starting { id, stops: true }, Event::Started(of)) if of == id => {
                (Stopping { id }, Action::Stop(id))
            }
            (Recording { id }, Event::Shortcut | Event::Stop) => {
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
    use Event::{Cancel, Ended, Selected, Shortcut, Started, Stop, Stored};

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
        let (state, actions) = run(&[
            Shortcut,
            Selected,
            Started(1),
            Shortcut,
            Ended(1),
            Stored(1),
        ]);

        assert_eq!(state, State::Idle);
        assert_eq!(
            actions,
            [
                Action::ShowSelection,
                Action::Start(1),
                Action::ShowTime(1),
                Action::Stop(1),
                Action::Store(1),
            ]
        );
    }

    #[test]
    fn escape_and_the_shortcut_both_leave_the_selection() {
        for leave in [Cancel, Shortcut] {
            let (state, actions) = run(&[Shortcut, leave]);
            assert_eq!(state, State::Idle);
            assert_eq!(actions, [Action::ShowSelection, Action::HideSelection]);
        }
    }

    /// 撮り始めを待つ間に止めても、押したことを忘れない。
    #[test]
    fn a_stop_before_the_first_frame_is_remembered() {
        let (state, actions) = run(&[Shortcut, Selected, Stop, Started(1)]);

        assert_eq!(state, State::Stopping { id: 1 });
        assert_eq!(actions.last(), Some(&Action::Stop(1)));
    }

    /// ディスプレイを抜いた、macOS のメニューから共有を止めたなど。
    #[test]
    fn a_recording_that_ends_by_itself_is_stored_once() {
        let (state, actions) = run(&[
            Shortcut,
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
        let (_, actions) = run(&[Shortcut, Selected, Started(1), Stop, Stop, Shortcut]);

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
        let first = [Shortcut, Selected, Started(1), Ended(1), Stored(1)];
        let late = [Shortcut, Selected, Started(1), Ended(1), Stored(1)];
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
        let (state, _) = run(&[Shortcut, Selected, Started(1), Stop, Ended(1), Shortcut]);

        assert_eq!(state, State::Storing { id: 1 });
    }
}
