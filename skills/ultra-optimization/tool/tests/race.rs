//! 小さな候補を本当に走らせて、判定が甘くないことを確かめる

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Seen {
    code: i32,
    out: String,
    err: String,
}

/// 試験ごとのフォルダ。長さの違う入力を入れておく
fn folder(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    for long in [0, 100, 4096] {
        fs::write(at.join(format!("{long}.bin")), (0..long).map(|i| (i * 7 % 251) as u8).collect::<Vec<_>>()).unwrap();
    }
    at
}

/// `entries` は候補の種類（先頭が参照実装、! で始まるものは broken = true）、`cases` は入力の長さ
fn race(at: &Path, entries: &[&str], cases: &[usize], more: &[&str]) -> Seen {
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    let mut conf = String::from("rounds = 4\n");
    for entry in entries {
        let kind = entry.trim_start_matches('!');
        conf += &format!("[[entry]]\nname = \"{kind}\"\ncmd = ['{}', '{kind}', '{{in}}', '{{out}}'", entrant.display());
        conf += match kind {
            "keeps" | "trusts-time" | "trusts-file" => ", '{cache}']\n",
            "spreads" | "drops" => ", '{threads}']\n",
            _ => "]\n",
        };
        conf += if entry.starts_with('!') { "broken = true\n" } else { "" };
    }
    for (i, long) in cases.iter().enumerate() {
        // 速さは、最後のケースだけで測る
        conf += &format!("[[case]]\nname = \"{long} bytes\"\nin = \"{long}.bin\"\ntime = {}\n", i + 1 == cases.len());
    }
    fs::write(at.join("race.toml"), conf).unwrap();
    ultra(at, &[&["race", "race.toml"], more].concat())
}
fn ultra(at: &Path, args: &[&str]) -> Seen {
    let done = Command::new(env!("CARGO_BIN_EXE_ultra")).args(args).current_dir(at).output().unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    Seen { code: done.status.code().unwrap(), out: text(done.stdout), err: text(done.stderr) }
}
impl Seen {
    #[track_caller]
    fn says(&self, code: i32, lines: &[&str]) {
        assert_eq!(self.code, code, "{}{}", self.out, self.err);
        for line in lines {
            assert!(self.out.contains(line) || self.err.contains(line), "「{line}」がありません\n{}{}", self.out, self.err);
        }
    }
}

#[test]
fn fair_race() {
    let at = folder("fair");
    let seen = race(&at, &["right", "slow", "!broken"], &[0, 4096, 100], &["--log", "log.jsonl"]);
    seen.says(0, &["right: correct", "slow: correct", "broken: caught, as it should be (4096 bytes: wrong answer)", "Speed (median of 4 rounds, against right", "x slower"]);
    let log = fs::read_to_string(at.join("log.jsonl")).unwrap();
    assert!(log.contains("\"disqualified\": [\"broken\"]") && log.contains("x slower\"}]}\n"), "{log}");

    // 相手を変えると、勝ち負けが入れかわる
    race(&at, &["right", "slow", "!broken"], &[4096, 100], &["--against", "slow", "--only", "right"]).says(0, &["against slow", "x faster"]);
}

/// 間違いが出るケースがなければ、わざと壊した実装を見逃す。それを合格にしない
#[test]
fn a_soft_judge_is_a_failure() {
    let at = folder("soft");
    race(&at, &["right", "!broken"], &[0, 100], &["--check"]).says(1, &["broken: slipped through. Add cases before anything else"]);
    race(&at, &["right"], &[100], &["--check"]).says(0, &["no entry is broken on purpose (broken = true)"]);
}

#[test]
fn wrong_answers_do_not_race() {
    let at = folder("wrong");
    let seen = race(&at, &["right", "broken", "exits", "stdout"], &[0, 100, 4096], &[]);
    seen.says(1, &["broken: disqualified, 1 failure, e.g. 4096 bytes: wrong answer", "exits: disqualified, 1 failure, e.g. 0 bytes: wrong exit code (3)", "stdout: correct"]);
    let (_, speed) = seen.out.split_once("Speed").unwrap();
    assert!(speed.contains("stdout ") && !speed.contains("broken ") && !speed.contains("exits "), "{speed}");
    race(&at, &["right", "hangs"], &[100], &["--check", "--timeout", "0.5"]).says(1, &["wrong exit code (timeout)  stopped after 0.5 s"]);
}

