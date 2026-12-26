//! `ultra count`：ビルドや試験の間に、同じコンパイルが何回走ったかを数える。
//!
//! 一時フォルダに、`rustc` や `cc` と同じ名前の中継役を置き、PATH の先頭に足す。中継役の中身は、このツール自身。
//! 記録に失敗しても、本来のコマンドは止めない

use crate::hash::sha256;
use crate::quiet::code;
use crate::run::Scratch;
use crate::{flag, many, misuse, option};
use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const HELP: &str = "\
Count how often the same compilation runs, and what the repeats cost.

  ultra count -- cargo test
  ultra count --tool protoc -- make     count another program as well (may be repeated)

Runs the command as usual. Nothing in the project changes, and its output and exit code stay the same. The report goes
to standard error. Counted: rustc, rustdoc, cc, c++, gcc, g++, clang, clang++, clang-cl, cl, swiftc, javac, tsc.

Two calls are the same work if everything but the place of the output is equal: the program, the arguments and the
content of the input files (for Rust, of every .rs file beside or below the crate root). The path of the
working folder does not count, so building the same copy in two folders is a repeat. Included C headers are not
compared. What is listed is a candidate, not proof of waste: after you remove a repeat, check that the answers are
still the same.

Only calls that find the program through PATH are seen. What is already built does not run, so it is not counted.
Calls made from inside a counted call belong to that call. Times are added up, also those that ran side by side.

Exit code: that of the command";

const TOOLS: [&str; 13] = ["rustc", "rustdoc", "cc", "c++", "gcc", "g++", "clang", "clang++", "clang-cl", "cl", "swiftc", "javac", "tsc"];
/// 記録を置くフォルダ。中継役は、これがあるときだけ働く
const PLACE: &str = "ULTRA_COUNT";
/// 数えている最中の印。中で呼ばれたものは、二重に数えない
const INSIDE: &str = "ULTRA_COUNT_INSIDE";
/// 数え始める前の PATH。本物は、ここからだけ探す。ビルドの途中で前に足された、同じ名前のものを見つけると、
/// それが中継役を呼び返して、終わらなくなることがある
const BEFORE: &str = "ULTRA_COUNT_PATH";
/// 一覧に出す数
const ROWS: usize = 20;

fn find(name: &OsStr, path: &OsStr) -> Option<PathBuf> {
    let file = |folder: PathBuf| folder.join(name).with_extension_of_os();
    env::split_paths(path).map(file).find(|path| runs(path))
}
trait OsName {
    fn with_extension_of_os(self) -> PathBuf;
}
impl OsName for PathBuf {
    fn with_extension_of_os(mut self) -> PathBuf {
        if cfg!(windows) && self.extension().is_none_or(|e| !e.eq_ignore_ascii_case("exe")) {
            self.as_mut_os_string().push(".exe");
        }
        self
    }
}
fn runs(path: &Path) -> bool {
    let Ok(about) = fs::metadata(path) else { return false };
    #[cfg(unix)]
    let may = std::os::unix::fs::PermissionsExt::mode(&about.permissions()) & 0o111 != 0;
    #[cfg(not(unix))]
    let may = true;
    about.is_file() && may
}

