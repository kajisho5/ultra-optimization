//! 前回の合格を使ってよいときだけ、検査を飛ばすことを確かめる

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Repo(PathBuf);

/// 試験ごとの、小さなリポ
fn repo(name: &str) -> Repo {
    // 試験の置き場所はこのリポの中（target）なので、git がそこを別のリポとして見るように init する
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(at.join("src")).unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&at).status().unwrap().success());
    for (name, text) in [("src/a.txt", "abc"), ("src/b.txt", "def"), ("c.txt", ""), (".gitignore", "out*\n")] {
        fs::write(at.join(name), text).unwrap();
    }
    Repo(at)
}
/// 検査 1 つ。entrant は、「right」なら合格、「exits」なら入力が空のとき終了コード 3
fn check(name: &str, kind: &str, input: &str, more: &str) -> String {
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    format!("[[check]]\nname = \"{name}\"\ncmd = ['{}', '{kind}', '{input}', 'out-{name}']\n{more}\n", entrant.display())
}

impl Repo {
    fn checks(&self, checks: &[String]) {
        fs::write(self.0.join("ci.toml"), checks.concat()).unwrap();
    }
    fn write(&self, name: &str, text: &str) {
        fs::write(self.0.join(name), text).unwrap();
    }
    fn ultra(&self, args: &[&str], env: &[(&str, &str)]) -> (i32, String) {
        let mut ultra = Command::new(env!("CARGO_BIN_EXE_ultra"));
        ultra.args(["ci", "ci.toml"]).args(args).current_dir(&self.0).env_remove("ULTRA_TEST").envs(env.iter().copied());
        let done = ultra.output().unwrap();
        (done.status.code().unwrap(), String::from_utf8(done.stdout).unwrap() + &String::from_utf8(done.stderr).unwrap())
    }
    fn lines(&self, args: &[&str]) -> (i32, Vec<String>, String) {
        let (code, out) = self.ultra(args, &[]);
        let heads = ["passed  ", "passed before  ", "failed  ", "to run  "];
        let lines = out.lines().filter(|l| heads.iter().any(|h| l.starts_with(h))).map(|l| l.split(" (").next().unwrap().into()).collect();
        (code, lines, out)
    }
    /// 走らせて、検査ごとの結果を確かめる。前に早く終わった順に並ぶので、順番は見ない
    #[track_caller]
    fn says(&self, args: &[&str], code: i32, seen: &[&str]) {
        let (got, mut lines, out) = self.lines(args);
        let mut seen = seen.to_vec();
        lines.sort_unstable();
        seen.sort_unstable();
        assert_eq!((got, &lines[..]), (code, &seen.iter().map(|s| s.to_string()).collect::<Vec<_>>()[..]), "{out}");
    }
    /// 順番まで確かめる
    #[track_caller]
    fn in_order(&self, args: &[&str], code: i32, seen: &[&str]) {
        let (got, lines, out) = self.lines(args);
        assert_eq!((got, lines.join("、")), (code, seen.join("、")), "{out}");
    }
}

#[test]
fn passes_are_used_until_something_changes() {
    let repo = repo("ci-basic");
    repo.checks(&[check("a", "right", "src/a.txt", "files = [\"src/a.txt\"]"), check("all", "right", "c.txt", "")]);
    repo.says(&[], 0, &["passed  a", "passed  all"]);
    repo.says(&[], 0, &["passed before  a", "passed before  all"]);

    // 大きさと更新時刻が同じでも、中身が変われば走らせ直す
    let file = repo.0.join("src/a.txt");
    let time = fs::metadata(&file).unwrap().modified().unwrap();
    repo.write("src/a.txt", "abd");
    File::options().append(true).open(&file).unwrap().set_modified(time).unwrap();
    repo.says(&[], 0, &["passed  a", "passed  all"]);

    // 関わりのないファイルなら、a は走らせない。まだ git に足していないファイルも、変更に数える
    repo.write("new.txt", "x");
    repo.says(&[], 0, &["passed before  a", "passed  all"]);
    // git が無視するファイルは数えない
    repo.write("out.log", "x");
    repo.says(&[], 0, &["passed before  a", "passed before  all"]);
    // 元に戻せば、前の合格がまた使える
    fs::remove_file(repo.0.join("new.txt")).unwrap();
    repo.says(&[], 0, &["passed before  a", "passed before  all"]);
    fs::remove_file(repo.0.join("src/b.txt")).unwrap();
    repo.says(&["--list"], 0, &["passed before  a", "to run  all"]);
    repo.says(&["--all"], 0, &["passed  a", "passed  all"]);
}

