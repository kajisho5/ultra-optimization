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
        conf += &format!("[[case]]\nname = \"{long} バイト\"\nin = \"{long}.bin\"\ntime = {}\n", i + 1 == cases.len());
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
    seen.says(0, &["right: 正しい", "slow: 正しい", "broken: わざと壊した実装を見つけた（4096 バイト: 答えが違う）", "速さ（4 往復の中央値、相手は right", " 倍 遅い"]);
    let log = fs::read_to_string(at.join("log.jsonl")).unwrap();
    assert!(log.contains("\"disqualified\": [\"broken\"]") && log.contains("倍 遅い\"}]}\n"), "{log}");

    // 相手を変えると、勝ち負けが入れかわる
    race(&at, &["right", "slow", "!broken"], &[4096, 100], &["--against", "slow", "--only", "right"]).says(0, &["相手は slow", " 倍 速い"]);
}

/// 間違いが出るケースがなければ、わざと壊した実装を見逃す。それを合格にしない
#[test]
fn a_soft_judge_is_a_failure() {
    let at = folder("soft");
    race(&at, &["right", "!broken"], &[0, 100], &["--check"]).says(1, &["broken: 見逃した。ケースが足りないので、先に足す"]);
    race(&at, &["right"], &[100], &["--check"]).says(0, &["わざと壊した実装（broken = true）がないので"]);
}

#[test]
fn wrong_answers_do_not_race() {
    let at = folder("wrong");
    let seen = race(&at, &["right", "broken", "exits", "stdout"], &[0, 100, 4096], &[]);
    seen.says(1, &["broken: 失格 1 ケース  例 4096 バイト: 答えが違う", "exits: 失格 1 ケース  例 0 バイト: 終わり方が違う（3）", "stdout: 正しい"]);
    let (_, speed) = seen.out.split_once("速さ").unwrap();
    assert!(speed.contains("stdout ") && !speed.contains("broken ") && !speed.contains("exits "), "{speed}");
    race(&at, &["right", "hangs"], &[100], &["--check", "--timeout", "0.5"]).says(1, &["終わり方が違う（時間切れ）  0.5 秒で打ち切り"]);
}

/// 古い結果や壊れた結果を答えるキャッシュは、必ず見つける
#[test]
fn stale_and_damaged_caches() {
    let at = folder("cache");
    let seen = race(&at, &["right", "keeps", "!trusts-time", "!trusts-file"], &[0, 100], &[]);
    seen.says(0, &["keeps: 正しい", "trusts-time: わざと壊した実装を見つけた（100 バイト: 0 バイト目を変えたのに、古い結果を使った）", "trusts-file: わざと壊した実装を見つけた（0 バイト: 保存データが切れたのに、そのまま使った）", "keeps（2回目）"]);
}

/// スレッドの数を変えると答えが変わる候補は、必ず見つける
#[test]
fn threads() {
    let at = folder("threads");
    let cores = std::thread::available_parallelism().unwrap().get();
    // 100 も 4096 も 2 では割り切れるが、3 では余る
    let seen = race(&at, &["right", "spreads", "!drops"], &[0, 100, 4096], &[]);
    seen.says(0, &["spreads: 正しい", "drops: わざと壊した実装を見つけた（100 バイト: 3 スレッドの 1 回目で答えが変わった）", &format!("spreads（{cores} スレッド）")]);
    assert_eq!(seen.out.contains("spreads（1 スレッド）"), cores > 1, "{}", seen.out);
}

/// 1 回目は正しくても、走らせるたびに答えが変わる候補は、計測中か --repeat で見つける
#[test]
fn answers_that_change() {
    let at = folder("wavers");
    // 答え合わせで 1 回、捨てる 1 回目で 1 回。7 回目は、計測の 5 往復目
    let seen = race(&at, &["right", "wavers"], &[100], &["--rounds", "6", "--log", "log.jsonl"]);
    seen.says(1, &["wavers: 正しい", "wavers: 失格  100 バイト: 計測の 5 往復目で、wavers の答えが変わった"]);
    assert!(fs::read_to_string(at.join("log.jsonl")).unwrap().contains("\"disqualified\": [\"wavers\"]"));
    race(&at, &["right", "wavers-soon"], &[100], &["--check"]).says(0, &["wavers-soon: 正しい"]);
    race(&at, &["right", "wavers-soon"], &[100], &["--check", "--repeat", "4"]).says(1, &["wavers-soon: 失格 1 ケース  例 100 バイト: 3 回目で答えが変わった"]);

    // 揺れているのが参照実装なら、そう知らせる
    let at = folder("wavers-first");
    fs::write(at.join("100.wavers"), "xxxxxx").unwrap();
    race(&at, &["wavers", "right"], &[100], &["--check"]).says(1, &["wavers: 失格 1 ケース  例 100 バイト: 参照実装の答えが、走らせるたびに変わる"]);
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
    race(&at, &["!broken", "right"], &[100], &[]).says(2, &["設定の誤り: 先頭の [[entry]] は参照実装にしてください"]);
    race(&at, &["right"], &[100, 5], &[]).says(2, &["設定の誤り: 5 バイト の in が見つかりません: 5.bin"]);
    race(&at, &["right"], &[100], &["--rounds", "3"]).says(2, &["rounds は 4 以上"]);
    race(&at, &["right"], &[100], &["--against", "v9"]).says(2, &["--against v9 という候補はありません"]);
    race(&at, &["right"], &[100], &["--fast"]).says(2, &["知らない指定です: --fast"]);
    ultra(&at, &["race"]).says(2, &["race.toml を 1 つだけ"]);
    fs::write(at.join("race.toml"), "rounds = 4\nrounds = 5\n").unwrap();
    ultra(&at, &["race", "race.toml"]).says(2, &["2 行目: rounds が 2 回書いてあります"]);
}