pub fn main(mut args: Vec<OsString>) -> u8 {
    let split = args.iter().position(|a| a == "--");
    let command = split.map(|at| args.split_off(at)).unwrap_or_default();
    let mut args: Vec<String> = args.into_iter().map(|a| a.to_string_lossy().into_owned()).collect();
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        crate::say!("{HELP}");
        return 0;
    }
    let mut tools: Vec<String> = TOOLS.map(String::from).into();
    while let Some(tool) = option(&mut args, "--tool") {
        if tool.contains(['/', '\\']) {
            misuse(&format!("--tool needs a name, not a path: {tool}"));
        }
        if !tools.contains(&tool) {
            tools.push(tool);
        }
    }
    let Some((program, rest)) = command.get(1..).and_then(<[_]>::split_first).filter(|_| args.is_empty()) else {
        misuse("write the command after -- (e.g. ultra count -- cargo test)")
    };

    let scratch = Scratch::on(env::temp_dir());
    let stands = scratch.at("bin");
    let place = scratch.at("calls");
    // 別の ultra count の中で始まったときは、外側の中継役を除く。残すと、それを本物と取り違えて、自分を呼び続ける
    let outer = env::var_os(PLACE).map(|place| PathBuf::from(place).with_file_name("bin"));
    let path = env::var_os("PATH").unwrap_or_default();
    let before = env::join_paths(env::split_paths(&path).filter(|folder| Some(folder) != outer.as_ref())).unwrap_or(path);
    let ready = place_stand_ins(&stands, &place, &tools, &before);
    ready.unwrap_or_else(|e| misuse(&format!("cannot prepare the counting ({e})")));
    let path = env::join_paths(std::iter::once(stands.clone()).chain(env::split_paths(&before)));
    let path = path.unwrap_or_else(|e| misuse(&format!("cannot extend PATH ({e})")));
    let start = Instant::now();
    // Windows は、起動する側の PATH から探す。数えるコマンドを直接渡されたときは、中継役を呼ぶ
    let direct = stands.join(program).with_extension_of_os();
    let program = if direct.is_file() && !program.to_string_lossy().contains(['/', '\\']) { direct.into_os_string() } else { program.clone() };
    let done = Command::new(&program).args(rest).env("PATH", path).env(BEFORE, &before).env(PLACE, &place).env_remove(INSIDE).status();
    let status = done.unwrap_or_else(|e| misuse(&format!("cannot start {} ({e})", program.to_string_lossy())));
    report(&place, start.elapsed());
    code(status).try_into().unwrap_or(1)
}

fn place_stand_ins(stands: &Path, place: &Path, tools: &[String], before: &OsStr) -> std::io::Result<()> {
    fs::create_dir(stands)?;
    fs::create_dir(place)?;
    let me = env::current_exe()?;
    // 入っていないコマンドの中継役は置かない。あるかどうかで動きを変えるビルドがある
    for tool in tools.iter().filter(|tool| find(OsStr::new(tool), before).is_some()) {
        let to = stands.join(tool).with_extension_of_os();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&me, to)?;
        #[cfg(not(unix))]
        fs::hard_link(&me, &to).or_else(|_| fs::copy(&me, &to).map(|_| ()))?;
    }
    Ok(())
}

/// 中継役として呼ばれたなら、本物を走らせて、その終了コードを返す
pub fn stand_in() -> Option<i32> {
    let place = PathBuf::from(env::var_os(PLACE)?);
    let mut args = env::args_os();
    let called = PathBuf::from(args.next()?);
    let name = if cfg!(windows) { called.file_stem()? } else { called.file_name()? }.to_os_string();
    let stands = place.with_file_name("bin");
    if !stands.join(&name).with_extension_of_os().is_file() {
        return None;
    }
    let args: Vec<OsString> = args.collect();
    let Some(real) = find(&name, &env::var_os(BEFORE)?) else {
        eprintln!("ultra count: {} is not on PATH", name.to_string_lossy());
        return Some(127);
    };
    let work = if env::var_os(INSIDE).is_none() { work(&name, &real, &args) } else { None };
    let mut command = Command::new(&real);
    command.args(&args).env(INSIDE, "1");
    // 本物からは、中継役が見えないようにする。PATH で自分の次を探すもの（ccache など）が、ここへ戻ってこない
    if let Some(Ok(path)) = env::var_os("PATH").map(|path| env::join_paths(env::split_paths(&path).filter(|folder| *folder != stands))) {
        command.env("PATH", path);
    }
    let start = Instant::now();
    let status = match command.status() {
        Ok(status) => status,
        Err(e) => {
            eprintln!("ultra count: cannot start {} ({e})", real.display());
            return Some(126);
        }
    };
    if let Some((key, label)) = work {
        let when = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
        let _ = fs::write(place.join(format!("{}-{when}", std::process::id())), format!("{key}\n{}\n{label}", start.elapsed().as_micros()));
    }
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return Some(128 + signal);
    }
    Some(code(status))
}
/// 作業フォルダの場所を `.` に置き換える。写しを別のフォルダで作っただけなら、同じ仕事と数えるため
/// （`--remap-path-prefix=/a/copy1=.` と `/a/copy2=.` など）。`/a/copy1` で `/a/copy10` は置き換えない
fn without_here(arg: &str, here: &str) -> String {
    if Path::new(here).parent().is_none() {
        return arg.into();
    }
    let mut made = String::new();
    let mut rest = arg;
    while let Some(at) = rest.find(here) {
        let (before, after) = (&rest[..at], &rest[at + here.len()..]);
        made += before;
        let ends = after.chars().next().is_none_or(|c| matches!(c, '/' | '\\' | '=' | ':' | ';' | ',' | ' ' | '"' | '\''));
        made += if ends { "." } else { here };
        rest = after;
    }
    made + rest
}

