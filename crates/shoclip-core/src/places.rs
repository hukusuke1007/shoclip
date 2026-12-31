//! エージェントが選べる画面と窓。座標は、すべての画面を通した位置で、左上が原点。

use crate::geometry::{Point, Rect, Size};

#[derive(Debug, Clone, PartialEq)]
pub struct Display {
    pub id: u32,
    pub place: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: u32,
    pub app: String,
    /// アプリのバンドル ID
    pub bundle: String,
    pub title: String,
    pub place: Rect,
}

/// `wanted` に当てはまる窓。ID か、アプリ名か題名で探す。1つに決まらなければ、当てはまるものをすべて返す。
///
/// `host` は、頼んだコマンドを動かしているアプリのバンドル ID。その窓の題名には、フォルダの名前や、`wanted` を含む
/// コマンドそのものが出ていることが多い。撮りたい窓と取り違えないように、アプリ名だけで探す。
#[must_use]
pub fn find<'a>(windows: &'a [Window], wanted: &str, host: Option<&str>) -> Vec<&'a Window> {
    if let Ok(id) = wanted.parse::<u32>()
        && let Some(window) = windows.iter().find(|one| one.id == id)
    {
        return vec![window];
    }
    let wanted = wanted.trim().to_lowercase();
    if wanted.is_empty() {
        return Vec::new();
    }
    let matching = |is: fn(&str, &str) -> bool| {
        let windows = windows.iter().filter(|one| {
            let is_host = host == Some(one.bundle.as_str());
            is(&one.app.to_lowercase(), &wanted)
                || !is_host && is(&one.title.to_lowercase(), &wanted)
        });
        windows.collect::<Vec<_>>()
    };
    let same = matching(|name, wanted| name == wanted);
    if same.len() == 1 {
        return same;
    }
    matching(|name, wanted| name.contains(wanted))
}

/// 窓が一番大きく重なっている画面と、その画面の中での、窓の見えている範囲。
#[must_use]
pub fn shown_on(window: Rect, displays: &[Display]) -> Option<(u32, Rect)> {
    let shown = displays.iter().filter_map(|display| {
        let Rect { x, y, .. } = display.place;
        let size = Size {
            width: display.place.width,
            height: display.place.height,
        };
        let shown = part(
            Rect::new(window.x - x, window.y - y, window.width, window.height),
            size,
        )?;
        Some((display.id, shown))
    });
    shown.max_by(|(_, a), (_, b)| (a.width * a.height).total_cmp(&(b.width * b.height)))
}

/// 場所 `window` の窓が、`covers` の窓に隠れて、どの画面でも見えないか。
#[must_use]
pub fn is_hidden(window: Rect, covers: &[Rect], displays: &[Display]) -> bool {
    let mut shown: Vec<_> = displays
        .iter()
        .filter_map(|display| overlap(window, display.place))
        .collect();
    for cover in covers {
        shown = shown
            .into_iter()
            .flat_map(|piece| without(piece, *cover))
            .collect();
    }
    shown.is_empty()
}

fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = (a.right().min(b.right()), a.bottom().min(b.bottom()));
    Some(Rect::new(x, y, right - x, bottom - y)).filter(|one| is_seen(*one))
}

/// `piece` から `cover` を切り取った残り。
fn without(piece: Rect, cover: Rect) -> Vec<Rect> {
    let Some(cut) = overlap(piece, cover) else {
        return vec![piece];
    };
    let Rect { x, y, width, .. } = piece;
    let around = [
        Rect::new(x, y, width, cut.y - y),
        Rect::new(x, cut.bottom(), width, piece.bottom() - cut.bottom()),
        Rect::new(x, cut.y, cut.x - x, cut.height),
        Rect::new(cut.right(), cut.y, piece.right() - cut.right(), cut.height),
    ];
    around.into_iter().filter(|one| is_seen(*one)).collect()
}

/// 1ポイントに満たない隙間は、計算の誤差とみなす。
fn is_seen(piece: Rect) -> bool {
    piece.width >= 1.0 && piece.height >= 1.0
}

