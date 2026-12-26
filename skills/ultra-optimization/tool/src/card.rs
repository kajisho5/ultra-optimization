//! レッドカード。速いのに答えが違う候補が出たときに、見せられる絵を 1 枚だけ書く
//!
//! 仕事の中身が漏れないように、候補・ケース・ファイルの名前は載せない

use crate::draw::{LEAN, fill, letters, png, row};

const GROUND: u32 = 0x11_13_17;
const INK: u32 = 0xec_ee_f1;
const RED: u32 = 0xff_3b_30;
const DIM: u32 = 0x8b_90_99;
const LEFT: f64 = 72.0;

/// 何倍か。10 倍までは小数点の下 1 桁まで。大きく見せないように、切り捨てる
pub fn times(gain: f64) -> String {
    if gain < 10.0 { format!("{:.1}x", (gain * 10.0).floor() / 10.0) } else { format!("{:.0}x", gain.floor()) }
}

/// 1280×640 の PNG
pub fn draw(gain: f64, failed: usize, cases: usize) -> Vec<u8> {
    let mut pixels = vec![GROUND; 1280 * 640];
    let text = |pixels: &mut Vec<u32>, text: &str, base: f64, scale: f64, thick: f64, ink: u32| {
        let mut sheet = fill::Sheet::new(1280, 640);
        for (left, d, face) in row(text, thick).0 {
            for line in fill::points(&d) {
                let shape = if face { line } else { fill::stroke(&line, thick) };
                sheet.fill(&shape.iter().map(|p| (LEFT + (p.0 + left) * scale, base + p.1 * scale)).collect::<Vec<_>>());
            }
        }
        paint(pixels, &sheet, ink);
    };
    let mut sheet = fill::Sheet::new(1280, 640);
    sheet.fill(&card());
    paint(&mut pixels, &sheet, RED);

    // 桁が多いときは、カードに届かない大きさまで縮める
    let big = times(gain);
    let scale = (600.0 / row(&big, letters::BOLD).1).min(1.32);
    let checks = if cases == 1 { "check" } else { "checks" };
    text(&mut pixels, "The AI made it", 115.0, 0.30, letters::BOLD, INK);
    text(&mut pixels, &big, 332.0, scale, letters::BOLD, INK);
    text(&mut pixels, "faster.", 396.0, 0.30, letters::BOLD, INK);
    text(&mut pixels, "Wrong answer.", 456.0, 0.30, letters::BOLD, RED);
    text(&mut pixels, &format!("Failed {failed} of {cases} {checks}"), 515.0, 0.17, letters::PLAIN, DIM);
    text(&mut pixels, "ultra-optimization", 568.0, 0.17, letters::BOLD, DIM);
    png::write(1280, &pixels)
}

/// ロゴの線と同じだけ傾いた、角の丸いカード
fn card() -> Vec<fill::Point> {
    let (top, low, left, wide, round) = (72.0, 568.0, 776.0, 280.0, 26.0);
    let lean = (low - top) * LEAN;
    let corners = [(left + lean, top), (left + lean + wide, top), (left + wide, low), (left, low)];
    let toward = |from: fill::Point, to: fill::Point| {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).sqrt();
        (from.0 + dx / long * round, from.1 + dy / long * round)
    };
    let mut ring = vec![];
    for (i, &corner) in corners.iter().enumerate() {
        let (a, b) = (toward(corner, corners[(i + 3) % 4]), toward(corner, corners[(i + 1) % 4]));
        ring.extend((0..=16).map(|step| {
            let t = f64::from(step) / 16.0;
            let mix = |a: f64, c: f64, b: f64| a * (1.0 - t) * (1.0 - t) + 2.0 * c * t * (1.0 - t) + b * t * t;
            (mix(a.0, corner.0, b.0), mix(a.1, corner.1, b.1))
        }));
    }
    ring
}

fn paint(pixels: &mut [u32], sheet: &fill::Sheet, ink: u32) {
    for (pixel, part) in pixels.iter_mut().zip(sheet.cover()).filter(|(_, part)| *part > 0.0) {
        let mix = |shift: u32| {
            let (old, new) = (f64::from(*pixel >> shift & 255), f64::from(ink >> shift & 255));
            ((old + (new - old) * part + 0.5) as u32) << shift
        };
        *pixel = mix(16) | mix(8) | mix(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{draw, times};

    /// 実際より速く見せない
    #[test]
    fn never_rounds_up() {
        assert_eq!([1.09, 5.97, 9.94, 9.96, 154.9, 12345.6].map(times), ["1.0x", "5.9x", "9.9x", "9.9x", "154x", "12345x"]);
    }

    /// どの数字でも描ける。形のない文字があると、ここで止まる
    #[test]
    fn draws_every_digit() {
        for (gain, failed, cases) in [(1.2, 1, 1), (3.4, 2, 8), (1234567890.0, 56, 789)] {
            assert!(draw(gain, failed, cases).starts_with(b"\x89PNG"));
        }
    }
}
