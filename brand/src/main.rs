//! ロゴと、README の図と、ソーシャルプレビューを描く。画像も書体も、外部ライブラリも使わず、式で引いた線の太さだけで形を作る。
//!
//!   cargo run --manifest-path brand/Cargo.toml              書き出す
//!   cargo run --manifest-path brand/Cargo.toml -- --check   置いてあるファイルが、このコードの結果と同じか確かめる
//!
//! mark-*.svg          README の冒頭に置く、動く印（動きを減らす設定の端末では止まる）
//! icon-*.svg          止まった、正方形の印
//! word-*.svg          文字
//! social-preview.png  リンクを貼ったときに出る絵
//! race-*.svg          README の図（docs/images/）。実際の速さの比で走る。-ja は、文字が日本語のもの
//! small-*.svg         同じ場所の、圧縮の図。並べて、詰めて、元に戻す

use brand::letters;
use brand::{LEAN, f, fill, path, png, row, slat};
use std::fmt::Write;
use std::path::Path;
use std::process::ExitCode;

/// 明るい画面と、暗い画面
const MODES: [(&str, &str); 2] = [("light", "#111317"), ("dark", "#eceef1")];
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn page(body: &str, view: &str, size: (f64, f64), title: &str, ink: &str, css: &str) -> String {
    let css = if css.is_empty() { String::new() } else { format!("<style>{css}</style>\n") };
    let (wide, high) = (f(size.0), f(size.1));
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view}\" width=\"{wide}\" height=\"{high}\" {ink} role=\"img\">\n<title>{title}</title>\n{css}{body}</svg>\n")
}

// ---- 印。等号の上が元の時間、下が速くなった時間。答えは同じで、線が細くなって消えた分だけ短い

/// 左からの割合 u の所で、線がどれだけ残るか
fn rest(u: f64) -> f64 {
    1.0 - smooth(0.12, 0.96, u)
}

fn mark(ink: &str, moves: bool) -> String {
    const COUNT: usize = 24;
    let (high, gap) = (62.0, 30.0);
    let pitch = (226.0 - 30.0) / (COUNT - 1) as f64;
    let full = pitch * 0.8;
    let (mut top, mut low) = (String::new(), String::new());
    for i in 0..COUNT {
        let (u, x) = (i as f64 / (COUNT - 1) as f64, 30.0 + pitch * i as f64);
        top += &path(&slat(x, 128.0 - gap / 2.0 - high, full, high));
        let y = 128.0 + gap / 2.0;
        if moves {
            writeln!(low, "<path style=\"--w:{:.3};animation-delay:{:.2}s\" d=\"{}\"/>", rest(u), (1.0 - u) * 1.3 - 4.2, path(&slat(x, y, full, high))).unwrap();
        } else if full * rest(u) > 0.25 {
            low += &path(&slat(x, y, full * rest(u), high));
        }
    }
    let ink = format!("fill=\"{ink}\"");
    if !moves {
        return page(&format!("<path d=\"{top}{low}\"/>\n"), "0 0 256 256", (256.0, 256.0), "ultra-optimization", &ink, "");
    }
    // 傾きをまっすぐに戻してから細くし、また傾ける。こうすると、細くなっても傾きが変わらない。
    // 開始を 4.2 秒ずらすのは、動かない所で最初の 1 コマだけ見えても、完成した形になるように
    let turn = format!("{:.2}deg", LEAN.atan().to_degrees());
    let thin = |w: &str| format!("transform:skewX(-{turn}) scaleX({w}) skewX({turn})");
    let (one, less) = (thin("1"), thin("var(--w)"));
    let css = format!(
        "@keyframes cut{{0%,8%{{{one}}}38%,88%{{{less}}}100%{{{one}}}}}.low path{{transform-box:fill-box;transform-origin:center;animation:cut 7s cubic-bezier(.6,0,.2,1) infinite both}}@media(prefers-reduced-motion:reduce){{.low path{{animation:none;{less}}}}}"
    );
    page(&format!("<path d=\"{top}\"/>\n<g class=\"low\">\n{low}</g>\n"), "8 44 240 168", (240.0, 168.0), "ultra-optimization", &ink, &css)
}

