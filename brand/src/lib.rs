//! ロゴとホームページが、いっしょに使うもの：線の傾き、文字の形、塗り、PNG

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
