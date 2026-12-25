//! ホームページの 640 本の線。場面ごとに並べ方が決まっていて、どの線も、今いる場面の自分の場所をなめらかに追いかける。
//! ここが決めるのは線の場所まで。塗るのは GPU で、受け渡しは page.js がする
#![cfg_attr(target_arch = "wasm32", no_std)]

mod count;
mod race;

use race::{LANES, LINES, Race};

// 今の時刻（ミリ秒）。ページでは、ブラウザーの時計を借りる
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "io")]
unsafe extern "C" {
    safe fn now() -> f64;
}
/// 試験は、ふつうの機械で走らせる
#[cfg(not(target_arch = "wasm32"))]
fn now() -> f64 {
    static START: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);
    START.elapsed().as_secs_f64() * 1000.0
}
#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn stop(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

/// 高さ 1 あたり、上がどれだけ右へ寄るか。ロゴと同じ
const LEAN: f32 = 0.36;

const N: usize = 640;
/// 線 1 本の見え方：真ん中の x と y、幅、高さ、傾き、濃さ、赤み、もとの長い線の真ん中からの距離（縦）
type Look = [f32; 8];
/// 図を置く四角：左、上、幅、高さ
type Spot = [f32; 4];

struct Page {
    spots: [Spot; 8],
    /// 1 コマ前の四角。ページが送られた分だけ、線もいっしょに動かす
    was: [Spot; 8],
    /// ページを送る速さ。風を受けたように、線が傾く
    wind: f32,
    look: [Look; N],
    speed: [Look; N],
    out: [Look; N],
    race: Race,
    /// レーンごとの、灯っている線の数。答えが一度に出ても、光は端から走る
    lit: [f32; LANES],
    time: f32,
    /// 「＝」がほどけて、スタートに並ぶまで（0〜1）
    open: f32,
    /// 走り終えてからの時間と、束の縮み（0〜1）
    rest: f32,
    after: f32,
    going: bool,
    /// 実績の場面に入ってからの時間
    won: f32,
    finger: (f32, f32, f32),
}

fn page() -> &'static mut Page {
    static mut PAGE: Page = Page {
        spots: [[0.0; 4]; 8],
        was: [[0.0; 4]; 8],
        wind: 0.0,
        look: [[0.0; 8]; N],
        speed: [[0.0; 8]; N],
        out: [[0.0; 8]; N],
        race: Race::new(),
        lit: [0.0; LANES],
        time: 0.0,
        open: 0.0,
        rest: 0.0,
        after: 0.0,
        going: false,
        won: 0.0,
        finger: (0.0, 0.0, 0.0),
    };
    let page = &raw mut PAGE;
    // SAFETY: ページは 1 本の流れだけで動く。どの関数も 1 回だけ借りて、返るまでに手放す
    unsafe { &mut *page }
}

/// 光の端の、ぼかしの幅（線の本数）
const SOFT: f32 = 7.0;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// 0 以上の数の、切り捨て
fn floor(x: f32) -> usize {
    x as usize
}
fn part(x: f32) -> f32 {
    x - floor(x) as f32
}
/// 0 と 1 の間を、行ったり来たりする。1 周が 1
fn sway(x: f32) -> f32 {
    smooth((part(x) * 2.0 - 1.0).abs())
}
/// 線ごとに決まった、ばらばらの数（0〜1）
fn odd(i: usize, salt: u32) -> f32 {
    let x = (i as u32 + 1).wrapping_mul(0x9e37_79b1) ^ salt.wrapping_mul(0x85eb_ca6b);
    let x = (x ^ x >> 15).wrapping_mul(0xc2b2_ae35);
    ((x ^ x >> 13) >> 8) as f32 / 16_777_216.0
}

// 640 本は、横 64、縦 10 に織った 1 枚の布のように扱う。線には、横の番地 a（0〜63）と縦の番地 b（0〜9）を付ける。
// どの場面の並べ方も、番地の順番を入れ替えない。だから、隣どうしの線は、場面が変わっても隣どうしのまま動く
const ACROSS: usize = 64;
const DOWN: usize = N / ACROSS;

