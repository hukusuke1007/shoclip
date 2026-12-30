//! 保存するファイルの名前。

use jiff::civil::DateTime;

/// macOS のスクリーンショットと同じ形にする。`:` はファイル名に使えないので `.` で区切る。
#[must_use]
pub fn stem(at: DateTime) -> String {
    format!("ShoClip {}", at.strftime("%Y-%m-%d %H.%M.%S"))
}

/// 同じ名前があるときに、2番目から番号を付ける。
#[must_use]
pub fn numbered(stem: &str, number: u32, extension: &str) -> String {
    if number < 2 {
        format!("{stem}.{extension}")
    } else {
        format!("{stem} {number}.{extension}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_name_says_when_it_was_recorded() {
        let stem = stem(date(2026, 1, 2).at(3, 4, 5, 0));

        assert_eq!(numbered(&stem, 1, "mp4"), "ShoClip 2026-01-02 03.04.05.mp4");
        assert_eq!(
            numbered(&stem, 2, "gif"),
            "ShoClip 2026-01-02 03.04.05 2.gif"
        );
    }
}
