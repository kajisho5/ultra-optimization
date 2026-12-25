//! 競走の計算。5 つの実装に、1 コマごとに同じ時間を渡す。線 1 本は、数の範囲 1 つ分の答え

use crate::{count, now};

pub const LINES: usize = 64;
pub const LANES: usize = 5;

#[derive(Clone, Copy)]
pub struct Lane {
    next: u32,
    part: u32,
    /// 答えが出た範囲の数
    pub line: usize,
    pub found: [u32; LINES],
    pub ms: f64,
}
const LANE: Lane = Lane { next: 0, part: 0, line: 0, found: [0; LINES], ms: 0.0 };

pub struct Race {
    pub lanes: [Lane; LANES],
    pub step: u32,
    share: f64,
    small: [u32; 460],
    primes: usize,
    mark: [u8; 160_000],
}

impl Race {
    pub const fn new() -> Self {
        Race { lanes: [LANE; LANES], step: 0, share: 0.0, small: [0; 460], primes: 0, mark: [0; 160_000] }
    }
    /// この端末で参照実装が 0.3〜0.9 秒ほどかかる範囲を選んで、スタートに並べる。どこまで数えるかを返す
    pub fn ready(&mut self) -> u32 {
        let (start, mut n) = (now(), 1_000_000);
        while now() - start < 4.0 {
            count::reference(n, n + 512);
            n += 512;
        }
        // 100 万の近くで 1 つを調べる時間から、100 万まで全部の時間を見積もる（実測の比 704）
        let million = (now() - start) / f64::from(n - 1_000_000) * 704_000.0;
        let all = [(1_000_000, 1.0), (2_000_000, 2.7), (5_000_000, 9.6), (10_000_000, 25.0)];
        let (to, times) = all.into_iter().find(|(to, k)| k * million > 300.0 || *to == 10_000_000).unwrap_or(all[0]);
        self.step = to / LINES as u32;
        // 1 コマの計算は、5 本合わせて 7 ミリ秒まで。描くほうを待たせない
        self.share = (times * million / 170.0).clamp(1.0, 1.4_f64.max(times * million / 420.0));
        self.lanes = [LANE; LANES];
        to
    }
    /// 4000 より小さい素数。使うレーンが、自分の時間の中で作る
    fn table(&mut self) {
        self.primes = 0;
        for n in 2..3200 {
            if count::reference(n, n + 1) == 1 {
                self.small[self.primes] = n;
                self.primes += 1;
            }
        }
    }
    fn count(&mut self, lane: usize, from: u32, to: u32) -> u32 {
        if lane > 1 && from == 0 {
            self.table();
        }
        let small = &self.small[..self.primes];
        match lane {
            0 => count::reference(from, to),
            1 => count::odd(from, to),
            2 => count::primes(small, from, to),
            3 => count::sieve(small, &mut self.mark, from, to),
            // わざと壊した実装：範囲の最後の 1 つを見ない
            _ => count::sieve(small, &mut self.mark, from, to - 1),
        }
    }
    /// どのレーンも、渡された時間だけ走らせる
    pub fn run(&mut self) {
        for lane in 0..LANES {
            let start = now();
            let mut me = self.lanes[lane];
            while me.line < LINES {
                let end = (me.line as u32 + 1) * self.step;
                let to = if lane < 3 { end.min(me.next + 256) } else { end };
                me.part += self.count(lane, me.next, to);
                me.next = to;
                if to == end {
                    me.found[me.line] = me.part;
                    me.line += 1;
                    me.part = 0;
                }
                if now() - start >= self.share {
                    break;
                }
            }
            me.ms += now() - start;
            self.lanes[lane] = me;
        }
    }
    /// 答え合わせが済んだ範囲の数。全部のレーンが通り過ぎた所まで
    pub fn sure(&self) -> usize {
        self.lanes.iter().map(|l| l.line).min().unwrap_or(0)
    }
    pub fn right(&self, lane: usize, line: usize) -> bool {
        self.lanes[lane].found[line] == self.lanes[0].found[line]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ページが選ぶ 4 つの広さと、そこまでの素数の数。数は昔から知られている値で、このコードとは出どころが違う
    const KNOWN: [(u32, u32); 4] = [(1_000_000, 78_498), (2_000_000, 148_933), (5_000_000, 348_513), (10_000_000, 664_579)];

    fn counted(lane: usize, to: u32) -> Vec<u32> {
        let mut race = Box::new(Race::new());
        race.step = to / LINES as u32;
        (0..LINES as u32).map(|line| race.count(lane, line * race.step, (line + 1) * race.step)).collect()
    }

    #[test]
    fn every_candidate_gives_the_known_answer() {
        for (to, known) in KNOWN {
            let best = counted(3, to);
            assert_eq!(best.iter().sum::<u32>(), known, "{to} まで");
            // 割り算をする実装は遅いので、広いほうの 2 つでは、いちばん遅い 2 つを省く
            let from = if to > 2_000_000 { 2 } else { 0 };
            (from..3).for_each(|lane| assert_eq!(counted(lane, to), best, "{lane} 番のレーン、{to} まで"));
        }
    }

    /// ページは「broken は外れた」と書く。どの広さを選んでも、本当に外れないといけない
    #[test]
    fn the_broken_one_is_always_caught() {
        for (to, known) in KNOWN {
            assert!(counted(4, to).iter().sum::<u32>() < known, "{to} まで");
        }
    }

    #[test]
    fn edges_agree_too() {
        let mut race = Box::new(Race::new());
        race.table();
        let small = &race.small[..race.primes];
        let near = [0, 24, 960, 10_200, 1_018_080].into_iter().flat_map(|at| (at..at + 12).flat_map(move |from| (from..at + 24).map(move |to| (from, to))));
        for (from, to) in near {
            let right = count::reference(from, to);
            let mut mark = [0; 32];
            assert_eq!([count::odd(from, to), count::primes(small, from, to), count::sieve(small, &mut mark, from, to)], [right; 3], "{from} から {to}");
        }
    }

    /// 本番と同じように、時間を区切って最後まで走らせる
    #[test]
    fn the_race_ends_with_four_right_and_one_out() {
        let mut race = Box::new(Race::new());
        let to = race.ready();
        while race.sure() < LINES {
            race.run();
        }
        let total = |lane: usize| race.lanes[lane].found.iter().sum::<u32>();
        let known = KNOWN.iter().find(|one| one.0 == to).expect("選ぶ広さは 4 つのうちのどれか").1;
        assert_eq!([total(0), total(1), total(2), total(3)], [known; 4]);
        assert!((0..LINES).any(|line| !race.right(4, line)));
    }
}
