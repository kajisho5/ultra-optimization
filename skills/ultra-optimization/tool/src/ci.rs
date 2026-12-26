//! 検査を走らせる。前に合格した時から、材料が 1 バイトも変わっていない検査は飛ばす

use crate::conf::{self, Table, Value};
use crate::hash::sha256;
use crate::quiet::{self, HELD, code};
use crate::run::{Scratch, program};
use crate::{flag, misuse, no_more_options, option, say};
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime};

const HELP: &str = r#"Run checks. A check that passed before and has not changed since is skipped, and reported as "passed before".

Usage:
  ultra ci ci.toml            run what changed and what did not pass last time
  ultra ci ci.toml --all      ignore the record and run everything (when new content reaches main, or nightly)
  ultra ci ci.toml --strict   run in a folder that holds only the listed files, to find forgotten ones
  ultra ci ci.toml --list     run nothing, just list what is left, in order
  Also: --stop (stop at the first failure), --record FOLDER (where to keep the record, default .ultra)

ci.toml:
  [[check]]
  name = "unit tests"
  cmd = ["cargo", "test", "--locked"]
  files = ["src", "tests", "Cargo.toml", "Cargo.lock"]   # default: the whole repository
  before = [["rustup", "component", "add", "clippy"]]    # preparation, run once, and only if a check has to run
  with = [["rustc", "--version"]]                        # tools that change the result. Their output goes into the key
  env = ["RUSTFLAGS"]                                    # variables that change the result. Their values go into the key

The key is made of cmd, before, the content of files, the output of with, the values of env, the OS and the CPU type.
If any of them changes, the check runs again. Paths and commands start at the top folder of the repository.
Files that git ignores do not count.

Order: failed last time, then new, then quickest first. Failures and interrupted checks are not recorded.

Exit codes: 0 all passed / 1 something failed / 2 bad settings"#;

struct Check {
    name: String,
    cmd: Vec<String>,
    files: Vec<String>,
    before: Vec<Vec<String>>,
    with: Vec<Vec<String>>,
    env: Vec<String>,
}

const KNOWN: [&str; 6] = ["name", "cmd", "files", "before", "with", "env"];

fn load(path: &Path) -> Result<(PathBuf, Vec<Check>), String> {
    let (base, all) = conf::read(path, &["check"])?;
    let (top, tables) = (&all[0][0], &all[1]);
    if let Some((key, _)) = top.first() {
        return Err(format!("{key} belongs under [[check]]"));
    }
    if tables.is_empty() {
        return Err("there is no [[check]]".into());
    }
    let one = |(table, name): (&Table, String)| {
        // 書き間違いを読み飛ばすと、変わったのに走らせない検査ができる
        if let Some((key, _)) = table.iter().find(|(key, _)| !KNOWN.contains(&key.as_str())) {
            return Err(format!("{name}: unknown setting {key} (known: {})", KNOWN.join(", ")));
        }
        let what = |key: &str| format!("{key} of {name}");
        let words = |key: &str| conf::get(table, key).map_or(Ok(vec![]), |v| conf::list(v, &what(key)));
        let commands = |key: &str| match conf::get(table, key) {
            None => Ok(vec![]),
            Some(Value::List(all)) => all.iter().map(|one| conf::list(one, &format!("each item in {}", what(key)))).collect(),
            Some(_) => Err(format!("{} must be an array of commands, each an array", what(key))),
        };
        let cmd = words("cmd")?;
        if cmd.is_empty() {
            return Err(format!("{} is missing", what("cmd")));
        }
        Ok(Check { cmd, files: words("files")?, before: commands("before")?, with: commands("with")?, env: words("env")?, name })
    };
    Ok((base, tables.iter().zip(conf::names("check", tables)?).map(one).collect::<Result<_, _>>()?))
}

fn git(at: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let done = Command::new("git").arg("-C").arg(at).args(args).output().map_err(|e| format!("cannot start git ({e})"))?;
    let error = || format!("git {} failed ({})", args[0], String::from_utf8_lossy(&done.stderr).trim());
    if done.status.success() { Ok(done.stdout) } else { Err(error()) }
}

