//! 録画と撮影の状態の遷移。`specs/Recording.tla` と対応させる。
//!
//! 範囲を選ぶのは1つずつ。撮り始めた後は、いくつでも並んで進む。撮り始めと書き終わりは遅れて届くので、
//! 番号（`Id`）で、どの撮影の知らせかを見分ける。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub type Id = u64;

/// 撮るもの。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Video,
    Image,
}

/// 1回の撮影の状態。保存が終わったら忘れる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 撮り始めを待っている。`stops` なら、始まったらすぐ止める
    Starting {
        stops: bool,
    },
    Recording,
    /// 書き終わりを待っている
    Stopping,
    /// 画像を撮る、変換、保存、クリップボードへのコピーをしている
    Storing,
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
    /// 停止ボタン、メニューバー、長さの上限
    Stop(Id),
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
    /// 範囲を選んでいるなら、撮るもの
    selecting: Option<Kind>,
    takes: BTreeMap<Id, Phase>,
    last: Id,
}

impl Session {
    #[must_use]
    pub const fn is_selecting(&self) -> bool {
        self.selecting.is_some()
    }

    #[must_use]
    pub fn phase(&self, id: Id) -> Option<Phase> {
        self.takes.get(&id).copied()
    }

    /// 撮っているものも、保存しているものもないか。
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.takes.is_empty()
    }

    #[must_use]
    pub fn is_storing(&self) -> bool {
        self.takes.values().any(|phase| *phase == Phase::Storing)
    }

    /// `id` の録画が、撮っている途中か。
    #[must_use]
    pub fn is_taking(&self, id: Id) -> bool {
        self.phase(id).is_some_and(|phase| phase != Phase::Storing)
    }

    /// ほかと重ならない番号。
    pub const fn fresh(&mut self) -> Id {
        self.last += 1;
        self.last
    }

    /// 起きたことを受けて、次にすることを返す。今の状態と関係のない知らせは捨てる。
    pub fn on(&mut self, event: Event) -> Option<Action> {
        match event {
            Event::Shortcut(kind) if self.selecting == Some(kind) => {
                self.selecting = None;
                Some(Action::HideSelection)
            }
            // もう片方のショートカットなら、撮るものを替えて選び直す。
            Event::Shortcut(kind) => {
                self.selecting = Some(kind);
                Some(Action::ShowSelection(kind))
            }
            Event::Cancel => self.selecting.take().map(|_| Action::HideSelection),
            Event::Selected => Some(match self.selecting.take()? {
                Kind::Video => Action::Start(self.begin(Phase::Starting { stops: false })),
                Kind::Image => Action::Shoot(self.begin(Phase::Storing)),
            }),
            // 選んでいる途中には、割り込ませない。
            Event::Asked if self.is_selecting() => None,
            Event::Asked => Some(Action::Start(self.begin(Phase::Starting { stops: false }))),
            Event::Stop(id) | Event::Started(id) | Event::Ended(id) | Event::Stored(id) => {
                self.advance(id, event)
            }
        }
    }

    fn begin(&mut self, phase: Phase) -> Id {
        let id = self.fresh();
        self.takes.insert(id, phase);
        id
    }

    fn advance(&mut self, id: Id, event: Event) -> Option<Action> {
        use Phase::{Recording, Starting, Stopping, Storing};

        let phase = self.takes.get_mut(&id)?;
        let (next, action) = match (*phase, event) {
            (Starting { .. }, Event::Stop(_)) => (Starting { stops: true }, None),
            (Starting { stops: false }, Event::Started(_)) => {
                (Recording, Some(Action::ShowTime(id)))
            }
            (Starting { stops: true }, Event::Started(_)) | (Recording, Event::Stop(_)) => {
                (Stopping, Some(Action::Stop(id)))
            }
            (Starting { .. } | Recording | Stopping, Event::Ended(_)) => {
                (Storing, Some(Action::Store(id)))
            }
            (Storing, Event::Stored(_)) => {
                self.takes.remove(&id);
                return None;
            }
            _ => return None,
        };
        *phase = next;
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::{Cancel, Ended, Selected, Started, Stop, Stored};

    const VIDEO: Event = Event::Shortcut(Kind::Video);
    const IMAGE: Event = Event::Shortcut(Kind::Image);

    fn run(events: &[Event]) -> (Session, Vec<Action>) {
        let mut session = Session::default();
        let actions = events
            .iter()
            .filter_map(|event| session.on(*event))
            .collect();
        (session, actions)
    }

    fn count(actions: &[Action], wanted: Action) -> usize {
        actions.iter().filter(|one| **one == wanted).count()
    }

    #[test]
    fn drag_then_stop_stores_one_clip() {
        let (session, actions) = run(&[VIDEO, Selected, Started(1), Stop(1), Ended(1), Stored(1)]);

        assert!(session.is_idle());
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

    #[test]
    fn the_shortcuts_start_another_while_recording() {
        let (session, actions) = run(&[
            VIDEO,
            Selected,
            Started(1),
            VIDEO,
            Selected,
            Started(2),
            IMAGE,
            Selected,
        ]);

        assert_eq!(session.phase(1), Some(Phase::Recording));
        assert_eq!(session.phase(2), Some(Phase::Recording));
        assert_eq!(session.phase(3), Some(Phase::Storing));
        assert_eq!(actions.last(), Some(&Action::Shoot(3)));
    }

    #[test]
    fn each_recording_stops_on_its_own() {
        let two = [VIDEO, Selected, Started(1), VIDEO, Selected, Started(2)];
        let (session, actions) = run(&[&two[..], &[Stop(1), Ended(1), Stored(1)]].concat());

        assert_eq!(session.phase(1), None);
        assert_eq!(session.phase(2), Some(Phase::Recording));
        assert_eq!(count(&actions, Action::Stop(2)), 0);
    }

    /// 保存に時間がかかっても、次を待たせない。
    #[test]
    fn a_new_selection_does_not_wait_for_the_last_clip() {
        let (session, _) = run(&[VIDEO, Selected, Started(1), Stop(1), Ended(1), VIDEO]);

        assert_eq!(session.phase(1), Some(Phase::Storing));
        assert!(session.is_selecting());
    }

    #[test]
    fn an_agent_does_not_interrupt_the_selection() {
        let (session, actions) = run(&[VIDEO, Event::Asked]);
        assert!(session.is_selecting() && session.is_idle());
        assert_eq!(actions, [Action::ShowSelection(Kind::Video)]);

        let (_, actions) = run(&[VIDEO, Selected, Event::Asked]);
        assert_eq!(actions.last(), Some(&Action::Start(2)));
    }

    #[test]
    fn escape_and_the_shortcut_both_leave_the_selection() {
        for leave in [Cancel, VIDEO] {
            let (session, actions) = run(&[VIDEO, leave]);
            assert!(!session.is_selecting());
            assert_eq!(
                actions,
                [Action::ShowSelection(Kind::Video), Action::HideSelection]
            );
        }
    }

    /// 撮り始めを待つ間に止めても、押したことを忘れない。
    #[test]
    fn a_stop_before_the_first_frame_is_remembered() {
        let (session, actions) = run(&[VIDEO, Selected, Stop(1), Started(1)]);

        assert_eq!(session.phase(1), Some(Phase::Stopping));
        assert_eq!(actions.last(), Some(&Action::Stop(1)));
    }

    /// ディスプレイを抜いた、macOS のメニューから共有を止めたなど。
    #[test]
    fn a_recording_that_ends_by_itself_is_stored_once() {
        let (session, actions) = run(&[
            VIDEO,
            Selected,
            Started(1),
            Ended(1),
            Stop(1),
            Ended(1),
            Stored(1),
        ]);

        assert!(session.is_idle());
        assert_eq!(count(&actions, Action::Store(1)), 1);
        assert_eq!(count(&actions, Action::Stop(1)), 0);
    }

    #[test]
    fn pressing_stop_twice_stops_once() {
        let (_, actions) = run(&[VIDEO, Selected, Started(1), Stop(1), Stop(1)]);

        assert_eq!(count(&actions, Action::Stop(1)), 1);
    }

    #[test]
    fn a_late_notice_from_the_last_recording_is_ignored() {
        let first = [VIDEO, Selected, Started(1), Ended(1), Stored(1)];
        let late = [VIDEO, Selected, Started(1), Ended(1), Stored(1)];
        let (session, _) = run(&[first, late].concat());

        assert_eq!(session.phase(2), Some(Phase::Starting { stops: false }));
        assert_eq!(session.phase(1), None);
    }

    #[test]
    fn an_image_is_taken_and_stored_at_once() {
        let (session, actions) = run(&[IMAGE, Selected]);
        assert_eq!(session.phase(1), Some(Phase::Storing));
        assert_eq!(
            actions,
            [Action::ShowSelection(Kind::Image), Action::Shoot(1)]
        );

        let (session, _) = run(&[IMAGE, Selected, Stored(1)]);
        assert!(session.is_idle());
    }

    #[test]
    fn the_other_shortcut_changes_what_is_taken() {
        let (session, actions) = run(&[VIDEO, IMAGE]);

        assert!(session.is_selecting());
        assert_eq!(actions.last(), Some(&Action::ShowSelection(Kind::Image)));
    }
}
