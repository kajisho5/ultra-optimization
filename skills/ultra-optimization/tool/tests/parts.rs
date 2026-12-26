//! 部品を、遅くても正しい書き方と比べる。種は固定してある

#[path = "../../parts/near.rs"]
#[allow(dead_code)]
mod near;
#[path = "../../parts/numbers.rs"]
#[allow(dead_code)]
mod numbers;
#[path = "../../parts/threads.rs"]
#[allow(dead_code)]
mod threads;

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.roll() % n
    }
}

/// 近い組が 1 つも抜けず、同じ組が 2 回出ることもない
#[test]
fn near_misses_nothing() {
    let mut dice = Dice(5);
    let check = |points: &[(i64, i64)], reach: i64| {
        let side = reach.max(0) + 1;
        let close = |a: usize, b: usize| {
            let (dx, dy) = (i128::from(points[a].0) - i128::from(points[b].0), i128::from(points[a].1) - i128::from(points[b].1));
            // 端どうしの差の 2 乗は、i128 にも入らない
            reach >= 0 && dx.abs().max(dy.abs()) <= i128::from(reach) && dx * dx + dy * dy <= i128::from(reach) * i128::from(reach)
        };
        let near = near::Near::new(points.len(), |i| (points[i].0.div_euclid(side), points[i].1.div_euclid(side)));
        let mut found = vec![];
        for cell in 0..near.cells() {
            for a in near.own(cell) {
                for b in near.around(cell).into_iter().flatten() {
                    let (a, b) = (near.order[a] as usize, near.order[b] as usize);
                    if close(a, b) {
                        found.push((a, b));
                    }
                }
            }
        }
        found.sort_unstable();
        let want: Vec<_> = (0..points.len()).flat_map(|a| (0..points.len()).map(move |b| (a, b))).filter(|&(a, b)| close(a, b)).collect();
        assert_eq!(found, want, "reach {reach}, {points:?}");
    };
    check(&[], 3);
    check(&[(7, -7)], 0);
    check(&[(i64::MIN, i64::MIN), (i64::MAX, i64::MAX), (i64::MIN, i64::MAX), (i64::MIN + 1, i64::MIN)], 0);
    check(&[(i64::MIN, i64::MIN), (i64::MAX, i64::MAX), (i64::MAX - 3, i64::MAX)], 3);
    for round in 0..300 {
        let (count, wide, reach) = (dice.below(60), 1 + dice.below(80), dice.below(12) as i64 - 1);
        let mut one = || dice.below(wide) as i64 - (wide / 2) as i64;
        let points: Vec<_> = (0..count).map(|i| if round % 3 == 0 && i % 2 == 0 { (0, 0) } else { (one(), one()) }).collect();
        check(&points, reach);
    }
}

#[test]
fn threads_keep_the_order() {
    for count in [0, 1, 2, 3, 7, 64, 1000] {
        assert_eq!(threads::map(count, |i| i * i), (0..count).map(|i| i * i).collect::<Vec<_>>());
        for size in [0, 1, 3, 64, 5000] {
            let mut out = vec![0; count];
            threads::fill(&mut out, size, |i, piece| piece.iter_mut().enumerate().for_each(|(j, x)| *x += i * size.max(1) + j + 1));
            assert_eq!(out, (1..=count).collect::<Vec<_>>(), "{count} {size}");
        }
    }
    assert!(std::panic::catch_unwind(|| threads::map(50, |i| assert!(i != 30))).is_err());
    assert!(std::panic::catch_unwind(|| threads::fill(&mut [0; 50], 1, |i, _| assert!(i != 30))).is_err());
}

#[test]
fn lines_are_whole() {
    let mut dice = Dice(9);
    for _ in 0..2000 {
        let text: Vec<u8> = (0..dice.below(40)).map(|_| if dice.below(4) == 0 { b'\n' } else { b'a' }).collect();
        let count = dice.below(8) as usize;
        let parts = threads::lines(&text, count);
        assert_eq!(parts.concat(), text);
        assert!(parts.len() <= count.max(1) && parts.iter().rev().skip(1).all(|p| p.ends_with(b"\n")), "{parts:?}");
    }
}

/// 標準の読み書きと、失敗する入力も含めて同じ
#[test]
fn numbers_are_the_same() {
    let check = |text: &str| {
        assert_eq!(numbers::u64(text.as_bytes()), text.parse().ok(), "{text:?}");
        assert_eq!(numbers::i64(text.as_bytes()), text.parse().ok(), "{text:?}");
    };
    for text in ["", "+", "-", "+-1", "-+1", "--1", "++1", " 1", "1 ", "1_0", "0", "-0", "+0", "٣", "1a", "/", ":", "0000000000000000000000000000001"] {
        check(text);
    }
    for edge in [i128::from(i64::MIN), i128::from(i64::MAX), i128::from(u64::MAX), 0, 9_999_999_999_999_999_999, 10_i128.pow(20)] {
        for n in edge - 2..=edge + 2 {
            [format!("{n}"), format!("+{n}"), format!("000{n}"), format!("{n}0"), format!("{n}x")].iter().for_each(|text| check(text));
        }
    }
    let mut dice = Dice(3);
    for _ in 0..200_000 {
        let long = dice.below(23) as usize;
        let text: String = (0..long).map(|_| if dice.below(60) == 0 { ['+', '-', ' ', 'x', '.', 'é'][dice.below(6) as usize] } else { (b'0' + dice.below(10) as u8) as char }).collect();
        check(&text);
        let n = dice.roll() >> dice.below(64);
        let (mut out, signed) = (vec![], (n as i64).wrapping_neg());
        numbers::push(&mut out, n);
        numbers::push_signed(&mut out, signed);
        assert_eq!(String::from_utf8(out).unwrap(), format!("{n}{signed}"));
    }
    let mut out = vec![];
    [i64::MIN, -1, 0, 1, i64::MAX].iter().for_each(|&n| numbers::push_signed(&mut out, n));
    numbers::push(&mut out, u64::MAX);
    assert_eq!(String::from_utf8(out).unwrap(), format!("{}-101{}{}", i64::MIN, i64::MAX, u64::MAX));
}