/// 検査に関わるファイル。git が追っているものと、まだ追っていないが無視もしていないもの
fn listing(root: &Path, check: &Check) -> Result<Vec<String>, String> {
    let ask = |what: &[&str]| -> Result<Vec<String>, String> {
        let out = git(root, &[&["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--"], what].concat())?;
        let text = String::from_utf8(out).map_err(|_| "a file name is not UTF-8".to_string())?;
        Ok(text.split_terminator('\0').map(String::from).collect())
    };
    let mut all = if check.files.is_empty() { ask(&[])? } else { vec![] };
    for file in &check.files {
        let found = ask(&[file])?;
        if found.is_empty() {
            return Err(format!("files of {}: nothing matches {file}", check.name));
        }
        all.extend(found);
    }
    all.sort_unstable();
    all.dedup();
    Ok(all)
}

/// キーの材料。長さを先に書くので、つなぎ目がずれても別のものになる
struct Parts(Vec<u8>);
impl Parts {
    fn add(&mut self, part: impl AsRef<[u8]>) {
        self.0.extend((part.as_ref().len() as u64).to_le_bytes());
        self.0.extend(part.as_ref());
    }
    fn all(&mut self, parts: &[String]) {
        self.count(parts.len());
        parts.iter().for_each(|part| self.add(part));
    }
    fn count(&mut self, n: usize) {
        self.0.extend((n as u64).to_le_bytes());
    }
}

/// 検査の材料を全部入れたキー。確かめられない材料があれば、その理由を返す
fn key(root: &Path, check: &Check, files: &[String]) -> Result<String, String> {
    let mut parts = Parts(vec![]);
    ["ultra-ci/1", std::env::consts::OS, std::env::consts::ARCH].iter().for_each(|part| parts.add(part));
    parts.all(&check.cmd);
    parts.count(check.before.len());
    check.before.iter().for_each(|cmd| parts.all(cmd));
    parts.count(check.env.len());
    for name in &check.env {
        parts.add(name);
        // 決めていないのと、空なのは別のこと
        parts.all(&std::env::var_os(name).map(|value| value.to_string_lossy().into_owned()).into_iter().collect::<Vec<_>>());
    }
    parts.count(check.with.len());
    for cmd in &check.with {
        let done = Command::new(program(root, &cmd[0])).args(&cmd[1..]).current_dir(root).stdin(Stdio::null()).output();
        let done = done.ok().filter(|done| done.status.success()).ok_or(format!("{} gives no answer", cmd.join(" ")))?;
        parts.all(cmd);
        parts.add(done.stdout);
        parts.add(done.stderr);
    }
    for name in files {
        parts.add(name);
        let path = root.join(name);
        let mut look = || -> std::io::Result<bool> {
            let about = match fs::symlink_metadata(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    parts.add("gone");
                    return Ok(true);
                }
                about => about?,
            };
            if about.is_symlink() {
                parts.add(fs::read_link(&path)?.to_string_lossy().as_bytes());
                if !path.is_file() {
                    return Ok(true);
                }
            } else if about.is_dir() {
                return Ok(false);
            }
            #[cfg(unix)]
            parts.add([u8::from(std::os::unix::fs::PermissionsExt::mode(&about.permissions()) & 0o111 != 0)]);
            parts.add(sha256(File::open(&path)?)?);
            Ok(true)
        };
        match look() {
            Ok(true) => {}
            Ok(false) => return Err(format!("{name} is another repository (a submodule) whose content cannot be checked")),
            Err(e) => return Err(format!("{name} cannot be read ({e})")),
        }
    }
    let hash = sha256(&parts.0[..]).map_err(|e| e.to_string())?;
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}

/// 合格の記録と、前に走らせたときの時間
struct Book {
    at: PathBuf,
    past: Vec<(String, f64, bool)>,
}
/// 合格の記録は、新しいものからこの数だけ残す
const KEEP: usize = 1000;