// ---- 文字

const NAME: &str = "ultra-optimization";

fn word(ink: &str) -> String {
    let (row, x) = row(NAME, letters::BOLD);
    let mut body = String::new();
    for (left, d, face) in row {
        if face {
            writeln!(body, "<path fill=\"{ink}\" stroke=\"none\" d=\"{d}\"/>").unwrap();
        } else {
            writeln!(body, "<path transform=\"translate({} 0)\" d=\"{d}\"/>", f(left)).unwrap();
        }
    }
    let ink = format!("fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\"", f(letters::BOLD));
    page(&body, &format!("-8 -150 {} 200", f(x + 16.0)), ((x + 16.0) * 0.24, 48.0), NAME, &ink, "")
}

// ---- README の図。2026-12-25 に測った値（ms、11 往復の中央値）。線 1 本が 2 ms

const RACE: [Option<f64>; 6] = [Some(98.67), Some(77.64), Some(75.42), Some(67.82), Some(67.74), None];
/// 差がなくて捨てた候補の番号
const DROPPED: usize = 4;
const TARGET: f64 = 68.16;

/// 図の中の文字
struct Words {
    race: &'static str,
    target: &'static str,
    /// 名前、変えたこと、判定
    lanes: [[&'static str; 3]; 6],
    wrong: &'static str,
    small: &'static str,
    /// 圧縮の図の、4 つの場面
    scenes: [[&'static str; 2]; 4],
}
const ENGLISH: Words = Words {
    race: "One race: the time to compress a screen image, in milliseconds",
    target: "target: C zlib, 68 ms",
    lanes: [
        ["reference", "slow, plain, correct", ""],
        ["v1", "compares 8 bytes at a time", "kept"],
        ["v2", "smaller tables", "kept"],
        ["v3", "fewer bounds checks", "kept"],
        ["v4", "writes 4 bytes at a time", "dropped: no gain"],
        ["broken", "one planted mistake", "caught"],
    ],
    wrong: "wrong answer, so its time does not count",
    small: "Strokes are sorted, pushed together, and put back exactly as they were",
    scenes: [["your file", ""], ["arrange", "like next to like"], ["pack", "less space, nothing lost"], ["unpack", "the same, byte for byte"]],
};
const JAPANESE: Words = Words {
    race: "1 回の競走。画面の画像を圧縮するのにかかった時間（ミリ秒）",
    target: "目標：C の zlib、68 ms",
    lanes: [
        ["正解役", "遅いが、素直で正しい", ""],
        ["v1", "8 バイトずつ比べる", "採用"],
        ["v2", "表を小さくする", "採用"],
        ["v3", "範囲検査を減らす", "採用"],
        ["v4", "4 バイトずつ書く", "差がないので捨てる"],
        ["偽物", "わざと 1 か所間違えた", "見つけた"],
    ],
    wrong: "答えが違うので、時間は数えない",
    small: "線を並べ替え、詰めて、最初とまったく同じ並びに戻す",
    scenes: [["元のファイル", ""], ["並べる", "似たものを隣どうしに"], ["詰める", "場所は減り、何も失わない"], ["戻す", "1 バイトも違わない"]],
};
const FONT: &str = "font-family=\"-apple-system,BlinkMacSystemFont,'Segoe UI',Helvetica,Arial,'Hiragino Sans','Yu Gothic UI','Noto Sans JP','Noto Sans CJK JP',sans-serif\"";

/// 動きの中の時刻（秒）を、1 周の中の割合にする
fn part(seconds: f64, round: f64) -> String {
    format!("{:.2}%", seconds / round * 100.0)
}

fn race(ink: &str, words: &Words) -> String {
    // 1 周 10 秒。0.35 秒から走り出し、1 ms を 0.026 秒に引きのばす
    const ROUND: f64 = 10.0;
    const START: f64 = 0.35;
    const SLOW: f64 = 0.026;
    let (wide, edge, tall, high, each) = (600, 14, 62, 18.0, 2.0);
    let longest = RACE[0].unwrap();
    let scale = 500.0 / longest;
    let pitch = each * scale;
    let lean = high * LEAN;
    let left = f64::from(edge) + lean / 2.0;
    let at = |seconds: f64| part(seconds, ROUND);

    // どの線も同じ速さで進むので、同じ覆いを動かせば、終わる時刻の差がそのまま速さの差になる
    let end = START + longest * SLOW;
    let cover = |x: f64| format!("clip-path:polygon(0 0,{}px 0,{}px 100%,0 100%)", f(x + lean / 2.0), f(x - lean / 2.0));
    let mut css = format!("@keyframes run{{0%,{}{{{}}}{},100%{{{}}}}}.run{{animation-name:run}}", at(START), cover(left), at(end), cover(left + 500.0 + pitch));
    write!(css, "@keyframes all{{0%{{opacity:0}}{},{}{{opacity:1}}100%{{opacity:0}}}}.all{{animation-name:all}}", at(0.3), at(ROUND - 0.45)).unwrap();
    for (i, ms) in RACE.into_iter().enumerate() {
        // 間違えた候補には時間がない。ほかが全部終わってから、判定だけを出す
        let done = ms.map_or(end + 0.5, |ms| START + ms * SLOW);
        write!(css, "@keyframes e{i}{{0%,{}{{opacity:0;transform:translateX(-10px)}}{},100%{{opacity:1;transform:none}}}}.e{i}{{animation-name:e{i};animation-timing-function:ease-out}}", at(done), at(done + 0.22)).unwrap();
        if i == DROPPED {
            write!(css, "@keyframes dim{{0%,{}{{opacity:1}}{},100%{{opacity:.4}}}}.dim{{animation-name:dim}}", at(done), at(done + 0.5)).unwrap();
        }
    }
    // 開始をずらすのは、動かない所で最初の 1 コマだけ見えても、終わった形になるように
    write!(css, "g,.dim{{animation:{ROUND}s linear -{:.2}s infinite both}}", end + 1.2).unwrap();
    // 上の書き方は名前を消すので、名前の指定より前に置く
    let (names, base) = css.split_at(css.rfind("g,.dim{").unwrap());
    let css = format!("{base}{names}@media(prefers-reduced-motion:reduce){{g,.dim{{animation:none!important}}}}");

    let goal = f(left + TARGET * scale);
    let mut body = format!("<text x=\"{goal}\" y=\"20\" text-anchor=\"middle\" {FONT} font-size=\"17\">{}</text>\n", words.target);
    writeln!(body, "<path fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.2\" opacity=\".5\" d=\"M{goal} 28V{}\"/>\n<g class=\"all\">", 44 + tall * 5 - 14).unwrap();
    for (i, ([name, change, verdict], ms)) in words.lanes.into_iter().zip(RACE).enumerate() {
        let y = 44 + tall * i as i32;
        writeln!(body, "<text x=\"{edge}\" y=\"{}\" {FONT} font-size=\"18\"><tspan font-weight=\"700\">{name}</tspan><tspan dx=\"10\" opacity=\".65\">{change}</tspan></text>", y + 15).unwrap();
        let mut told = String::new();
        if !verdict.is_empty() {
            write!(told, "<text x=\"{}\" y=\"{}\" text-anchor=\"end\" font-weight=\"700\" {FONT} font-size=\"18\">{verdict}</text>", wide - edge, y + 15).unwrap();
        }
        let Some(ms) = ms else {
            writeln!(body, "<g class=\"e{i}\">{told}<text x=\"{edge}\" y=\"{}\" opacity=\".65\" {FONT} font-size=\"18\">{}</text></g>", y + 40, words.wrong).unwrap();
            continue;
        };
        let (mut solid, mut gone, mut at) = (String::new(), String::new(), 0.0);
        while at < longest - 0.01 {
            let x = left + (at + each / 2.0) * scale;
            let part = ((ms - at) / each).clamp(0.0, 1.0); // この 2 ms のうち、まだかかっている割合
            if part > 0.12 {
                solid += &path(&slat(x - pitch * 0.4 * (1.0 - part), f64::from(y + 24), pitch * 0.8 * part, high));
            } else if longest - at > each / 2.0 {
                gone += &path(&slat(x, f64::from(y + 24), 0.9, high));
            }
            at += each;
        }
        // 塗らない四角は、覆いの大きさをどの線でも同じにするため
        write!(body, "<g class=\"run\"><path fill=\"none\" d=\"M0 {}H{wide}v{high}H0Z\"/><path{} d=\"{solid}\"/>", y + 24, if i == DROPPED { " class=\"dim\" opacity=\".4\"" } else { "" }).unwrap();
        if !gone.is_empty() {
            write!(body, "<path opacity=\".55\" d=\"{gone}\"/>").unwrap();
        }
        writeln!(body, "</g>\n<g class=\"e{i}\">{told}<text x=\"{}\" y=\"{}\" text-anchor=\"end\" {FONT} font-size=\"17\">{ms:.0} ms</text></g>", wide - edge, y + 39).unwrap();
    }
    let all = 44 + tall * RACE.len() as i32 + 4;
    page(&(body + "</g>\n"), &format!("0 0 {wide} {all}"), (wide.into(), all.into()), words.race, &format!("fill=\"{ink}\""), &css)
}

/// 圧縮の図。線の太さが、ファイルの中身。並べて、詰めて、最後は最初とまったく同じ形に戻す
fn small(ink: &str, words: &Words) -> String {
    const WIDTHS: [f64; 21] = [7.0, 12.0, 7.0, 12.0, 3.0, 7.0, 7.0, 12.0, 3.0, 12.0, 12.0, 7.0, 3.0, 3.0, 12.0, 3.0, 3.0, 3.0, 7.0, 7.0, 3.0];
    const ROUND: f64 = 11.0;
    let (wide, edge) = (600.0, 30.0);
    let pitch = (wide - edge * 2.0) / (WIDTHS.len() - 1) as f64;
    let at = |seconds: f64| part(seconds, ROUND);
    let mut order: Vec<usize> = (0..WIDTHS.len()).collect();
    order.sort_by(|&a, &b| WIDTHS[a].total_cmp(&WIDTHS[b]));
    let (mut lines, mut packed) = (vec![String::new(); WIDTHS.len()], edge);
    for (place, &i) in order.iter().enumerate() {
        let x = edge + i as f64 * pitch;
        let (sorted, tight) = (edge + place as f64 * pitch - x, packed + WIDTHS[i] / 2.0 - x);
        packed += WIDTHS[i] + 2.2;
        lines[i] = format!("<path style=\"--a:{}px;--p:{}px;animation-delay:{:.3}s\" d=\"{}\"/>\n", f(sorted), f(tight), i as f64 * 0.012, path(&slat(x, 14.0, WIDTHS[i], 62.0)));
    }
    let mut css = format!(
        "@keyframes go{{0%,{}{{transform:none}}{},{}{{transform:translateX(var(--a))}}{},{}{{transform:translateX(var(--p))}}{},100%{{transform:none}}}}path{{animation:go {ROUND}s cubic-bezier(.6,0,.2,1) infinite both}}",
        at(1.2), at(2.3), at(3.4), at(4.3), at(6.4), at(7.6)
    );
    let mut body = lines.concat();
    for (i, ([name, about], (from, to))) in words.scenes.into_iter().zip([(0.0, 1.1), (1.3, 3.3), (3.5, 6.3), (6.6, ROUND)]).enumerate() {
        // 最初の場面は、始まった時から見えている
        let start = if i == 0 { "0%".to_string() } else { format!("0%,{}{{opacity:0}}{}", at(from), at(from + 0.25)) };
        write!(css, "@keyframes w{i}{{{start},{}{{opacity:1}}{},100%{{opacity:0}}}}.w{i}{{animation:w{i} {ROUND}s linear infinite both}}", at(to - 0.2), at(to)).unwrap();
        writeln!(body, "<text class=\"w{i}\" x=\"18\" y=\"108\" {FONT} font-size=\"18\"><tspan font-weight=\"700\">{name}</tspan><tspan dx=\"10\" opacity=\".65\">{about}</tspan></text>").unwrap();
    }
    css += "@media(prefers-reduced-motion:reduce){path,text{animation:none!important}.w0,.w1,.w2{opacity:0}}";
    page(&body, &format!("0 0 {wide} 122"), (wide, 122.0), words.small, &format!("fill=\"{ink}\""), &css)
}

// ---- ソーシャルプレビュー。GitHub がすすめる 1280×640

fn social() -> Vec<u8> {
    let (ground, ink) = ([0x11, 0x13, 0x17], [0xec, 0xee, 0xf1]);
    let mut sheet = fill::Sheet::new(1280, 640);
    let (edge, count, high) = (72.0, 44, 112.0);
    let lean = high * LEAN / 2.0;
    let pitch = (1280.0 - edge * 2.0 - lean * 2.0) / (f64::from(count) - 0.2);
    for i in 0..count {
        let x = edge + lean + pitch * (f64::from(i) + 0.4);
        sheet.fill(&slat(x, 68.0, pitch * 0.8, high));
        let wide = pitch * 0.8 * rest(f64::from(i) / f64::from(count - 1));
        if wide > 0.3 {
            sheet.fill(&slat(x, 68.0 + high + 36.0, wide, high));
        }
    }
    let mut say = |text: &str, base: f64, scale: f64, thick: f64| {
        let put = |x: f64, points: &[fill::Point]| points.iter().map(|p| (edge + (p.0 + x) * scale, base + p.1 * scale)).collect::<Vec<_>>();
        for (left, d, face) in row(text, thick).0 {
            for line in fill::points(&d) {
                sheet.fill(&put(left, &if face { line } else { fill::stroke(&line, thick) }));
            }
        }
    };
    say(NAME, 456.0, 0.64, letters::BOLD);
    say("Make code as fast as it can get,", 528.0, 0.24, letters::PLAIN);
    say("without changing a single answer.", 576.0, 0.24, letters::PLAIN);
    let pixels: Vec<u32> = sheet
        .cover()
        .map(|part| (0..3).fold(0, |all, i| all << 8 | (f64::from(ground[i]) + (f64::from(ink[i]) - f64::from(ground[i])) * part + 0.5) as u32))
        .collect();
    assert_eq!(pixels.len(), sheet.wide * sheet.high);
    png::write(sheet.wide, &pixels)
}

fn files() -> Vec<(String, Vec<u8>)> {
    let mut all = vec![
        ("brand/social-preview.png".to_string(), social()),
        // 答えを覚えただけの実装が、本当に出したレッドカード（2026-12-26 の実測）
        ("docs/images/red-card.png".to_string(), brand::card::draw(4.1, 2, 8)),
    ];
    for (mode, ink) in MODES {
        for (name, svg) in [("brand/mark", mark(ink, true)), ("brand/icon", mark(ink, false)), ("brand/word", word(ink)), ("docs/images/race", race(ink, &ENGLISH)), ("docs/images/race-ja", race(ink, &JAPANESE)), ("docs/images/small", small(ink, &ENGLISH)), ("docs/images/small-ja", small(ink, &JAPANESE))] {
            all.push((format!("{name}-{mode}.svg"), svg.into_bytes()));
        }
    }
    all
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("リポのフォルダ");
    if std::env::args().nth(1).as_deref() != Some("--check") {
        for (name, bytes) in files() {
            std::fs::write(root.join(&name), bytes).unwrap_or_else(|e| panic!("{name} を書けません（{e}）"));
        }
        return ExitCode::SUCCESS;
    }
    let old: Vec<_> = files().into_iter().filter(|(name, bytes)| std::fs::read(root.join(name)).ok().as_ref() != Some(bytes)).collect();
    old.iter().for_each(|(name, _)| println!("コードの結果と違う: {name}"));
    if old.is_empty() {
        println!("全部同じ");
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}
