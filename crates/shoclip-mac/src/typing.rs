//! キーボードが使われた時刻。どのキーかは分からないので、許可は要らない。

use std::time::Duration;

use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};

/// どれかのキーが、最後に押されてからの長さ。
#[must_use]
pub fn since_key() -> Duration {
    let state = CGEventSourceStateID::CombinedSessionState;
    let seconds = CGEventSource::seconds_since_last_event_type(state, CGEventType::KeyDown);
    Duration::try_from_secs_f64(seconds).unwrap_or_default()
}