/// `region` のうち、大きさ `size` の中にある所。押し間違いほど小さければ `None`。
#[must_use]
pub fn part(region: Rect, size: Size) -> Option<Rect> {
    let sides = [region.x, region.y, region.width, region.height];
    if sides.iter().any(|side| !side.is_finite()) || region.width < 0.0 || region.height < 0.0 {
        return None;
    }
    let (from, to) = (
        Point {
            x: region.x,
            y: region.y,
        },
        Point {
            x: region.right(),
            y: region.bottom(),
        },
    );
    Some(Rect::dragged(from, to, size)).filter(|part| !part.is_click())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size {
        width: 1000.0,
        height: 800.0,
    };

    #[test]
    fn a_window_is_found_on_the_display_that_shows_most_of_it() {
        let displays = [(1, 0.0), (2, 1000.0)].map(|(id, x)| Display {
            id,
            place: Rect::new(x, 0.0, 1000.0, 800.0),
        });
        let across = Rect::new(900.0, 100.0, 400.0, 300.0);
        let expected = Rect::new(0.0, 100.0, 300.0, 300.0);
        assert_eq!(shown_on(across, &displays), Some((2, expected)));

        let nowhere = Rect::new(5000.0, 0.0, 400.0, 300.0);
        assert_eq!(shown_on(nowhere, &displays), None);
    }

    #[test]
    fn a_window_is_hidden_only_when_every_visible_part_is_covered() {
        let displays = [(1, 0.0), (2, 1000.0)].map(|(id, x)| Display {
            id,
            place: Rect::new(x, 0.0, 1000.0, 800.0),
        });
        let window = Rect::new(100.0, 100.0, 400.0, 300.0);
        let is_hidden = |window, covers: &[Rect]| is_hidden(window, covers, &displays);

        assert!(!is_hidden(window, &[]));
        assert!(is_hidden(window, &[window]));
        // 右下の角だけが見えている。
        assert!(!is_hidden(
            window,
            &[
                Rect::new(0.0, 0.0, 499.0, 800.0),
                Rect::new(0.0, 0.0, 1000.0, 399.0)
            ]
        ));
        // 1つでは足りなくても、合わせて隠す。
        let halves = [
            Rect::new(50.0, 50.0, 250.0, 400.0),
            Rect::new(300.0, 100.0, 300.0, 300.0),
        ];
        assert!(!is_hidden(window, &halves[..1]) && !is_hidden(window, &halves[1..]));
        assert!(is_hidden(window, &halves));
        // 真ん中だけが隠れている。
        assert!(!is_hidden(window, &[Rect::new(200.0, 200.0, 100.0, 100.0)]));

        // 2つの画面にまたがる窓は、片方で見えていればよい。
        let across = Rect::new(900.0, 100.0, 400.0, 300.0);
        let left = Rect::new(0.0, 0.0, 1000.0, 800.0);
        assert!(!is_hidden(across, &[left]));
        // 画面の外にはみ出した所は、隠れていなくても見えない。
        let over = Rect::new(-300.0, 100.0, 400.0, 300.0);
        assert!(is_hidden(over, &[left]));
    }

    fn window(id: u32, app: &str, title: &str) -> Window {
        Window {
            id,
            app: app.into(),
            bundle: format!("com.example.{app}"),
            title: title.into(),
            place: Rect::new(0.0, 0.0, 800.0, 600.0),
        }
    }

    /// `wanted` で見つかる窓の ID。
    fn found(windows: &[Window], wanted: &str) -> Vec<u32> {
        let host = Some("com.example.Terminal");
        find(windows, wanted, host)
            .iter()
            .map(|one| one.id)
            .collect()
    }

    #[test]
    fn a_window_is_found_by_its_id_or_a_part_of_its_name() {
        let windows = [
            window(10, "Safari", "2048 で遊ぶ"),
            window(11, "Notes", "Safari の使い方"),
            window(12, "MyApp", "設定"),
        ];
        assert_eq!(found(&windows, "12"), [12]);
        assert_eq!(found(&windows, "myapp"), [12]);
        assert_eq!(found(&windows, "設"), [12]);
        // その ID の窓がなければ、名前とみなす。
        assert_eq!(found(&windows, "2048"), [10]);
        // 同じ名前の窓が1つなら、名前の一部が当てはまるものより先に選ぶ。
        assert_eq!(found(&windows, "safari"), [10]);
        // 1つに決まらない。
        assert_eq!(found(&windows, "saf"), [10, 11]);
        assert!(found(&windows, "Chrome").is_empty());
        assert!(found(&windows, " ").is_empty());
    }

    #[test]
    fn two_windows_with_the_same_name_are_both_returned() {
        let windows = [window(1, "MyApp", "A"), window(2, "MyApp", "B")];
        assert_eq!(found(&windows, "MyApp"), [1, 2]);
        assert_eq!(found(&windows, "B"), [2]);
    }

    /// 窓が出るのを待っている間に、頼んだコマンドを動かしているターミナルを撮らない。
    #[test]
    fn the_title_of_the_terminal_running_the_command_is_ignored() {
        let own = window(1, "Terminal", "shoclip record --window MyApp -- pnpm e2e");
        assert!(found(std::slice::from_ref(&own), "MyApp").is_empty());
        assert_eq!(found(std::slice::from_ref(&own), "terminal"), [1]);
        assert_eq!(found(&[own, window(2, "MyApp", "")], "MyApp"), [2]);
    }

    #[test]
    fn a_region_is_cut_at_the_edges_and_strange_ones_are_refused() {
        let cut = part(Rect::new(900.0, -50.0, 400.0, 300.0), SIZE);
        assert_eq!(cut, Some(Rect::new(900.0, 0.0, 100.0, 250.0)));
        for strange in [
            Rect::new(0.0, 0.0, 5.0, 300.0),
            Rect::new(300.0, 300.0, -200.0, -200.0),
            Rect::new(f64::NAN, 0.0, 100.0, 100.0),
            Rect::new(2000.0, 0.0, 100.0, 100.0),
        ] {
            assert_eq!(part(strange, SIZE), None, "{strange:?}");
        }
    }
}