/// 四角いっぱいに `count` 本の線を並べた束の、`line` 本目。太さは 1 本分の間隔の `thick` 倍で、太さが変わっても、真ん中は動かない。
/// 1 本は、横に `side.1` 個、縦に `cut.1` 個のかけらでできていて、その `side.0`、`cut.0` 番目を返す
fn piece([x, y, wide, high]: Spot, count: usize, line: usize, thick: f32, side: (usize, usize), cut: (usize, usize), dim: f32) -> Look {
    let lean = high * LEAN;
    let pitch = (wide - lean) / count as f32;
    let (each, tall) = (pitch * thick / side.1 as f32, high / cut.1 as f32);
    let down = tall * (cut.0 as f32 + 0.5) - high / 2.0;
    let across = lean / 2.0 + pitch * (line as f32 + 0.5) + each * (side.0 as f32 + 0.5 - side.1 as f32 / 2.0);
    [x + across - down * LEAN, y + high / 2.0 + down, each, tall, LEAN, dim, 0.0, down]
}
/// 段の中の、細い線 1 本
fn stroke(spot: Spot, a: usize, thick: f32, dim: f32) -> Look {
    piece(spot, ACROSS, a, thick, (0, 1), (0, 1), dim)
}

/// 実績 3 つのうち、何段目の線か
fn row(b: usize) -> usize {
    (b / 3).min(2)
}
/// その場面で、線が乗る四角
fn home(scene: usize, b: usize) -> usize {
    match scene {
        0 | 1 => scene,
        2..=5 => 2,
        6 => 3 + row(b),
        7 => 6,
        _ => 7,
    }
}

/// ロゴ。上の段が元の時間、下の段が速くなった時間。太い線 1 本が、10 個のかけら
fn logo([x, y, wide, high]: Spot, a: usize, b: usize, cut: f32) -> Look {
    let tall = (wide * 0.25).min(high * 0.42);
    let gap = tall * 0.36;
    let (low, line) = (b / 5, a / 2);
    let top = y + high / 2.0 + if low == 0 { -gap / 2.0 - tall } else { gap / 2.0 };
    let gone = if low == 0 { 0.0 } else { smooth((line as f32 / 31.0 - 0.12) / 0.84) * cut };
    piece([x, top, wide, tall], ACROSS / 2, line, 0.8 * (1.0 - gone), (a % 2, 2), (b % 5, 5), smooth((1.0 - gone) * 30.0))
}

impl Page {
    fn lane(&self, line: usize, b: usize) -> Look {
        let lane = b / 2;
        let [x, y, wide, high] = self.spots[1];
        let room = high / LANES as f32;
        let tall = room * 0.47;
        let lean = tall * LEAN;
        let me = &self.race.lanes[lane];
        // 縮みきると、束の長さは、参照実装と比べたときの時間になる
        let long = 1.0 - self.after * (1.0 - (me.ms / self.race.lanes[0].ms.max(1.0)) as f32);
        let spot = [x, y + room * (lane as f32 + 0.45), lean + (wide - lean) * long, tall];
        // 1 本が画素より細くなるまで縮んだら、すき間を埋めて、束を 1 つの形として見せる
        let close = ((2.0 - (spot[2] - lean) / LINES as f32) / 1.5).clamp(0.0, 1.0) * self.after;
        // 答えが出た線から灯っていく。太さは、見つけた素数の数
        let lit = smooth((self.lit[lane] - line as f32) / SOFT);
        let thick = 0.8 * me.found[line] as f32 / me.found[0].max(1) as f32;
        let thick = 0.2 + (thick - 0.2) * lit;
        let sure = line < self.race.sure();
        let dim = 0.2 + (if lane == 0 || sure { 1.0 } else { 0.42 } - 0.2) * lit;
        let mut look = piece(spot, LINES, line, thick + (1.0 - thick) * close, (0, 1), (b % 2, 2), dim);
        look[6] = f32::from(sure && (!self.race.right(lane, line) || lane == 4 && self.after > 0.0));
        look
    }

