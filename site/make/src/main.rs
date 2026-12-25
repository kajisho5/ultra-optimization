//! ホームページを作る。draw を WebAssembly にして縮め、見出しの文字を図形にして、全部を 1 つの HTML にまとめる。
//!
//!   cargo run --release --manifest-path site/make/Cargo.toml
//!
//! target/site/ に、index.html と、リンクを貼ったときに出る絵（social-preview.png）を書く。重くなりすぎたら失敗する。
//! 要るもの：Rust の wasm32-unknown-unknown、wasm-opt（npm install --global binaryen@134.0.0）、Node.js、gzip
//!
//! page.html の {{…}} は、次のものに置き換わる
//!   {{page.js}}     そのファイルの中身。page.css、line.vert、line.frag も同じ。コメントと、なくてもよい空白は落とす
//!   {{h:文}}        ロゴと同じ書体の見出し。読み上げと検索のために、本物の文字も残す
//!   {{mark}}        印
//!   {{letters:字}}  見出しに使った文字の形。page.js だけが使う字は、ここに書いておく
//!   {{wasm}}        縮めた draw（base64）
//!   {{kb}}          このページ自身の重さ

use brand::letters::{self, letters};
use brand::{LEAN, f};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// 圧縮した後の重さの上限。サーバーが最初の 1 往復で送ってよい量（14,600 バイト。RFC 6928）から、返事の見出しの分を引いてある
const LIMIT: usize = 14_000;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("リポのフォルダ").to_path_buf()
}
fn read(name: &str) -> String {
    let path = root().join("site").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{} を読めません（{e}）", path.display()))
}
/// ほかのプログラムを走らせて、書き出したものを返す
fn run(name: &str, command: &mut Command) -> Vec<u8> {
    let out = command.stderr(std::process::Stdio::inherit()).output().unwrap_or_else(|e| panic!("{name} を始められません（{e}）"));
    assert!(out.status.success(), "{name} が失敗しました（{}）", out.status);
    out.stdout
}

/// 傾いた線の束を、太い破線 1 本で描く。線は `(真ん中の x、太さ)` の並び。`y` は束の真ん中
fn strokes(all: impl Iterator<Item = (f64, f64)>, y: f64, high: f64) -> String {
    let edges: Vec<f64> = all.flat_map(|(x, wide)| [x - wide / 2.0, x + wide / 2.0]).map(|x| (x * 10.0).round() / 10.0).collect();
    let dashes: Vec<String> = edges.windows(2).map(|pair| f(pair[1] - pair[0])).collect();
    let (from, long) = (edges[0] + LEAN * y, edges[edges.len() - 1] - edges[0]);
    format!("<path stroke-width=\"{}\" stroke-dasharray=\"{} 99\" transform=\"matrix(1 0-{LEAN} 1 0 0)\" d=\"M{} {}h{}\"/>", f(high), dashes.join(" "), f(from), f(y), f(long))
}

/// 見出し 1 行。文字は、形を 1 回だけ書いて、使い回す
fn heading(text: &str, used: &mut BTreeSet<char>) -> String {
    // 行の頭の 1 は、左が空いて見えるので詰める
    let (mut out, mut x) = (String::new(), if text.starts_with('1') { -16.0 } else { 0.0 });
    for (i, c) in text.char_indices() {
        let next = text[i + c.len_utf8()..].chars().next();
        match c {
            ' ' => x += 40.0,
            // ロゴのハイフン。右へ行くほど細くなる線
            '-' => {
                out += &strokes((0..5).map(f64::from).map(|j| (x + 8.0 + 11.5 * j, 9.4 * (1.0 - j / 5.4))), -50.0, 24.0);
                x += 76.0;
            }
            _ => {
                used.insert(c);
                write!(out, "<use href=\"#.{c}\" x=\"{}\"/>", f(x)).unwrap();
                x += letters(c, letters::BOLD).wide + next.map_or(0.0, |n| letters::gap(c, n));
            }
        }
    }
    format!("<svg class=\"v\" viewBox=\"-2 -146 {} 192\" preserveAspectRatio=\"xMinYMid\" aria-hidden=\"true\">{out}</svg><span>{text}</span>", f(x + 4.0))
}

/// 使った文字の形。名前は「.」と文字で、ページのほかの id とはぶつからない
fn shapes(used: &BTreeSet<char>) -> String {
    let one = |&c: &char| {
        let letter = letters(c, letters::BOLD);
        let part = |d: &str, more: &str| if d.is_empty() { String::new() } else { format!("<path{more} d=\"{d}\"/>") };
        format!("<g id=\".{c}\">{}{}</g>", part(&letter.line, ""), part(&letter.face, " fill=\"currentColor\" stroke=\"none\""))
    };
    format!("<svg width=\"0\" height=\"0\" style=\"position:absolute\"><defs>{}</defs></svg>", used.iter().map(one).collect::<String>())
}

/// 小さく見せる印。線は 12 本
fn mark() -> String {
    let (high, pitch) = (62.0, 17.0);
    let left = |i: f64| {
        let t = ((i / 11.0 - 0.12) / 0.84).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    };
    let bar = |y: f64, left: fn(f64) -> f64| strokes((0..12).map(f64::from).map(|i| (24.0 + pitch * i, pitch * 0.8 * left(i))).filter(|one| one.1 > 0.4), y, high);
    format!("<svg class=\"mark\" viewBox=\"0 0 236 154\" stroke=\"currentColor\" aria-hidden=\"true\">{}{}</svg>", bar(high / 2.0, |_| 1.0), bar(high * 1.5 + 30.0, left))
}

