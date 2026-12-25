//! 文字の形。まっすぐな線と円弧だけで組む。小文字の高さを 100 とする

use crate::f;

/// ロゴの線の太さ
pub const BOLD: f64 = 17.0;
/// 小さく読ませる文の線の太さ
pub const PLAIN: f64 = 13.0;

pub struct Letter {
    pub wide: f64,
    /// 太さのある線で描く道
    pub line: String,
    /// 塗る形。斜めの線は、上と下を水平に切るために、形で持つ
    pub face: String,
}

/// 並べたときに空いて見える所だけ、間を詰める。ほかは 20
pub fn gap(a: char, b: char) -> f64 {
    match (a, b) {
        ('r', 't') => 4.0,
        ('r', 'a') => 6.0,
        ('z', 'a') => 10.0,
        ('o', 'p') | ('p', 't') => 12.0,
        ('t', 'r' | 'i') | ('i', 'z') | ('a', 't' | '-') => 14.0,
        ('i', 'o') => 15.0,
        ('l', 't') => 18.0,
        // ここから下は、ロゴにない並び
        ('a' | 's', 's' | 't') | ('f', 'a') | ('g' | 'e' | 'c', 'e' | 'a' | 'o' | 't') | ('o', 'd') | ('d', 'e') | ('w', 'i' | 'e') | ('s', 'w') => 14.0,
        ('k', 'e') | ('e', 'r') | ('t', 'h' | ',' | '.') | ('r', '.') => 12.0,
        _ => 20.0,
    }
}

/// 斜めの線。`from` から `to` へ、上と下を水平に切る
fn bar(from: (f64, f64), to: (f64, f64), thick: f64) -> String {
    let slope = (to.0 - from.0) / (to.1 - from.1);
    let half = thick * (1.0 + slope * slope).sqrt() / 2.0;
    crate::path(&[(from.0 - half, from.1), (from.0 + half, from.1), (to.0 + half, to.1), (to.0 - half, to.1)])
}

pub fn letters(c: char, w: f64) -> Letter {
    let (h, n) = (w / 2.0, 28.0); // n は、u・n・m・r の曲がりの半径
    let (r, top, low) = (50.0 - h, -100.0 + h + n, -h - n);
    let ring = |x: f64| format!("M{0} -50A{2} {2} 0 1 1 {1} -50A{2} {2} 0 1 1 {0} -50", f(x - r), f(x + r), f(r));
    let bend = |x: f64, end: String| format!("M{} {}A{2} {2} 0 0 1 {end}", f(x), f(top), f(n));
    let arch = |high: &str| format!("M{} 0V{high}", f(h)) + &bend(h, format!("{} {}V0", f(h + 2.0 * n), f(top)));
    let mut face = String::new();
    let (wide, line) = match c {
        'u' => (2.0 * n + w, format!("M{0} -100V{1}A{2} {2} 0 0 0 {3} {1}M{3} -100V0", f(h), f(low), f(n), f(h + 2.0 * n))),
        'l' => (w, format!("M{} -142V0", f(h))),
        't' => (47.0, format!("M{} -132V{}A20 20 0 0 0 {} {}H47M-6 {}H47", f(h + 6.0), f(-h - 20.0), f(h + 26.0), f(-h), f(-100.0 + h))),
        'r' => (46.0, format!("M{} 0V-100", f(h)) + &bend(h, format!("{} {}H46", f(h + n), f(-100.0 + h)))),
        'a' => (100.0, ring(50.0) + &format!("M{} -100V0", f(100.0 - h))),
        'o' => (100.0, ring(50.0)),
        'p' => (100.0, ring(50.0) + &format!("M{} -100V42", f(h))),
        'i' => (w, format!("M{0} -100V0M{0} -142V-122", f(h))),
        'm' => (4.0 * n + w, arch("-100") + &bend(h + 2.0 * n, format!("{} {}V0", f(h + 4.0 * n), f(top)))),
        'z' => (70.0, format!("M2 {}H62L8 {}H70", f(-100.0 + h), f(-h))),
        'n' => (2.0 * n + w, arch("-100")),
        // ここから下は、ロゴにない文字
        'h' => (2.0 * n + w, arch("-142")),
        'd' => (100.0, ring(50.0) + &format!("M{} -142V0", f(100.0 - h))),
        'c' => (88.0, format!("M{0} {1}A{3} {3} 0 1 0 {0} {2}", f(50.0 + r * 0.743), f(-50.0 - r * 0.669), f(-50.0 + r * 0.669), f(r))),
        'e' => (98.0, format!("M{} -50H{}A{4} {4} 0 1 0 {} {}", f(w), f(100.0 - h), f(50.0 + r * 0.707), f(-50.0 + r * 0.707), f(r))),
        'g' => (100.0, ring(50.0) + &format!("M{0} -100V{1}A30 30 0 0 1 {2} {3}H16", f(100.0 - h), f(12.0 - h), f(70.0 - h), f(42.0 - h))),
        's' => {
            let q = (50.0 - h) / 2.0;
            (72.0, format!("M64 {0}H{1}A{4} {4} 0 0 0 {1} -50H{2}A{4} {4} 0 0 1 {2} {3}H6", f(-100.0 + h), f(h + q), f(72.0 - h - q), f(-h), f(q)))
        }
        'f' => (44.0, format!("M{} 0V{}A20 20 0 0 1 {} {}H46M-6 {}H42", f(h + 6.0), f(-122.0 + h), f(h + 26.0), f(-142.0 + h), f(-100.0 + h))),
        'k' => {
            face = bar((70.0 - h, -100.0), (w * 0.6, -36.0), w) + &bar((w * 1.9, -58.0), (74.0 - h, 0.0), w);
            (74.0, format!("M{} -142V0", f(h)))
        }
        'w' => {
            let x = [h + 1.0, 36.0, 64.0, 92.0, 127.0 - h];
            face = [(0, 1), (2, 1), (2, 3), (4, 3)].map(|(a, b)| bar((x[a], -100.0), (x[b], 0.0), w)).concat();
            (128.0, String::new())
        }
        'M' => {
            face = bar((w, -142.0), (64.0, -34.0), w) + &bar((128.0 - w, -142.0), (64.0, -34.0), w);
            (128.0, format!("M{} -142V0M{} -142V0", f(h), f(128.0 - h)))
        }
        '.' => (w * 1.15, format!("M{} {}V0", f(h), f(-w * 1.15))),
        ',' => {
            face = bar((h + 3.0, -w * 1.15), (h - 6.0, 24.0), w);
            (w * 1.2, String::new())
        }
        _ => panic!("形のない文字: {c}"),
    };
    Letter { wide, line, face }
}