    /// 場面 `scene` での、番地 `(a, b)` の線の場所
    fn place(&self, scene: usize, a: usize, b: usize) -> Look {
        let time = self.time;
        let p = a as f32 / (ACROSS - 1) as f32;
        match scene {
            // 開いたときは、左から書かれるように現れる
            0 => {
                let come = smooth(time * 2.2 - p * 0.9);
                let mut look = logo(self.spots[0], a, b, 1.0);
                look[3] *= come;
                look[5] *= come;
                look
            }
            1 => self.lane(a, b),
            // 1. 遅い実装を残す：答えが同じなので、5 本のレーンが 1 つの束になる。旗のようになびいて、ときどき、ふくらみが左から右へ抜ける
            2 => {
                let [x, y, wide, high] = self.spots[2];
                let tall = high.min(wide * 0.44) * 0.9;
                let wave = sway(time * 0.11 - p * 0.55 + 4.0) - 0.5;
                let open = smooth(sway(time * 0.12 - p * 0.9 + 4.0) * 2.6 - 1.6);
                let full = tall * (1.0 + 0.7 * open);
                let top = y + (high - full) / 2.0 + wave * tall * 0.36;
                let mut look = piece([x, top, wide, full], LINES, a, 0.8, (0, 1), (b, DOWN), 1.0);
                look[3] *= 1.0 - 0.3 * open;
                look
            }
            // 2. わざと間違いを入れる：左から右へ見ていって、違う 1 本で止まる
            3 => {
                let [x, y, wide, high] = self.spots[2];
                let dy = high / DOWN as f32;
                let turn = time / 5.0;
                let bad = floor(odd(floor(turn), 3) * (N - 1) as f32);
                let at = (bad % ACROSS) as f32 / ACROSS as f32;
                let scan = (smooth(part(turn) * 1.5) * 1.5 - 0.25).min(at);
                let near = smooth(1.0 - (p - scan).abs() * 4.0);
                let tall = dy * (0.62 + 0.24 * near);
                let mut look = stroke([x, y + dy * (b as f32 + 0.5) - tall / 2.0, wide, tall], a, 0.38 + 0.14 * near, 0.34 + 0.6 * near);
                if a + b * ACROSS == bad {
                    let seen = smooth((scan - at) * 9.0 + 1.0);
                    look[2] *= 1.0 + 0.9 * seen;
                    look[4] = LEAN * (1.0 - 2.0 * seen);
                    look[5] = look[5].max(seen);
                    look[6] = seen;
                } else if (a + b * ACROSS).abs_diff(bad) == 1 {
                    // 傾きの違う線と重なる両隣は、暗くする
                    look[5] *= 1.0 - 0.85 * smooth((scan - at) * 9.0 + 1.0);
                }
                look
            }
            // 3. 変えるのは 1 つだけ：1 段だけが大きくなって、上から順に移っていく
            4 => {
                let [x, y, wide, high] = self.spots[2];
                let turn = time / 1.7;
                let at = (floor(turn) % DOWN) as f32 + smooth(part(turn) * 1.7);
                let big = |b: usize| {
                    let far = (b as f32 - at).abs();
                    smooth(1.0 - far.min(DOWN as f32 - far))
                };
                let unit = high / (DOWN as f32 + 3.6);
                let above: f32 = (0..b).map(|b| 1.0 + 3.6 * big(b)).sum();
                let me = big(b);
                let room = unit * (1.0 + 3.6 * me);
                let tall = room * (0.62 + 0.26 * me);
                stroke([x, y + unit * above + (room - tall) / 2.0, wide, tall], a, 0.38 + 0.42 * me, 0.34 + 0.66 * me)
            }
            // 4. 勝ったものだけ残す：負けた線は、下に寝て、静かに積もる
            5 => {
                let [x, y, wide, high] = self.spots[2];
                if b < 2 {
                    let wave = sway(time * 0.11 - p * 0.5) - 0.5;
                    let tall = high.min(wide * 0.9) * 0.40;
                    return piece([x, y + high * 0.05 + wave * tall * 0.10, wide * 0.66, tall], LINES, a, 0.8, (0, 1), (b, 2), 1.0);
                }
                let r = (b - 2) as f32 / 7.0;
                let wave = sway(time * 0.07 + p * 0.8 + r * 0.45) - 0.5;
                [x + wide * (0.04 + 0.92 * p), y + high * (0.66 + 0.30 * r + wave * 0.045), 3.0, high * 0.022, 3.2 + wave * 1.6, 0.5 - 0.32 * r, 0.0, 0.0]
            }
            // 実績 3 つ。太い線が残った時間、細い線が消えた時間
            6 => {
                let row = row(b);
                let left = [0.687, 0.026, 0.529][row];
                let left = 1.0 - (1.0 - left) * smooth((self.won - 0.5 - row as f32 * 0.15) / 1.2);
                let stays = (left * ACROSS as f32 - a as f32).clamp(0.0, 1.0);
                let cut = if row == 2 { (b - 6, 4) } else { (b % 3, 3) };
                piece(self.spots[3 + row], ACROSS, a, 0.8 * stays.max(0.14), (0, 1), cut, 0.42 + 0.58 * stays)
            }
            // 635 項目の棚。ときどき、どれかが抜き出される
            7 => {
                let [x, y, wide, high] = self.spots[6];
                let two = if self.spots[1][2] < 640.0 { 1 } else { 2 };
                let (u, v, across) = (a * two + b % two, b / two, ACROSS * two);
                let (dx, dy) = (wide / (across as f32 + 1.0), high / (DOWN / two) as f32);
                let i = u + v * across;
                let tall = dy * (0.50 + 0.30 * odd(i, 21));
                let out = (sway(time * 0.11 + odd(i, 31)) - 0.93).max(0.0) * 14.0;
                [
                    x + dx * (u as f32 + 1.0),
                    y + dy * (v as f32 + 0.92) - tall / 2.0 - out * dy * 0.16,
                    dx * (0.42 + 0.34 * odd(i, 23)),
                    tall,
                    LEAN * 0.6,
                    if i < 635 { 0.32 + 0.4 * odd(i, 27) + 0.6 * out } else { 0.0 },
                    0.0,
                    0.0,
                ]
            }
            _ => logo(self.spots[7], a, b, smooth(sway(time * 0.11 + 0.5) * 1.7 - 0.35)),
        }
    }
}