/// JavaScript と GLSL から、コメントと、なくても意味の変わらない空白を落とす。
/// 文を必ず `;` で終えること、正規表現と、` の中の ` を使わないことが前提
fn code(text: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
    let (mut out, mut rest) = (String::new(), text.trim_start());
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |(_, after)| after).trim_start();
        } else if c.is_whitespace() {
            rest = rest.trim_start();
            let (before, after) = (out.chars().last(), rest.chars().next());
            if word(before) && word(after) || before == after && matches!(after, Some('+' | '-')) {
                out.push(' ');
            }
        } else {
            let size = if matches!(c, '\'' | '"' | '`') { rest[1..].find(c).expect("閉じていない文字列") + 2 } else { c.len_utf8() };
            out += &rest[..size];
            rest = &rest[size..];
        }
    }
    out
}
/// CSS から、コメントと、なくても意味の変わらない空白を落とす
fn css(text: &str) -> String {
    let mut out = String::new();
    for (i, part) in text.split("/*").enumerate() {
        out += if i == 0 { part } else { part.split_once("*/").expect("閉じていないコメント").1 };
    }
    let mut out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    for (from, to) in [(" { ", "{"), ("{ ", "{"), (" } ", "}"), ("; ", ";"), (": ", ":"), (", ", ","), (" }", "}")] {
        out = out.replace(from, to);
    }
    out
}

/// draw を WebAssembly にして、縮める。返すのは、DecompressionStream("deflate-raw") で戻せる形
fn wasm() -> String {
    let draw = root().join("site/draw");
    let small = root().join("target/site-draw.wasm");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    run("cargo", Command::new(cargo).args(["build", "--release", "--target", "wasm32-unknown-unknown", "--manifest-path"]).arg(draw.join("Cargo.toml")));
    let able = ["bulk-memory", "nontrapping-float-to-int", "sign-ext", "mutable-globals", "multivalue", "reference-types"];
    run(
        "wasm-opt",
        Command::new("wasm-opt")
            // 近道の計算（--fast-math）を許しても、4,200 コマ分の線の位置は 1 ビットも変わらなかった
            .args(["-Oz", "--fast-math", "--strip-debug", "--strip-producers", "--strip-target-features"])
            .args(able.map(|name| format!("--enable-{name}")))
            .arg(draw.join("target/wasm32-unknown-unknown/release/draw.wasm"))
            .arg("-o")
            .arg(&small),
    );
    let packed = run("gzip", Command::new("gzip").args(["-9", "-n", "-c"]).arg(&small));
    // gzip の目印（前の 10 バイトと後ろの 8 バイト）は要らない
    base64(&packed[10..packed.len() - 8])
}
fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let four = |c: &[u8]| {
        let n = c.iter().chain(&[0, 0]).take(3).fold(0, |n, &byte| n << 8 | usize::from(byte));
        std::array::from_fn::<char, 4, _>(|i| if i <= c.len() { SIGNS[n >> (18 - 6 * i) & 63].into() } else { '=' })
    };
    bytes.chunks(3).flat_map(four).collect()
}

fn main() -> ExitCode {
    let out = root().join("target/site");
    std::fs::create_dir_all(&out).expect("target/site を作れません");
    let html = read("page.html");
    let (page, mut used) = (html.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n"), BTreeSet::new());
    let page = fill(&page, |what| match what.split_once(':') {
        Some(("h", text)) => Some(heading(text, &mut used)),
        Some(("letters", more)) => {
            used.extend(more.chars());
            None
        }
        _ => match what {
            "mark" => Some(mark()),
            "page.css" => Some(css(&read(what))),
            "page.js" => Some(code(&read(what))),
            _ => None,
        },
    });
    let draw = wasm();
    let page = fill(&page, |what| match what {
        "wasm" => Some(draw.clone()),
        "line.vert" | "line.frag" => Some(code(&read(what))),
        _ if what.starts_with("letters:") => Some(shapes(&used)),
        "kb" => None,
        _ => panic!("{{{{{what}}}}} を知りません"),
    });

    // 重さは、仮の数字で 1 回測ってから書き込む。gzip ではなく Node.js の zlib で測るのは、GitHub Pages が実際に送る量と
    // ほとんど同じになるから（14,033 バイト送られたときに 14,021。gzip は 13,724 で、軽く出すぎる）
    let file = out.join("index.html");
    let weigh = |page: &str| {
        std::fs::write(&file, page).expect("index.html を書けません");
        let code = "process.stdout.write(zlib.gzipSync(fs.readFileSync(process.argv[1]), {level: 9}))";
        run("node", Command::new("node").args(["-e", code]).arg(&file)).len()
    };
    let first = weigh(&page.replace("{{kb}}", "10.0"));
    let size = weigh(&page.replace("{{kb}}", &format!("{:.1}", first as f64 / 1000.0)));
    std::fs::copy(root().join("brand/social-preview.png"), out.join("social-preview.png")).expect("social-preview.png を写せません");
    println!("target/site/index.html　圧縮して {size} バイト（上限 {LIMIT}）");
    if size > LIMIT {
        eprintln!("重すぎます。上限を上げる前に、削れるものを探してください");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// `{{…}}` を順に見て、返ってきた文に置き換える。`None` なら、次の回のために残す
fn fill(page: &str, mut with: impl FnMut(&str) -> Option<String>) -> String {
    let (mut out, mut rest) = (String::new(), page);
    while let Some((before, after)) = rest.split_once("{{") {
        let (what, after) = after.split_once("}}").expect("閉じていない {{");
        out += before;
        out += &with(what).unwrap_or_else(|| format!("{{{{{what}}}}}"));
        rest = after;
    }
    out + rest
}