/// 値を次の引数で受ける、出力先の指定。値ごと除く
const OUTPUT: [&str; 6] = ["--out-dir", "-o", "-MF", "-MT", "-MQ", "-d"];
/// 後ろに値がつながる、出力先の指定
const JOINED: [&str; 8] = ["--out-dir=", "-Cincremental=", "-Cmetadata=", "-Cextra-filename=", "--diagnostic-width=", "/Fo", "/Fe", "/Fd"];
/// `-C 名前=値` のうち、出力の名前と置き場所だけを決めるもの
const CODEGEN: [&str; 3] = ["incremental=", "metadata=", "extra-filename="];

/// `(仕事のハッシュ, 一覧に出す名前)`。入力のファイルが 1 つもなければ、バージョンを聞いただけなどなので数えない
fn work(name: &OsStr, real: &Path, args: &[OsString]) -> Option<(String, String)> {
    let here = env::current_dir().ok()?.to_string_lossy().into_owned();
    let mut parts = vec![format!("{}", real.display())];
    let (mut first, mut krate) = (None, None);
    let mut rest = args.iter().map(|a| a.to_string_lossy());
    while let Some(arg) = rest.next() {
        if OUTPUT.contains(&&*arg) {
            rest.next();
            continue;
        }
        if JOINED.iter().any(|start| arg.starts_with(start)) {
            continue;
        }
        if arg == "-C" {
            let value = rest.next().unwrap_or_default();
            if !CODEGEN.iter().any(|start| value.starts_with(start)) {
                parts.push(format!("-C {}", without_here(&value, &here)));
            }
            continue;
        }
        if arg == "--crate-name" {
            krate = rest.next().map(|name| name.into_owned());
            parts.push(format!("crate {}", krate.as_deref().unwrap_or_default()));
            continue;
        }
        if arg.starts_with("--emit=") {
            parts.push(arg.split(',').map(|kind| kind.rsplit_once('=').filter(|_| kind.matches('=').count() > usize::from(kind.starts_with("--emit="))).map_or(kind, |(kind, _)| kind)).collect::<Vec<_>>().join(","));
            continue;
        }
        // `名前=場所`、`種類=場所`、`@場所` の、場所のところ
        let at = arg.find('=').map_or(usize::from(arg.starts_with('@')), |i| i + 1);
        let (head, place) = arg.split_at(at);
        let whole = Path::new(&*arg);
        if whole.is_file() {
            first.get_or_insert_with(|| whole.to_path_buf());
            parts.push(content(whole).ok()?);
        } else if !place.is_empty() && Path::new(place).is_file() {
            parts.push(format!("{head}{}", hex(File::open(place).and_then(sha256).ok()?)));
        } else if !place.is_empty() && Path::new(place).is_dir() {
            parts.push(format!("{head}folder"));
        } else {
            parts.push(without_here(&arg, &here));
        }
    }
    let first = first?;
    // build.rs が作ったコードと、コードに埋め込まれるバージョン
    if let Some(made) = env::var_os("OUT_DIR") {
        parts.push(tree(Path::new(&made), None).ok()?);
    }
    parts.extend(["CARGO_PKG_NAME", "CARGO_PKG_VERSION"].map(|name| env::var(name).unwrap_or_default()));
    let file = first.file_name().unwrap_or_default().to_string_lossy();
    let label = format!("{} {}{}", name.to_string_lossy(), krate.unwrap_or(file.into_owned()), if args.iter().any(|a| a == "--test") { " (test)" } else { "" });
    Some((hex(sha256(parts.join("\0").as_bytes()).ok()?), label.replace('\n', " ")))
}

