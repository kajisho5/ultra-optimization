//! ロゴ、ホームページ、レッドカードが、いっしょに使うもの：線の傾き、文字の形、塗り、PNG

pub mod fill;
pub mod letters;
pub mod png;

/// 線の傾き。高さ 1 あたり、上がどれだけ右へ寄るか
pub const LEAN: f64 = 0.36;

/// 小数点の下 1 桁まで
pub fn f(v: f64) -> String {
    if v.abs() < 0.05 {
        return "0".into();
    }
    format!("{v:.1}").trim_end_matches('0').trim_end_matches('.').into()
}

/// 傾いた線 1 本の、4 つの角。x は真ん中、y は上の端
pub fn slat(x: f64, y: f64, wide: f64, high: f64) -> [fill::Point; 4] {
    let k = high * LEAN / 2.0;
    [(x - wide / 2.0 + k, y), (x + wide / 2.0 + k, y), (x + wide / 2.0 - k, y + high), (x - wide / 2.0 - k, y + high)]
}
pub fn path(points: &[fill::Point]) -> String {
    let all: Vec<String> = points.iter().map(|p| format!("{} {}", f(p.0), f(p.1))).collect();
    format!("M{}Z", all.join("L"))
}

/// 並べた文字。`(左の端, 形, 塗る形か)` と、全体の幅。ハイフンは、印と同じ、右へ行くほど細くなる線
pub fn row(text: &str, wide: f64) -> (Vec<(f64, String, bool)>, f64) {
    let (mut out, mut x) = (vec![], 0.0);
    for (i, c) in text.char_indices() {
        let next = text[i + c.len_utf8()..].chars().next();
        match c {
            '-' => {
                let dash: String = (0..5).map(f64::from).map(|j| path(&slat(x + 8.0 + 11.5 * j, -62.0, 9.4 * (1.0 - j / 5.4), 24.0))).collect();
                out.push((0.0, dash, true));
                x += 8.0 + 11.5 * 4.0 + 22.0;
            }
            ' ' => x += 34.0,
            _ => {
                let letter = letters::letters(c, wide);
                out.push((x, letter.line, false));
                if !letter.face.is_empty() {
                    out.push((x, letter.face, true));
                }
                x += letter.wide + next.map_or(0.0, |next| letters::gap(c, next));
            }
        }
    }
    (out, x)
}
