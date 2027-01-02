//! キーボードとマウスのボタンが使われた時刻。どのキーか、どこを押したかは分からないので、許可は要らない。

use std::time::Duration;

use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};

/// どれかのキーが、最後に押されてからの長さ。
#[must_use]
pub fn since_key() -> Duration {
    since(CGEventType::KeyDown)
}

/// マウスのどれかのボタンが、最後に押されてからの長さ。
#[must_use]
pub fn since_click() -> Duration {
    since(CGEventType::LeftMouseDown)
        .min(since(CGEventType::RightMouseDown))
        .min(since(CGEventType::OtherMouseDown))
}

fn since(event: CGEventType) -> Duration {
    let state = CGEventSourceStateID::CombinedSessionState;
    let seconds = CGEventSource::seconds_since_last_event_type(state, event);
    Duration::try_from_secs_f64(seconds).unwrap_or_default()
}
