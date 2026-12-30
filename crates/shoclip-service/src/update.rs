//! アプリの更新。問い合わせるのは配布元だけで、設定や撮ったものは送らない。

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use crate::request::Failure;
use crate::system::System;

/// 配布元にある、今より新しい版。
pub trait Offer: Send + Sync {
    fn version(&self) -> &str;
    /// ダウンロードし、作者のものか確かめて入れ替える。終わるまで待つ。
    ///
    /// # Errors
    /// 受け取れない、作者のものでない、書き換えられないとき。今の版は残る。
    fn install(&self) -> Result<(), Failure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    /// 入れ替えてから、開き直すまでを含む
    Installing,
}

/// 画面に出す内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    /// 自分を入れ替えられる形で動いているか
    pub is_supported: bool,
    pub phase: Phase,
    /// 見つけた、新しい版
    pub offer: Option<String>,
    /// 調べて、新しい版がなかった
    pub is_latest: bool,
    /// 頼まれたことができなかった理由
    pub failure: Option<Failure>,
}

#[derive(Default)]
struct State {
    phase: Phase,
    offer: Option<Arc<dyn Offer>>,
    is_latest: bool,
    failure: Option<Failure>,
    /// 今の確認を、利用者が頼んだか
    is_asked: bool,
}

#[derive(Default)]
pub(crate) struct Updates(Mutex<State>);

impl Updates {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn offer(&self) -> Option<String> {
        let offer = self.state().offer.clone();
        offer.map(|offer| offer.version().to_owned())
    }

    pub fn view(&self, is_supported: bool) -> UpdateView {
        let offer = self.offer();
        let state = self.state();
        UpdateView {
            is_supported,
            phase: state.phase,
            offer,
            is_latest: state.is_latest,
            failure: state.failure,
        }
    }

    /// 調べ終わるまで待つ。頼まれていないのに調べられなかったことは、知らせない。
    pub fn check(&self, system: &dyn System, is_asked: bool) {
        {
            let mut state = self.state();
            state.is_asked |= is_asked;
            if state.phase != Phase::Idle {
                return;
            }
            state.phase = Phase::Checking;
            state.failure = None;
        }
        let found = system.find_update();
        let mut state = self.state();
        state.phase = Phase::Idle;
        let is_asked = std::mem::take(&mut state.is_asked);
        match found {
            Ok(offer) => {
                state.is_latest = offer.is_none();
                state.offer = offer;
            }
            Err(reason) => state.failure = is_asked.then_some(reason),
        }
    }

    /// 見つけた版に入れ替えて、開き直す。続けて頼まれても、1回だけ入れ替える。
    pub fn install(&self, system: &dyn System) -> Result<(), Failure> {
        let offer = {
            let mut state = self.state();
            let Some(offer) = state.offer.clone().filter(|_| state.phase == Phase::Idle) else {
                return Ok(());
            };
            state.phase = Phase::Installing;
            state.failure = None;
            offer
        };
        // 開き直すと、撮っているものを失う。
        let installed = if system.is_busy() {
            Err(Failure::Busy)
        } else {
            offer.install()
        };
        match installed {
            Ok(()) => system.reopen(),
            // 見つけた版は覚えておき、もう一度頼めるようにする。
            Err(reason) => {
                let mut state = self.state();
                state.phase = Phase::Idle;
                state.failure = Some(reason);
            }
        }
        installed
    }
}
