//! ロゴと、README の図と、ソーシャルプレビューを描く。画像も書体も、外部ライブラリも使わず、式で引いた線の太さだけで形を作る。
//!
//!   cargo run --manifest-path brand/Cargo.toml              書き出す
//!   cargo run --manifest-path brand/Cargo.toml -- --check   置いてあるファイルが、このコードの結果と同じか確かめる
//!
//! mark-*.svg          README の冒頭に置く、動く印（動きを減らす設定の端末では止まる）
//! icon-*.svg          止まった、正方形の印
//! word-*.svg          文字
//! social-preview.png  リンクを貼ったときに出る絵
//! race-*.svg          README の図（docs/images/）

mod fill;
mod letters;
mod png;

use letters::letters;
use std::fmt::Write;
use std::path::Path;
use std::process::ExitCode;

/// 明るい画面と、暗い画面
const MODES: [(&str, &str); 2] = [("light", "#111317"), ("dark", "#eceef1")];
/// 線の傾き。高さ 1 あたり、上がどれだけ右へ寄るか
const LEAN: f64 = 0.36;

/// 小数点の下 1 桁まで
fn f(v: f64) -> String {
    if v.abs() < 0.05 {
        return "0".into();
    }
    format!("{v:.1}").trim_end_matches('0').trim_end_matches('.').into()
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 傾いた線 1 本の、4 つの角。x は真ん中、y は上の端
fn slat(x: f64, y: f64, wide: f64, high: f64) -> [fill::Point; 4] {
    let k = high * LEAN / 2.0;
    [(x - wide / 2.0 + k, y), (x + wide / 2.0 + k, y), (x + wide / 2.0 - k, y + high), (x - wide / 2.0 - k, y + high)]
}
fn path(points: &[fill::Point]) -> String {
    let all: Vec<String> = points.iter().map(|p| format!("{} {}", f(p.0), f(p.1))).collect();
    format!("M{}Z", all.join("L"))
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

/// 並べた文字。`(左の端, 形, 塗る形か)` と、全体の幅。ハイフンは、印と同じ、右へ行くほど細くなる線
fn row(text: &str, wide: f64) -> (Vec<(f64, String, bool)>, f64) {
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
                let letter = letters(c, wide);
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

const RACE: [(&str, &str, &str, Option<f64>); 6] = [
    ("reference", "slow, plain, correct", "", Some(98.67)),
    ("v1", "compares 8 bytes at a time", "kept", Some(77.64)),
    ("v2", "smaller tables", "kept", Some(75.42)),
    ("v3", "fewer bounds checks", "kept", Some(67.82)),
    ("v4", "writes 4 bytes at a time", "dropped: no gain", Some(67.74)),
    ("broken", "one planted mistake", "caught", None),
];
const TARGET: f64 = 68.16;

fn race(ink: &str) -> String {
    let (wide, edge, tall, high, each) = (600, 14, 62, 18.0, 2.0);
    let longest = RACE[0].3.unwrap();
    let scale = 500.0 / longest;
    let pitch = each * scale;
    let left = f64::from(edge) + high * LEAN / 2.0;
    let font = "font-family=\"-apple-system,BlinkMacSystemFont,'Segoe UI',Helvetica,Arial,sans-serif\"";
    let goal = f(left + TARGET * scale);
    let mut body = format!("<text x=\"{goal}\" y=\"20\" text-anchor=\"middle\" {font} font-size=\"17\">target: C zlib, {TARGET:.0} ms</text>\n");
    writeln!(body, "<path fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.2\" opacity=\".5\" d=\"M{goal} 28V{}\"/>", 44 + tall * 5 - 14).unwrap();
    for (i, (name, change, verdict, ms)) in RACE.into_iter().enumerate() {
        let y = 44 + tall * i as i32;
        writeln!(body, "<text x=\"{edge}\" y=\"{}\" {font} font-size=\"18\"><tspan font-weight=\"700\">{name}</tspan><tspan dx=\"10\" opacity=\".65\">{change}</tspan></text>", y + 15).unwrap();
        if !verdict.is_empty() {
            writeln!(body, "<text x=\"{}\" y=\"{}\" text-anchor=\"end\" font-weight=\"700\" {font} font-size=\"18\">{verdict}</text>", wide - edge, y + 15).unwrap();
        }
        let Some(ms) = ms else {
            writeln!(body, "<text x=\"{edge}\" y=\"{}\" opacity=\".65\" {font} font-size=\"18\">wrong answer, so its time does not count</text>", y + 40).unwrap();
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
        let pale = if verdict.starts_with("dropped") { " opacity=\".4\"" } else { "" };
        writeln!(body, "<path{pale} d=\"{solid}\"/>").unwrap();
        if !gone.is_empty() {
            writeln!(body, "<path opacity=\".55\" d=\"{gone}\"/>").unwrap();
        }
        writeln!(body, "<text x=\"{}\" y=\"{}\" text-anchor=\"end\" {font} font-size=\"17\">{ms:.0} ms</text>", wide - edge, y + 39).unwrap();
    }
    let all = 44 + tall * RACE.len() as i32 + 4;
    page(&body, &format!("0 0 {wide} {all}"), (wide.into(), all.into()), "One race: the time to compress a screen image, in milliseconds", &format!("fill=\"{ink}\""), "")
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
    let mut all = vec![("brand/social-preview.png".to_string(), social())];
    for (mode, ink) in MODES {
        for (name, svg) in [("brand/mark", mark(ink, true)), ("brand/icon", mark(ink, false)), ("brand/word", word(ink)), ("docs/images/race", race(ink))] {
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