/// 古い結果や壊れた結果を答えるキャッシュは、必ず見つける
#[test]
fn stale_and_damaged_caches() {
    let at = folder("cache");
    let seen = race(&at, &["right", "keeps", "!trusts-time", "!trusts-file"], &[0, 100], &[]);
    seen.says(0, &["keeps: correct", "trusts-time: caught, as it should be (100 bytes: used an old result although byte 0 had changed)", "trusts-file: caught, as it should be (0 bytes: used stored data that was cut short)", "keeps (2nd run)"]);
}

/// スレッドの数を変えると答えが変わる候補は、必ず見つける
#[test]
fn threads() {
    let at = folder("threads");
    let cores = std::thread::available_parallelism().unwrap().get();
    // 100 も 4096 も 2 では割り切れるが、3 では余る
    let seen = race(&at, &["right", "spreads", "!drops"], &[0, 100, 4096], &[]);
    seen.says(0, &["spreads: correct", "drops: caught, as it should be (100 bytes: the answer changed on run 1 with 3 threads)", &format!("spreads ({cores} thread")]);
    assert_eq!(seen.out.contains("spreads (1 thread)"), cores > 1, "{}", seen.out);
}

/// 1 回目は正しくても、走らせるたびに答えが変わる候補は、計測中か --repeat で見つける
#[test]
fn answers_that_change() {
    let at = folder("wavers");
    // 答え合わせで 1 回、捨てる 1 回目で 1 回。7 回目は、計測の 5 往復目
    let seen = race(&at, &["right", "wavers"], &[100], &["--rounds", "6", "--log", "log.jsonl"]);
    seen.says(1, &["wavers: correct", "wavers: disqualified, 100 bytes: the answer of wavers changed in timing round 5"]);
    assert!(fs::read_to_string(at.join("log.jsonl")).unwrap().contains("\"disqualified\": [\"wavers\"]"));
    race(&at, &["right", "wavers-soon"], &[100], &["--check"]).says(0, &["wavers-soon: correct"]);
    race(&at, &["right", "wavers-soon"], &[100], &["--check", "--repeat", "4"]).says(1, &["wavers-soon: disqualified, 1 failure, e.g. 100 bytes: the answer changed on run 3"]);

    // 揺れているのが参照実装なら、そう知らせる
    let at = folder("wavers-first");
    fs::write(at.join("100.wavers"), "xxxxxx").unwrap();
    race(&at, &["wavers", "right"], &[100], &["--check"]).says(1, &["wavers: disqualified, 1 failure, e.g. 100 bytes: the reference answers differently each time"]);
}

#[test]
#[cfg(all(target_pointer_width = "64", any(target_os = "linux", target_vendor = "apple")))]
fn memory_is_measured() {
    let seen = race(&folder("memory"), &["right", "big"], &[100], &[]);
    let mb = |name: &str| -> f64 {
        let line = seen.out.lines().find(|l| l.trim_start().starts_with(name) && l.contains(" MB")).unwrap_or_else(|| panic!("{}", seen.out));
        line.split(" MB").next().unwrap().rsplit(' ').next().unwrap().parse().unwrap()
    };
    assert!((96.0..130.0).contains(&mb("big ")) && mb("right ") < 30.0, "{}", seen.out);
}

#[test]
fn mistakes_in_the_settings() {
    let at = folder("mistakes");
    race(&at, &["!broken", "right"], &[100], &[]).says(2, &["bad settings: the first [[entry]] must be the reference"]);
    race(&at, &["right"], &[100, 5], &[]).says(2, &["bad settings: in of 5 bytes not found: 5.bin"]);
    race(&at, &["right"], &[100], &["--rounds", "3"]).says(2, &["rounds must be 4 or more"]);
    race(&at, &["right"], &[100], &["--against", "v9"]).says(2, &["--against v9: no such entry"]);
    race(&at, &["right"], &[100], &["--fast"]).says(2, &["unknown option: --fast"]);
    ultra(&at, &["race"]).says(2, &["name one race.toml"]);
    fs::write(at.join("race.toml"), "rounds = 4\nrounds = 5\n").unwrap();
    ultra(&at, &["race", "race.toml"]).says(2, &["line 2: rounds is there twice"]);
}

/// 速いのに間違えた候補にだけ、カードを出す。わざと壊した実装、遅い候補、正しい候補には出さない
#[test]
fn red_card() {
    let at = folder("card");
    let card = at.join("red-card.png");
    race(&at, &["slow", "right", "!broken"], &[4096, 100], &["--card", "--rounds", "4"]).says(0, &["no red card"]);
    race(&at, &["right", "exits"], &[0, 100], &["--card"]).says(1, &["no red card"]);
    assert!(!card.exists());
    race(&at, &["slow", "cheats"], &[4096, 100], &["--card"]).says(1, &["red card: ", "wrong in 1 of 2 cases"]);
    assert!(fs::read(&card).unwrap().starts_with(b"\x89PNG"));
    race(&at, &["slow", "cheats"], &[100], &["--card", "--check"]).says(2, &["--card needs timings"]);
}