/// 画面の寸法が決まったら、図を置く四角を書き込む所
#[unsafe(no_mangle)]
extern "C" fn spots() -> *mut Spot {
    page().spots.as_mut_ptr()
}
/// 競走を始める。どこまでの素数を数えるかを返す
#[unsafe(no_mangle)]
extern "C" fn ready() -> u32 {
    let page = page();
    (page.going, page.rest, page.after, page.lit) = (true, 0.0, 0.0, [0.0; LANES]);
    page.race.ready()
}
#[unsafe(no_mangle)]
extern "C" fn touch(x: f32, y: f32, on: f32) {
    page().finger = (x, y, on);
}

/// `dt` 秒進めて、全部の線の見え方を返す。`scene` は 1 から 8 までの続いた数で、間にいるときは、線が順番に移っていく
#[unsafe(no_mangle)]
extern "C" fn frame(dt: f32, scene: f32, still: u32) -> *const Look {
    let page = page();
    // 動きを減らす設定では、途中を見せずに、並び終わった姿だけを出す
    page.time += if still == 1 { 0.0 } else { dt };
    if page.going {
        page.open = if still == 1 { 1.0 } else { (page.open + dt / 1.1).min(1.0) };
        if page.open >= 0.55 && scene < 1.7 {
            page.race.run();
        }
        for (lit, lane) in page.lit.iter_mut().zip(&page.race.lanes) {
            let goal = lane.line as f32 + if lane.line == LINES { SOFT } else { 0.0 };
            *lit = goal.min(*lit + dt * 190.0 + still as f32 * 99.0);
        }
        if page.race.sure() == LINES {
            page.rest += dt;
            page.after = if still == 1 { 1.0 } else { smooth((page.rest - 0.9) / 1.2) };
        }
    }
    page.won = if scene > 5.5 && scene < 6.6 { page.won + dt + still as f32 * 9.0 } else { 0.0 };
    let (from, to) = if scene < 1.0 || page.open < 1.0 { (0, page.open) } else { (floor(scene).min(8), part(scene)) };
    let (tx, ty, on) = page.finger;
    let first = page.was[0][2] == 0.0;
    let mut ride = [0.0; 8];
    if page.was[0][2] > 0.0 {
        ride = core::array::from_fn(|i| page.spots[i][1] - page.was[i][1]);
    }
    page.was = page.spots;
    let wind = if still == 1 { 0.0 } else { (ride[0] / dt.max(0.004) * -0.000_12).clamp(-0.24, 0.24) };
    page.wind += (wind - page.wind) * (dt * 6.0).min(1.0);
    for i in 0..N {
        let (a, b) = (i % ACROSS, i / ACROSS);
        let (p, q) = (a as f32 / (ACROSS - 1) as f32, b as f32 / (DOWN - 1) as f32);
        // 同じ場所で組み変わるときは左の線から、下へ降りるときは下の段から、波のように移る
        let late = if matches!(from, 0 | 2..=4) { p * 0.7 + q * 0.2 } else { p * 0.4 + (1.0 - q) * 0.5 };
        let k = smooth(to * 1.9 - late);
        let here = page.place(from, a, b);
        let mut goal = here;
        let mut moved = ride[home(from, b)];
        if k > 0.0 {
            let to = (from + 1).min(8);
            let next = page.place(to, a, b);
            moved += (ride[home(to, b)] - moved) * k;
            for (g, n) in goal.iter_mut().zip(next) {
                *g += (n - *g) * k;
            }
            // まっすぐではなく、布のようにふくらんで、なびきながら移る。遠くへ移る線は、途中で短くなって、1 本ずつが見える
            let way = 4.0 * k * (1.0 - k);
            let far = ((next[0] - here[0]).abs() + (next[1] - here[1]).abs()).min(500.0);
            goal[0] += way * 16.0 * (sway(page.time * 0.12 + p * 0.9 + q * 0.35) - 0.5);
            goal[1] += way * far * 0.22 * (sway(p * 0.8 + q * 0.15 + page.time * 0.08) - 0.5);
            goal[3] += (goal[3].min(20.0) - goal[3]) * way * (far / 400.0).min(0.85);
        }
        // 乗っている四角が動いた分は、遅れずについていく。文字と線がずれない
        page.look[i][1] += moved;
        if first {
            page.look[i] = goal;
        }
        let (dx, dy) = (page.look[i][0] - tx, page.look[i][1] - ty);
        let near = 1.0 - (dx * dx + dy * dy) / 8100.0;
        if on > 0.0 && near > 0.0 {
            goal[0] += dx * near * 0.9;
            goal[1] += dy * near * 0.5;
            goal[4] += dx * near * 0.012;
        }
        // 行き過ぎずに、なめらかに追いつく動き。1 コマの長さが変わっても、同じ動きになる
        let pull = if from == 0 { 15.0 } else { 10.0 + 3.0 * p };
        let x = pull * dt;
        let fade = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        for ((now, speed), goal) in page.look[i].iter_mut().zip(&mut page.speed[i]).zip(goal) {
            if still == 1 {
                (*now, *speed) = (goal, 0.0);
                continue;
            }
            let away = *now - goal;
            let push = (*speed + pull * away) * dt;
            *speed = (*speed - pull * push) * fade;
            *now = goal + (away + push) * fade;
        }
        // 速く動く線は、進む向きへ倒れる。かけらではなく、もとの長い線の真ん中を軸にする
        let fall = page.wind + (page.speed[i][0] * 0.0006).clamp(-0.5, 0.5);
        page.out[i] = page.look[i];
        page.out[i][4] += fall;
        page.out[i][0] -= page.look[i][7] * fall;
    }
    page.out.as_ptr()
}

#[unsafe(no_mangle)]
extern "C" fn ms(lane: usize) -> f64 {
    page().race.lanes[lane].ms
}
/// そのレーンが見つけた素数の数
#[unsafe(no_mangle)]
extern "C" fn total(lane: usize) -> u32 {
    page().race.lanes[lane].found.iter().sum()
}
/// 走り終えたか
#[unsafe(no_mangle)]
extern "C" fn done() -> u32 {
    u32::from(page().race.sure() == LINES)
}
