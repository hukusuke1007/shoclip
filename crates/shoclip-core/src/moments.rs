//! 動画を見られない相手（AI エージェント）に渡す、代表のコマを選ぶ。

/// これより小さい変化は、数えない（画面の広さに対する割合）。カーソルの点滅など。
const NOISE: f64 = 0.0005;
/// 変わらない時間がこれだけ続いたら、動き終わった画面とみなす（秒）。
const SETTLED: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub seconds: f64,
    /// 前のコマから変わった割合（0 から 1）
    pub change: f64,
}

/// 選んだコマの番号を、早い順に返す。多くても `most` 枚。
///
/// 動き終わった画面を先に選ぶ。枚数が余れば、動いている途中を、変化の量が等しくなるように足す。
#[must_use]
pub fn moments(steps: &[Step], most: usize) -> Vec<usize> {
    let Some(last) = steps.len().checked_sub(1) else {
        return Vec::new();
    };
    let moves: Vec<usize> = (1..=last).filter(|at| steps[*at].change > NOISE).collect();

    let mut still = Vec::new();
    let mut from = 0;
    for at in &moves {
        if steps[*at].seconds - steps[from].seconds >= SETTLED {
            still.push(at - 1);
        }
        from = *at;
    }
    still.push(last);
    if still.len() >= most {
        return spread(still.len(), most).map(|at| still[at]).collect();
    }

    let mut picked = still;
    picked.extend(halfway(steps, &moves, most - picked.len()));
    picked.sort_unstable();
    picked.dedup();
    picked
}

/// 動いているコマから、変化の量を等しく分ける所を選ぶ。
fn halfway(steps: &[Step], moves: &[usize], count: usize) -> Vec<usize> {
    let mut total = 0.0;
    let sums: Vec<f64> = moves
        .iter()
        .map(|at| {
            total += steps[*at].change;
            total
        })
        .collect();
    (0..count.min(moves.len()))
        .filter_map(|at| {
            #[allow(clippy::cast_precision_loss)]
            let until = total * (at as f64 + 0.5) / count.min(moves.len()) as f64;
            moves.get(sums.partition_point(|sum| *sum < until)).copied()
        })
        .collect()
}

/// 両端を含めて、`count` 個から `most` 個を等しい間隔で選ぶ。
fn spread(count: usize, most: usize) -> impl Iterator<Item = usize> {
    (0..most).map(move |at| at * (count - 1) / (most - 1).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.1 秒ごとのコマ。
    fn steps(changes: &[f64]) -> Vec<Step> {
        let mut seconds = 0.0;
        changes
            .iter()
            .map(|change| {
                seconds += 0.1;
                Step {
                    seconds,
                    change: *change,
                }
            })
            .collect()
    }

    #[test]
    fn a_still_clip_needs_one_picture() {
        assert_eq!(moments(&steps(&[1.0, 0.0, 0.0001, 0.0]), 12), [3]);
        assert_eq!(moments(&[], 12), [] as [usize; 0]);
    }

    #[test]
    fn each_screen_is_picked_just_before_it_changes() {
        let mut changes = [0.0; 20];
        changes[6] = 0.5;
        changes[12] = 0.01;

        let picked = moments(&steps(&changes), 3);

        assert_eq!(picked, [5, 11, 19]);
    }

    #[test]
    fn a_long_motion_is_spread_out() {
        let picked = moments(&steps(&[0.05; 101]), 5);

        assert_eq!(picked, [13, 38, 63, 88, 100]);
    }

    #[test]
    fn many_screens_are_thinned_evenly() {
        let changes: Vec<f64> = (0..200)
            .map(|at| if at % 10 == 9 { 0.3 } else { 0.0 })
            .collect();
        let picked = moments(&steps(&changes), 4);

        assert_eq!(picked.len(), 4);
        assert_eq!((picked[0], picked[3]), (8, 199));
    }
}