impl Book {
    fn open(at: PathBuf) -> Self {
        let line = |line: &str| {
            let mut parts = line.splitn(3, '\t');
            let (ok, seconds) = (parts.next()? == "ok", parts.next()?.parse().ok()?);
            Some((parts.next()?.to_string(), seconds, ok))
        };
        let past = fs::read_to_string(at.join("past.tsv")).unwrap_or_default().lines().filter_map(line).collect();
        Book { at, past }
    }
    fn page(&self, key: &str) -> PathBuf {
        self.at.join("passed").join(key)
    }
    /// 前に合格していれば、そのときの秒。書きかけや、壊れた記録は使わない
    fn passed(&self, key: &str) -> Option<f64> {
        let page = self.page(key);
        let text = fs::read_to_string(&page).ok()?;
        let seconds = text.strip_prefix(key)?.strip_prefix('\t')?.strip_suffix('\n')?.parse().ok()?;
        // 使った記録は、古い順に消すときに残す
        let _ = File::options().append(true).open(page).and_then(|f| f.set_modified(SystemTime::now()));
        Some(seconds)
    }
    fn write(&self, to: &Path, text: &str) -> std::io::Result<()> {
        fs::create_dir_all(self.at.join("passed"))?;
        // 記録そのものは、リポの変更にもキーにも数えない
        fs::write(self.at.join(".gitignore"), "*\n")?;
        let half = self.at.join(format!("half-{}", std::process::id()));
        fs::write(&half, text)?;
        fs::rename(half, to)
    }
    /// 走らせた結果を残す。失敗したら、同じキーの前の合格も消す
    fn keep(&mut self, name: &str, key: Option<&str>, seconds: f64, ok: bool) -> std::io::Result<()> {
        self.past.retain(|(old, ..)| old != name);
        self.past.push((name.into(), seconds, ok));
        let past: String = self.past.iter().map(|(name, seconds, ok)| format!("{}\t{seconds:.2}\t{name}\n", if *ok { "ok" } else { "ng" })).collect();
        self.write(&self.at.join("past.tsv"), &past)?;
        let Some(key) = key else { return Ok(()) };
        if ok {
            self.write(&self.page(key), &format!("{key}\t{seconds:.2}\n"))
        } else {
            fs::remove_file(self.page(key)).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) })
        }
    }
    /// 古い記録を消す。消えても、走らせ直すだけで困らない
    fn tidy(&self) -> std::io::Result<()> {
        let mut all: Vec<_> = fs::read_dir(self.at.join("passed"))?.flatten().filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
        all.sort_unstable_by(|a, b| b.cmp(a));
        all.iter().skip(KEEP).try_for_each(|(_, path)| fs::remove_file(path))
    }
    /// 前に失敗したもの → 初めてのもの → 前に早く終わったもの
    fn rank(&self, name: &str) -> (u8, f64) {
        match self.past.iter().find(|(old, ..)| old == name) {
            Some((_, _, false)) => (0, 0.0),
            None => (1, 0.0),
            Some((_, seconds, true)) => (2, *seconds),
        }
    }
}

/// 走らせて、終わり方を返す。計測とは重ならないようにする
fn execute(cmd: &[String], at: &Path) -> Result<(), String> {
    let _turn = quiet::wait(false);
    match Command::new(program(at, &cmd[0])).args(&cmd[1..]).current_dir(at).env(HELD, "1").stdin(Stdio::null()).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{} exited with {}", cmd[0], code(status))),
        Err(e) => Err(format!("{} cannot be started ({e})", cmd[0])),
    }
}