/// 入力の中身。Rust のコードは、ほかのファイルを名前なしで読み込むので、同じフォルダより下の .rs を全部含める
fn content(path: &Path) -> std::io::Result<String> {
    if path.extension().is_some_and(|e| e == "rs") {
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        return Ok(format!("{} {}", path.file_name().unwrap_or_default().to_string_lossy(), tree(folder, Some("rs"))?));
    }
    Ok(hex(sha256(File::open(path)?)?))
}
fn tree(folder: &Path, only: Option<&str>) -> std::io::Result<String> {
    let mut names: Vec<_> = fs::read_dir(folder)?.collect::<Result<Vec<_>, _>>()?.into_iter().map(|item| item.path()).collect();
    names.sort();
    let mut all = String::new();
    for path in names {
        let kind = fs::symlink_metadata(&path)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if kind.is_dir() && name != "target" && !name.starts_with('.') {
            all += &format!("{name}/{}\n", tree(&path, only)?);
        } else if kind.is_file() && only.is_none_or(|only| path.extension().is_some_and(|e| e == only)) {
            all += &format!("{name} {}\n", hex(sha256(File::open(&path)?)?));
        }
    }
    Ok(hex(sha256(all.as_bytes())?))
}
pub fn hex(hash: [u8; 32]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

fn report(place: &Path, whole: Duration) {
    let mut all: BTreeMap<String, (String, Vec<f64>)> = BTreeMap::new();
    for item in fs::read_dir(place).into_iter().flatten().flatten() {
        let text = fs::read_to_string(item.path()).unwrap_or_default();
        let mut lines = text.lines();
        if let (Some(key), Some(Ok(micros)), Some(label)) = (lines.next(), lines.next().map(str::parse::<f64>), lines.next()) {
            all.entry(key.into()).or_insert_with(|| (label.into(), vec![])).1.push(micros / 1e6);
        }
    }
    let calls: usize = all.values().map(|(_, times)| times.len()).sum();
    let spent: f64 = all.values().flat_map(|(_, times)| times).sum();
    if calls == 0 {
        eprintln!("\nultra count: nothing was compiled through PATH. It may be built already, or the compiler is called by its full path");
        return;
    }
    eprintln!("\nultra count: {}, {spent:.1} s added up, in {:.1} s", many(calls, "compilation"), whole.as_secs_f64());
    // いちばん長くかかった 1 回は要るとみなす
    let saved = |times: &[f64]| times.iter().sum::<f64>() - times.iter().fold(0.0_f64, |a, &b| a.max(b));
    let mut rows: Vec<_> = all.into_values().filter(|(_, times)| times.len() > 1).collect();
    if rows.is_empty() {
        eprintln!("  none of them ran twice");
        return;
    }
    rows.sort_by(|a, b| saved(&b.1).total_cmp(&saved(&a.1)).then(a.0.cmp(&b.0)));
    for (label, times) in rows.iter().take(ROWS) {
        eprintln!("  {:3} runs {:8.1} s   {label:<28} {} could be saved, {:.1} s", times.len(), times.iter().sum::<f64>(), times.len() - 1, saved(times));
    }
    if rows.len() > ROWS {
        eprintln!("  ({} more)", rows.len() - ROWS);
    }
    eprintln!("  in all: up to {:.1} s in {}", rows.iter().map(|row| saved(&row.1)).sum::<f64>(), many(rows.iter().map(|row| row.1.len() - 1).sum(), "repeat"));
}
