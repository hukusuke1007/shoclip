//! 録画と再生の時間の書き方。

/// `1:05`。1時間からは `1:02:03`。
#[must_use]
pub fn clock(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// 1時間までの時間が入る幅。
const ROOM: &str = "00:00";

/// 録画中の時間のために空けておく幅を、文字で返す。桁が増えても、1時間までは変わらない。
#[must_use]
pub fn room(time: &str) -> &str {
    if time.len() > ROOM.len() { time } else { ROOM }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hours_appear_only_when_there_are_any() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(3599), "59:59");
        assert_eq!(clock(3600), "1:00:00");
        assert_eq!(clock(36_123), "10:02:03");
    }

    #[test]
    fn the_room_grows_only_after_an_hour() {
        let room = |seconds| room(&clock(seconds)).len();
        assert_eq!(room(0), room(3599));
        assert!(room(3600) > room(3599));
        assert!(room(36_000) > room(3600));
    }
}
