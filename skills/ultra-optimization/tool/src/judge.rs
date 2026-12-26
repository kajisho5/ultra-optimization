//! 速さの勝ち負けを決める式。ホームページの競走も、これを使う

/// 相手の時間 ÷ 自分の時間 を往復ごとに並べたものから、`(比の中央値, 判定)` を出す。
///
/// 中央値だけで決めると、たまたま速かった 1 回に引っぱられる。4 分の 3 の往復で
/// 差が出ていて、中央値も `min_gain` を超えたときだけ勝ち負けを認める。
pub fn judge(ratios: &mut [f64], min_gain: f64) -> (f64, &'static str) {
    ratios.sort_unstable_by(f64::total_cmp);
    let [low, middle, high] = [1, 2, 3].map(|q| quarter(ratios, q));
    let verdict = if low > 1.0 && middle >= min_gain {
        "faster"
    } else if high < 1.0 && middle <= 1.0 / min_gain {
        "slower"
    } else {
        "no difference"
    };
    (middle, verdict)
}

/// 並べ替えた値の、下から 4 分の `q` の所。両端の外にも値がありうるとみなす数え方（n + 1 で割る）
fn quarter(sorted: &[f64], q: usize) -> f64 {
    let n = sorted.len();
    if n < 2 {
        return sorted.first().copied().unwrap_or(1.0);
    }
    let place = q * (n + 1);
    let at = (place / 4).clamp(1, n - 1);
    let part = place as f64 - 4.0 * at as f64;
    (sorted[at - 1] * (4.0 - part) + sorted[at] * part) / 4.0
}

pub fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let n = sorted.len();
    match n {
        0 => 0.0,
        _ => (sorted[(n - 1) / 2] + sorted[n / 2]) / 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::{judge, median};

    /// Python の statistics.quantiles（n=4）と median で出した答え
    #[test]
    fn known_answers() {
        assert_eq!(judge(&mut [1.1, 1.2, 1.3, 1.4], 1.03), (1.25, "faster"));
        assert_eq!(judge(&mut [3.0, 1.0, 2.0, 5.0, 4.0], 1.03), (3.0, "faster"));
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
    }

    /// 中央値が速くても、4 分の 1 より多くの往復で負けていたら、差なしとする
    #[test]
    fn a_lucky_win_does_not_count() {
        assert_eq!(judge(&mut [0.9, 0.95, 0.99, 1.2, 1.3, 1.3, 1.3], 1.03).1, "no difference");
        assert_eq!(judge(&mut [1.01, 1.02, 1.02, 1.02, 1.01], 1.03).1, "no difference");
        assert_eq!(judge(&mut [0.8, 0.8, 0.7, 0.9, 0.8], 1.03).1, "slower");
    }
}
