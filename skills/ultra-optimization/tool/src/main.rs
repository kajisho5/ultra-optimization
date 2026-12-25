//! ultra-optimization のツール。外部ライブラリは使わない

mod ci;
mod conf;
mod hash;
mod judge;
mod lookup;
mod quiet;
mod race;
mod run;

use std::io::Write;
use std::process::ExitCode;

const HELP: &str = "\
使い方:
  ultra race race.toml     候補を競わせ、正しさ → 速さ → メモリの順に判定する。書式は ultra race --help
  ultra ci ci.toml         検査を走らせる。前に合格した時から何も変わっていない検査は飛ばす。書式は ultra ci --help
  ultra busy -- コマンド   ビルドや試験を、速さの計測と重ならないように走らせる
  ultra lookup 語 語       古典と現代の一次資料 635 項目から、使える型を引く。使い方は ultra lookup --help
  ultra --version";

/// 標準出力に 1 行書く。受け手が先に閉じたとき（`| head` など）は、そこで静かに終わる
fn print_line(text: &str) {
    if writeln!(std::io::stdout().lock(), "{text}").is_err() {
        std::process::exit(0);
    }
}
macro_rules! say {
    ($($part:tt)*) => { $crate::print_line(&format!($($part)*)) };
}
use say;

/// 使い方の誤り。直し方を出して、終了コード 2 で終わる
fn misuse(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}

/// `--名前 値` と `--名前=値` のどちらも受ける。値を取り出したら `args` から消す
fn option(args: &mut Vec<String>, name: &str) -> Option<String> {
    let at = args.iter().position(|a| a == name || a.strip_prefix(name).is_some_and(|rest| rest.starts_with('=')))?;
    let found = args.remove(at);
    if let Some((_, value)) = found.split_once('=') {
        return Some(value.into());
    }
    if at < args.len() { Some(args.remove(at)) } else { misuse(&format!("{name} のあとに、値を書いてください")) }
}
fn number<T: std::str::FromStr>(args: &mut Vec<String>, name: &str) -> Option<T> {
    option(args, name).map(|value| value.parse().unwrap_or_else(|_| misuse(&format!("{name} には数を書いてください: {value}"))))
}
fn flag(args: &mut Vec<String>, name: &str) -> bool {
    let before = args.len();
    args.retain(|a| a != name);
    args.len() < before
}
/// 残った中に、知らない `--名前` がないか
fn no_more_options(args: &[String]) {
    if let Some(unknown) = args.iter().find(|a| a.starts_with("--")) {
        misuse(&format!("知らない指定です: {unknown}（--help で使い方が出ます）"));
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let command = if args.is_empty() { String::new() } else { args.remove(0) };
    ExitCode::from(match command.as_str() {
        "race" => race::main(args),
        "ci" => ci::main(args),
        "busy" => quiet::busy(args),
        "lookup" => lookup::main(args),
        "--version" | "-V" => {
            say!("ultra {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "--help" | "-h" => {
            say!("{HELP}");
            0
        }
        _ => misuse(HELP),
    })
}
