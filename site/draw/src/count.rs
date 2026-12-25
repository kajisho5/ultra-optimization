//! 素数を数える 5 つの実装。どれも [from, to) の中の素数の数を返す

/// 仕様をそのまま書いた、遅くて正しい実装
pub fn reference(from: u32, to: u32) -> u32 {
    let mut found = 0;
    for n in from.max(2)..to {
        let mut d = 2;
        while d * d <= n && n % d != 0 {
            d += 1;
        }
        found += u32::from(d * d > n);
    }
    found
}

/// 偶数では割らない
pub fn odd(from: u32, to: u32) -> u32 {
    let mut found = u32::from(from <= 2 && 2 < to);
    for n in (from.max(3) | 1..to).step_by(2) {
        let mut d = 3;
        while d * d <= n && n % d != 0 {
            d += 2;
        }
        found += u32::from(d * d > n);
    }
    found
}

/// 素数でだけ割る
pub fn primes(small: &[u32], from: u32, to: u32) -> u32 {
    let mut found = u32::from(from <= 2 && 2 < to);
    for n in (from.max(3) | 1..to).step_by(2) {
        let d = small.iter().find(|&&d| d * d > n || n % d == 0).unwrap_or(&n);
        found += u32::from(d * d > n);
    }
    found
}

/// 割らない。素数の倍数を消して、残りを数える
pub fn sieve(small: &[u32], mark: &mut [u8], from: u32, to: u32) -> u32 {
    let mark = &mut mark[..(to - from) as usize];
    mark.fill(1);
    for &d in small {
        if d * d >= to {
            break;
        }
        let first = (d * d).max(from.div_ceil(d) * d) - from;
        mark.iter_mut().skip(first as usize).step_by(d as usize).for_each(|m| *m = 0);
    }
    mark.iter().skip(2usize.saturating_sub(from as usize)).map(|&m| u32::from(m)).sum()
}