/// `files` のファイルだけを、同じ並びで写す
fn copy(root: &Path, files: &[String], to: &Path) -> std::io::Result<()> {
    for name in files {
        let (from, to) = (root.join(name), to.join(name));
        fs::create_dir_all(to.parent().unwrap_or(Path::new(".")))?;
        if from.is_file() {
            fs::copy(from, to)?;
        }
    }
    Ok(())
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let (every, strict, list, stop) = (flag(&mut args, "--all"), flag(&mut args, "--strict"), flag(&mut args, "--list"), flag(&mut args, "--stop"));
    let record = option(&mut args, "--record");
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("name one ci.toml (format: ultra ci --help)") };
    let wrong = |e: String| -> ! { misuse(&format!("bad settings: {e}")) };
    let (base, checks) = load(Path::new(path)).unwrap_or_else(|e| wrong(e));
    let root = git(&base, &["rev-parse", "--show-toplevel"]).unwrap_or_else(|e| wrong(e));
    let root = PathBuf::from(String::from_utf8_lossy(&root).trim_end());
    let mut book = Book::open(record.map_or(root.join(".ultra"), PathBuf::from));

    let (mut todo, mut skipped, mut saved) = (vec![], 0, 0.0);
    for check in &checks {
        let files = listing(&root, check).unwrap_or_else(|e| wrong(e));
        let key = key(&root, check, &files);
        if let Some(seconds) = key.as_ref().ok().filter(|_| !every && !strict).and_then(|key| book.passed(key)) {
            say!("passed before  {} ({seconds:.1} s last time)", check.name);
            (skipped, saved) = (skipped + 1, saved + seconds);
        } else {
            todo.push((check, files, key));
        }
    }
    todo.sort_by(|(a, ..), (b, ..)| {
        let ((a, long_a), (b, long_b)) = (book.rank(&a.name), book.rank(&b.name));
        a.cmp(&b).then(long_a.total_cmp(&long_b))
    });
    if list {
        todo.iter().for_each(|(check, ..)| say!("to run  {}", check.name));
        return 0;
    }

    let (mut passed, mut failed, mut ready) = (0, vec![], HashSet::new());
    let left = todo.len();
    for (i, (check, files, key)) in todo.iter().enumerate() {
        say!("---- {}", check.name);
        if let Err(why) = key {
            say!("({why}, so a pass will not be recorded)");
        }
        // 中でビルドもするので、メモリの上ではなく、ふつうの一時フォルダに置く
        let scratch = strict.then(|| Scratch::on(std::env::temp_dir()));
        let at = scratch.as_ref().map_or(root.clone(), |s| s.at("only"));
        if strict && let Err(e) = copy(&root, files, &at) {
            misuse(&format!("cannot copy to the temporary folder ({e})"));
        }
        let start = Instant::now();
        // 同じ準備は、1 回だけ
        let mut prepare = || {
            for cmd in check.before.iter().filter(|cmd| strict || !ready.contains(cmd)).collect::<Vec<_>>() {
                execute(cmd, &at)?;
                ready.insert(cmd);
            }
            Ok(())
        };
        let end = prepare().and_then(|()| execute(&check.cmd, &at));
        let seconds = start.elapsed().as_secs_f64();
        // 走っている間に材料が変わったら、どの中身で合格したのか分からない
        let still = |old: &&String| listing(&root, check).and_then(|files| self::key(&root, check, &files)).is_ok_and(|new| new == **old);
        let sure = key.as_ref().ok().filter(|key| end.is_err() || still(key));
        if !strict && end.is_ok() && key.is_ok() && sure.is_none() {
            say!("(not recorded: listed files changed during the run. Put files that the check creates in .gitignore, or take them out of files)");
        }
        // --strict は写しの中の結果なので、記録しない
        if !strict && let Err(e) = book.keep(&check.name, sure.map(String::as_str), seconds, end.is_ok()) {
            say!("note: cannot write the record to {} ({e}). The same checks will run next time", book.at.display());
        }
        match end {
            Ok(()) => {
                say!("passed  {} ({seconds:.1} s)", check.name);
                passed += 1;
            }
            Err(why) => {
                say!("failed  {} ({seconds:.1} s)  {why}", check.name);
                failed.push(check.name.as_str());
                if stop && i + 1 < left {
                    say!("{} not run (--stop)", left - i - 1);
                    break;
                }
            }
        }
    }
    let _ = book.tidy();
    let time = if skipped > 0 { format!(" ({saved:.1} s in all last time)") } else { String::new() };
    say!("\npassed {passed}, passed before {skipped}{time}, failed {}", failed.len());
    if !failed.is_empty() {
        say!("failed: {}", failed.join(", "));
        if strict {
            say!("if a check fails only here, a file is missing from its files");
        }
    }
    u8::from(!failed.is_empty())
}
