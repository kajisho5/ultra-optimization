//! ultra-optimization のツール。外部ライブラリは使わない

mod card;
mod ci;
mod conf;
mod count;
#[allow(dead_code)] // ロゴとホームページだけが使うものもある
mod draw;
mod hash;
mod judge;
mod lookup;
mod next;
mod quiet;
mod race;
mod run;
mod sweep;

use std::io::Write;
use std::process::ExitCode;

const HELP: &str = "\
Usage:
  ultra race race.toml     race candidates: right first, then fast (or small), then lean. Format: ultra race --help
  ultra sweep race.toml    try every build and run setting by itself, and keep what wins. Help: ultra sweep --help
  ultra next race.toml     hand out the next change to try, likely ones first. Help: ultra next --help
  ultra ci ci.toml         run checks, skipping those that passed and have not changed. Format: ultra ci --help
  ultra count -- COMMAND   run a build or a test, and count compilations that ran more than once. Help: ultra count --help
  ultra busy -- COMMAND    run a build or a test so that it never overlaps a timing
  ultra lookup WORD WORD   find a pattern among 664 classic and modern sources. Help: ultra lookup --help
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
    if at < args.len() { Some(args.remove(at)) } else { misuse(&format!("{name} needs a value")) }
}
fn number<T: std::str::FromStr>(args: &mut Vec<String>, name: &str) -> Option<T> {
    option(args, name).map(|value| value.parse().unwrap_or_else(|_| misuse(&format!("{name} needs a number, not {value}"))))
}
/// `1 case`、`3 cases`
fn many(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}
fn flag(args: &mut Vec<String>, name: &str) -> bool {
    let before = args.len();
    args.retain(|a| a != name);
    args.len() < before
}
/// 残った中に、知らない `--名前` がないか
fn no_more_options(args: &[String]) {
    if let Some(unknown) = args.iter().find(|a| a.starts_with("--")) {
        misuse(&format!("unknown option: {unknown} (see --help)"));
    }
}

fn main() -> ExitCode {
    if let Some(code) = count::stand_in() {
        // Windows の終了コードは 32 ビットある
        std::process::exit(code);
    }
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if raw.first().is_some_and(|a| a == "count") {
        return ExitCode::from(count::main(raw[1..].to_vec()));
    }
    let mut args: Vec<String> = raw.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    let command = if args.is_empty() { String::new() } else { args.remove(0) };
    ExitCode::from(match command.as_str() {
        "race" => race::main(args),
        "sweep" => sweep::main(args),
        "next" => next::main(args),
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