/// 通ったところまでは残し、次は失敗したものだけを、最初に走らせる
#[test]
fn only_what_failed_runs_again() {
    let repo = repo("ci-failure");
    let checks = [check("a", "right", "src/a.txt", "files = [\"src\"]"), check("slow", "slow", "src/b.txt", "files = [\"src\"]"), check("c", "exits", "c.txt", "files = [\"c.txt\"]")];
    repo.checks(&checks);
    repo.says(&[], 1, &["passed  a", "passed  slow", "failed  c"]);
    repo.says(&[], 1, &["passed before  a", "passed before  slow", "failed  c"]);
    repo.write("src/a.txt", "x");
    // 失敗したもの → 初めてのもの → 早く終わるもの
    repo.checks(&[&checks[1..2], &checks[..1], &checks[2..], &[check("new", "right", "c.txt", "")]].concat());
    repo.in_order(&["--list"], 0, &["to run  c", "to run  new", "to run  a", "to run  slow"]);
    repo.in_order(&["--stop"], 1, &["failed  c"]);
    repo.write("c.txt", "x");
    repo.in_order(&[], 0, &["passed  c", "passed  new", "passed  a", "passed  slow"]);
}

/// --all で失敗したら、同じ中身で合格した記録も消す
#[test]
fn a_failure_takes_the_old_pass_away() {
    let repo = repo("ci-flaky");
    // 1 回目は合格、2 回目は出力先がフォルダになっていて失敗する
    repo.checks(&[check("a", "right", "src/a.txt", "files = [\"src\"]")]);
    repo.says(&[], 0, &["passed  a"]);
    fs::remove_file(repo.0.join("out-a")).unwrap();
    fs::create_dir(repo.0.join("out-a")).unwrap();
    repo.says(&[], 0, &["passed before  a"]);
    repo.says(&["--all"], 1, &["failed  a"]);
    fs::remove_dir(repo.0.join("out-a")).unwrap();
    repo.says(&[], 0, &["passed  a"]);
}

#[test]
fn tools_and_environment_count() {
    let repo = repo("ci-parts");
    let me = env!("CARGO_BIN_EXE_ultra");
    let files = "files = [\"src\"]\nenv = [\"ULTRA_TEST\"]";
    repo.checks(&[check("a", "right", "src/a.txt", files)]);
    for (env, used) in [(&[][..], false), (&[], true), (&[("ULTRA_TEST", "")], false), (&[("ULTRA_TEST", "1")], false), (&[("ULTRA_TEST", "")], true)] {
        let (code, out) = repo.ultra(&[], env);
        assert_eq!((code, out.contains("passed before  a")), (0, used), "{env:?} {out}");
    }
    // 道具の答えと、コマンドも材料になる
    repo.checks(&[check("a", "right", "src/a.txt", &format!("{files}\nwith = [['{me}', '--version']]"))]);
    repo.says(&[], 0, &["passed  a"]);
    repo.says(&[], 0, &["passed before  a"]);
    repo.checks(&[check("a", "stdout", "src/a.txt", files)]);
    repo.says(&[], 0, &["passed  a"]);

    // 材料を確かめられないときは、毎回走らせる
    repo.checks(&[check("a", "right", "src/a.txt", &format!("{files}\nwith = [['{me}', 'no-such-command']]"))]);
    for _ in 0..2 {
        repo.says(&[], 0, &["passed  a"]);
    }
}