/// 正解が 1 つに決まらない候補を、性質だけで判定する。`laws` は `(種類, 上限)`
fn lawful(at: &Path, entries: &[&str], laws: &[(&str, &str)], cases: &[usize], more: &[&str]) -> Seen {
    // いったん書いて、頭と終わりに足す
    race(at, entries, cases, &["--help"]);
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    let mut conf = format!("compare = false\n{}", fs::read_to_string(at.join("race.toml")).unwrap());
    for (law, max) in laws {
        let first = if *law == "error" { "{ref}" } else { "{in}" };
        conf += &format!("[[law]]\nname = \"{law}\"\ncmd = ['{}', 'law-{law}', '{first}', '{{out}}']\n{max}\n", entrant.display());
    }
    fs::write(at.join("race.toml"), conf).unwrap();
    ultra(at, &[&["race", "race.toml"], more].concat())
}

#[test]
fn laws_decide_when_answers_may_differ() {
    let at = folder("laws");
    let both = [("total", ""), ("error", "max = 1")];
    // バイトが違っても、性質を守れば競走に残る
    race(&at, &["right", "shifts"], &[100], &["--check"]).says(1, &["shifts: disqualified, 1 failure, e.g. 100 bytes: wrong answer"]);
    let seen = lawful(&at, &["right", "shifts", "stdout", "!broken"], &both, &[0, 4096, 100], &[]);
    seen.says(0, &["shifts: correct", "stdout: correct", "broken: caught, as it should be (4096 bytes: breaks the law \"total\")", "error (at most 1)", "4096 bytes 1, 100 bytes 1", "Speed (median"]);
    // 上限を超えた数字と、何も見つけていない性質を知らせる
    let seen = lawful(&at, &["right", "shifts", "!broken"], &[("total", ""), ("error", "max = 0.5"), ("useless", "")], &[4096], &["--check"]);
    seen.says(1, &["shifts: disqualified, 1 failure, e.g. 4096 bytes: breaks the law \"error\" (1 > 0.5)", "the law \"useless\" caught no broken entry"]);
    // 数でないものは、上限より小さいとは言えない
    lawful(&at, &["right", "nan", "!broken"], &both, &[4096], &["--check"]).says(1, &["nan: disqualified, 2 failures"]);
    // 終わり方が違えば、性質を調べるまでもなく失格
    lawful(&at, &["right", "exits", "!broken"], &both, &[0, 4096], &["--check"]).says(1, &["exits: disqualified, 1 failure, e.g. 0 bytes: wrong exit code (3)"]);
    // 参照実装も守らなければならない
    lawful(&at, &["broken", "right", "!cheats"], &both, &[4096], &["--check"]).says(1, &["broken: disqualified, 1 failure, e.g. 4096 bytes: breaks the law \"total\""]);
    // キャッシュ、スレッド、計測中に変わる答えも、今までと同じ厳しさで見る
    let seen = lawful(&at, &["right", "keeps", "spreads", "!trusts-time", "!trusts-file", "!drops"], &both, &[0, 100], &["--check"]);
    seen.says(0, &["keeps: correct", "spreads: correct", "used an old result although byte 0 had changed", "used stored data that was", "drops: caught"]);
    lawful(&at, &["right", "wavers", "!broken"], &both, &[4096, 100], &["--rounds", "6"]).says(1, &["changed in timing round"]);
}

/// 性質の側の間違いを、候補の失格と取り違えない
#[test]
fn mistakes_in_the_laws() {
    let at = folder("law-mistakes");
    lawful(&at, &["right", "!broken"], &[], &[100], &[]).says(2, &["compare = false needs at least one [[law]]"]);
    lawful(&at, &["right", "stdout"], &[("total", "")], &[100], &[]).says(2, &["compare = false needs an entry that is broken on purpose"]);
    lawful(&at, &["right", "!broken"], &[("crashes", "")], &[100], &[]).says(2, &["law crashes: ended with 3, but only 0 (kept) and 1 (broken) are answers"]);
    lawful(&at, &["right", "!broken"], &[("silent", "max = 1")], &[100], &[]).says(2, &["law silent: has a max, so its last line of output must be a number"]);
    lawful(&at, &["right", "!broken"], &[("total", "max = 'a'")], &[100], &[]).says(2, &["max must be a number"]);
}