/// 走っている間に材料が変わったら、記録しない
#[test]
fn moving_inputs_are_not_recorded() {
    let repo = repo("ci-moving");
    // wavers は、走るたびに src の中のファイルを書き替える
    repo.checks(&[check("a", "wavers", "src/a.txt", "files = [\"src\"]"), check("b", "wavers", "c.txt", "files = [\"src/a.txt\"]")]);
    for used in ["passed  b", "passed before  b"] {
        let (code, out) = repo.ultra(&[], &[]);
        assert!(code == 0 && out.contains("not recorded: listed files changed") && out.contains("\npassed  a") && out.contains(used), "{out}");
    }
}

/// 壊れた記録や、ほかの検査の記録は使わない
#[test]
fn damaged_records_are_ignored() {
    let repo = repo("ci-damage");
    repo.checks(&[check("a", "right", "src/a.txt", "files = [\"src\"]")]);
    repo.says(&[], 0, &["passed  a"]);
    let page = fs::read_dir(repo.0.join(".ultra/passed")).unwrap().next().unwrap().unwrap().path();
    let text = fs::read_to_string(&page).unwrap();
    for damaged in ["", &text[..text.len() - 1], &text.replacen(|c: char| c.is_ascii_hexdigit(), "z", 1)] {
        fs::write(&page, damaged).unwrap();
        repo.says(&["--list"], 0, &["to run  a"]);
    }
    fs::write(&page, text).unwrap();
    repo.says(&["--list"], 0, &["passed before  a"]);
}

/// files の書き忘れは、--strict で見つける
#[test]
fn strict_finds_what_is_missing() {
    let repo = repo("ci-strict");
    repo.checks(&[check("good", "right", "src/a.txt", "files = [\"src\"]"), check("bad", "right", "c.txt", "files = [\"src\"]")]);
    repo.says(&[], 0, &["passed  good", "passed  bad"]);
    repo.says(&["--strict"], 1, &["passed  good", "failed  bad"]);
    // 写しの中の結果は記録しない
    repo.says(&[], 0, &["passed before  good", "passed before  bad"]);
}

/// 準備は、走らせる検査があるときだけ、1 回だけ。失敗したら、その検査の失敗にする
#[test]
fn preparation() {
    let repo = repo("ci-before");
    let me = env!("CARGO_BIN_EXE_ultra");
    let more = |cmd: &str| format!("files = [\"src\"]\nbefore = [['{me}', '{cmd}']]");
    repo.checks(&[check("a", "right", "src/a.txt", &more("--version")), check("b", "right", "src/b.txt", &more("--version"))]);
    let count = |(code, out): (i32, String)| (code, out.lines().filter(|l| *l == concat!("ultra ", env!("CARGO_PKG_VERSION"))).count());
    assert_eq!(count(repo.ultra(&[], &[])), (0, 1));
    assert_eq!(count(repo.ultra(&[], &[])), (0, 0));
    repo.checks(&[check("a", "right", "src/a.txt", &more("no-such-command"))]);
    repo.says(&[], 1, &["failed  a"]);
}

#[test]
fn mistakes_in_the_settings() {
    let repo = repo("ci-mistakes");
    for (more, why) in [
        ("file = [\"src\"]", "a: unknown setting file"),
        ("files = [\"scr\"]", "files of a: nothing matches scr"),
        ("files = \"src\"", "files of a must be an array of strings"),
        ("with = [\"rustc\"]", "each item in with of a must be an array of strings"),
    ] {
        repo.checks(&[check("a", "right", "src/a.txt", more)]);
        let (code, out) = repo.ultra(&[], &[]);
        assert!(code == 2 && out.contains(why), "{more} -> {out}");
    }
    repo.checks(&["x = 1\n".into()]);
    assert_eq!(repo.ultra(&[], &[]).0, 2);
    repo.checks(&[check("a", "right", "src/a.txt", "")]);
    assert_eq!(repo.ultra(&["--fast"], &[]).0, 2);
}
