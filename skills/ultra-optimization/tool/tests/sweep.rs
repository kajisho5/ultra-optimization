//! 設定の総当たりと、次の手を出す仕組みを、本当に走らせて確かめる

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// 時間を測る試験どうしが重なると、混んだ計算機では差が見えなくなる。このファイルの試験は 1 つずつ走らせる
static TURN: Mutex<()> = Mutex::new(());
fn alone() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn folder(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    fs::write(at.join("a.bin"), "some input").unwrap();
    at
}
/// `(終了コード, 出力の全部)`
fn ultra(at: &Path, args: &[&str]) -> (i32, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_ultra")).args(args).env("ULTRA_MOVES", at.join("past.tsv")).current_dir(at).output().unwrap();
    (done.status.code().unwrap(), String::from_utf8_lossy(&done.stdout).into_owned() + &String::from_utf8_lossy(&done.stderr))
}

/// 答えを書く前に `wait` ミリ秒待つ。`wait` はビルドの設定、`more` は実行の設定
const PROGRAM: &str = r#"
#[cfg(speed = "no build")]
compile_error!("this value does not build");
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let wait = if cfg!(speed = "slow") { 250 } else if cfg!(speed = "fast") { 50 } else { 5 };
    std::thread::sleep(std::time::Duration::from_millis(wait + args[3].parse::<u64>().unwrap()));
    let end = if cfg!(speed = "wrong") || args[3] == "1" { "!" } else { "" };
    std::fs::write(&args[2], format!("{}{end}", data.len())).unwrap();
}"#;

/// いちばん速い正しい値を見つけ、間違えた値は速くても採らず、最後はその値で作ってある
#[test]
fn sweep() {
    let _turn = alone();
    let at = folder("sweep");
    fs::write(at.join("prog.rs"), PROGRAM).unwrap();
    let prog = format!("./prog{}", std::env::consts::EXE_SUFFIX);
    let conf = |speeds: &str| {
        let text = format!(
            "rounds = 5\nbuild = ['rustc', '--cfg', 'speed=\"{{speed}}\"', '-A', 'unexpected_cfgs', '-o', '{prog}', 'prog.rs']\n\
             [[entry]]\nname = \"it\"\ncmd = ['{prog}', '{{in}}', '{{out}}', '{{more}}']\n[[case]]\nname = \"a\"\nin = \"a.bin\"\n\
             [[knob]]\nname = \"speed\"\nvalues = [{speeds}]\n[[knob]]\nname = \"more\"\nvalues = [\"200\", \"0\", \"1\"]\n"
        );
        fs::write(at.join("race.toml"), text).unwrap();
    };
    conf("'slow', 'fast', 'wrong', 'no build'");
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 0 && out.contains("speed=no build: does not build") && out.contains("speed=wrong more=200: disqualified"), "{out}");
    assert!(out.contains("Use speed=fast more=0 (") && out.contains("faster)"), "{out}");
    let left = Command::new(at.join(&prog)).args(["a.bin", "left", "0"]).current_dir(&at).status().unwrap();
    assert!(left.success() && fs::read_to_string(at.join("left")).unwrap() == "10");

    // 使われない設定と、値が 1 つだけの設定は、設定の誤り
    fs::write(at.join("race.toml"), "[[entry]]\nname = \"a\"\ncmd = [\"a\"]\n[[case]]\nname = \"a\"\n[[knob]]\nname = \"x\"\nvalues = [\"1\", \"2\"]\n").unwrap();
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 2 && out.contains("{x} is in no cmd"), "{out}");
    conf("'slow'");
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 2 && out.contains("two or more"), "{out}");
}

/// 事実を聞き、まとめて渡し、書き忘れを断り、結果は競走で決める
#[test]
fn next() {
    let _turn = alone();
    let at = folder("next");
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    let entrant = entrant.display();
    fs::write(at.join("4096.bin"), [7; 4096]).unwrap();
    fs::create_dir(at.join("src")).unwrap();
    fs::write(at.join("src/main.rs"), "long\nslow and steady\n").unwrap();
    let top = format!("rounds = 4\nsource = ['src']\nbuild = ['{entrant}', 'build', '{{dir}}/src/main.rs']\n[[entry]]\nname = 'it'\ncmd = ['{entrant}', '@{{dir}}/src/main.rs', '{{in}}', '{{out}}']\n");
    let broken = format!("[[entry]]\nname = 'fake'\ncmd = ['{entrant}', 'broken', '{{in}}', '{{out}}']\nbroken = true\n");
    let cases = "[[case]]\nname = \"a\"\nin = \"a.bin\"\n[[case]]\nname = \"4096\"\nin = \"4096.bin\"\ntime = false\n";
    let conf = |more: &str| fs::write(at.join("race.toml"), format!("{top}{more}{broken}{cases}")).unwrap();
    let next = |more: &[&str]| ultra(&at, &[&["next", "race.toml"], more].concat());

    // ビルドで作らないものを走らせる設定は、始める前に断る
    fs::create_dir(at.join("ref")).unwrap();
    fs::write(at.join("ref/kind"), "slow\n").unwrap();
    fs::write(at.join("race.toml"), format!("{top}{broken}{cases}").replace("@{dir}/src/main.rs'", "{dir}/ref/kind'").replace(&format!("cmd = ['{entrant}', '{{dir}}"), &format!("cmd = ['{entrant}', 'slow', '{{dir}}"))).unwrap();
    let (code, out) = next(&[]);
    assert!(code == 2 && out.contains("runs {dir}/ref/kind, but build does not make it") && !at.join("moves/0-check").exists(), "{out}");

    // 先に候補を作ってあれば断る
    conf(&format!("[[entry]]\nname = 'mine'\ncmd = ['{entrant}', 'right', '{{in}}', '{{out}}']\n"));
    let (code, out) = next(&[]);
    assert!(code == 1 && out.contains("candidates already (mine)"), "{out}");
    conf("");
    assert_eq!(next(&["--facts", "facts.txt"]).0, 1);

    // 測れることは聞かない。待ってばかりのプログラムだと分かる
    let (code, asked) = next(&["--judge"]);
    assert!(code == 0 && asked.contains("  long: ") && asked.contains("  sorts: Is anything"), "{asked}");
    if cfg!(all(target_pointer_width = "64", any(target_os = "linux", target_vendor = "apple"))) {
        assert!(asked.contains("  waits: yes, "), "{asked}");
    }
    let names: Vec<&str> = asked.lines().filter(|l| l.ends_with('?')).filter_map(|l| l.trim().split_once(": ")).map(|(name, _)| name).collect();
    let answer = |no: &str| fs::write(at.join("facts.txt"), names.iter().map(|n| format!("{n}: {}\n", if *n == "text" { "yes" } else { no })).collect::<String>()).unwrap();
    answer("no");
    let (code, out) = next(&["--facts", "facts.txt"]);
    assert!(code == 1 && out.contains("Refused") && out.contains("sorts") && !out.contains("  long: "), "{out}");
    answer("no, main.rs shows it");
    let (code, first) = next(&["--facts", "facts.txt"]);
    assert!(code == 0 && first.contains("Round 1, 6 changes") && first == next(&[]).1, "{first}");
    let folders: Vec<&str> = first.lines().filter_map(|l| l.strip_prefix("moves/")).map(|l| l.split_once(": ").unwrap().0).collect();
    assert!(folders.len() == 6 && at.join("moves/1-numbers/src/numbers.rs").is_file() && !at.join("moves/1-library/src/numbers.rs").exists(), "{first}");

    // 書いていないもの、理由のないもの、同じコードは断る
    let write = |folder: &str, file: &str, text: &str| fs::write(at.join("moves").join(folder).join(file), text).unwrap();
    let (code, out) = next(&["--judge"]);
    assert!(code == 1 && out.matches("nothing has changed yet").count() == 6, "{out}");
    let rest: Vec<&str> = folders.iter().copied().filter(|f| *f != "1-numbers").collect();
    write("1-numbers", "src/main.rs", "right\nnumbers in a long row");
    write(rest[0], "src/main.rs", "half\nfaster too, by far");
    write(rest[1], "src/main.rs", "cheats\n");
    write(rest[2], "src/main.rs", "no build\n");
    write(rest[3], "src/main.rs", "cheats\n");
    write(rest[4], "none.txt", "no");
    let (code, out) = next(&["--judge"]);
    assert!(code == 1 && out.contains("the same code as in") && out.contains("none.txt has to say why"), "{out}");
    write(rest[3], "src/main.rs", "long\nanother way to be slow");
    write(rest[4], "none.txt", "the whole program is one word, so nothing is searched: slow and steady");
    let (code, out) = next(&["--judge"]);
    assert!(code == 0 && out.contains("the best now") && out.contains("wrong, does not build") && out.contains("wrong, 4096: wrong answer") && out.contains("does not apply") && out.contains(": no difference"), "{out}");
    let fast = |out: &str| out.lines().find_map(|l| l.trim().split_once(": ").filter(|(_, more)| more.contains("the best now"))).map(|(name, _)| name.to_string()).unwrap();
    let top = fast(&out);
    assert!(["moves/1-numbers".to_string(), format!("moves/{}", rest[0])].contains(&top) && out.contains("faster too") && out.contains(&format!("so far ({top})")), "{out}");
    // 速かったものと、間違えたものが先に戻ってくる。1 位の写しから始まり、使った部品も引き継ぐ
    let second: Vec<&str> = out.lines().filter_map(|l| l.strip_prefix("moves/2-")).map(|l| l.split_once(": ").unwrap().0).collect();
    assert!(second.len() == 6 && out.matches("  before: ").count() == 3 && second.iter().take(3).all(|id| folders.contains(&&*format!("1-{id}"))), "{out}");
    assert_eq!(fs::read(at.join("moves").join(format!("2-{}", second[5])).join("src/main.rs")).unwrap(), fs::read(at.join(&top).join("src/main.rs")).unwrap());

    // 当てはまらないと書くだけでは終わらない
    for id in &second {
        write(&format!("2-{id}"), "none.txt", "it has no loop to change: faster too, by far / numbers in a long row");
    }
    let (code, out) = next(&["--judge"]);
    assert!(code == 0 && out.contains("Round 3, 6 changes"), "{out}");
    // 競わせても勝ちのないまとまりで終わる。ただし、間違えたものの直しと、前に差が出なかったものの再挑戦の後で。--all なら続ける
    let third: Vec<&str> = out.lines().filter_map(|l| l.strip_prefix("moves/3-")).map(|l| l.split_once(": ").unwrap().0).collect();
    for (i, id) in third.iter().enumerate() {
        write(&format!("3-{id}"), "src/main.rs", &if i == 0 { "no build".into() } else { format!("long\n{id}") });
    }
    let (code, out) = next(&["--judge"]);
    assert!(code == 0 && out.contains(": slower") && out.contains("Round 4, 2 changes.") && out.contains(&format!("moves/4{}: ", &rest[3][1..])) && out.contains(&format!("moves/4-{}: ", third[0])), "{out}");
    write(&format!("4-{}", third[0]), "src/main.rs", "long\nnow it builds");
    write(&format!("4{}", &rest[3][1..]), "src/main.rs", "long\nstill slow, for the second time");
    let (code, out) = next(&["--judge"]);
    assert!(code == 3 && out.contains("round 4 brought nothing") && out.contains("--all"), "{out}");
    assert_eq!(next(&[]).0, 3);
    let (_, out) = next(&["--report"]);
    assert!(out.contains("Won: 1") && out.contains("sorts: no, main.rs shows it") && out.contains("Not tried: "), "{out}");
    let (code, out) = next(&["--all"]);
    assert!(code == 0 && out.contains("Round 5, "), "{out}");
    // 手元の傾向には、手の名前と結果だけが残る
    let past = fs::read_to_string(at.join("past.tsv")).unwrap();
    assert!(past.lines().count() == 17 && past.lines().all(|l| l.split('\t').count() == 2) && !past.contains("main"), "{past}");

    // 設定の誤り
    fs::write(at.join("race.toml"), format!("[[entry]]\nname = 'it'\ncmd = ['x']\n{cases}")).unwrap();
    let (code, out) = next(&[]);
    assert!(code == 2 && out.contains("needs source"), "{out}");
}

/// goal = "size" では、遅くなっても、いちばん小さいものを残す。大きさが同じなら速いほう
#[test]
fn sweep_for_size() {
    let _turn = alone();
    let at = folder("sweep-size");
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    for (name, long) in [("app-big", 5000), ("app-mid", 3000), ("app-wrong", 10)] {
        fs::write(at.join(name), vec![0; long]).unwrap();
    }
    fs::write(at.join("a.bin"), vec![7; 4096]).unwrap();
    let text = "rounds = 5\ngoal = 'size'\n[[entry]]\nname = 'it'\ncmd = ['ENTRANT', '{kind}', '{in}', '{out}']\nweigh = ['app-{size}']\n[[entry]]\nname = 'bad'\ncmd = ['ENTRANT', 'broken', '{in}', '{out}']\nbroken = true\n\
                [[case]]\nname = 'a'\nin = 'a.bin'\n[[knob]]\nname = 'size'\nvalues = ['big', 'mid']\n[[knob]]\nname = 'kind'\nvalues = ['half', 'right', 'broken']\n";
    fs::write(at.join("race.toml"), text.replace("ENTRANT", &entrant.display().to_string())).unwrap();
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 0 && out.contains("-> size=mid, 40.0% smaller, ") && out.contains("kind=broken: disqualified") && out.contains("-> kind=right, same size, "), "{out}");
    assert!(out.contains("Use size=mid kind=right (40.0% smaller, ") && out.contains("x the speed)"), "{out}");
    let (code, out) = ultra(&at, &["next", "race.toml"]);
    assert!(code == 2 && out.contains("only hands out changes for speed"), "{out}");
}

/// 行を 2 倍にすると 4 倍かかるプログラムは、組を比べていると分かる
#[test]
fn growth_is_measured() {
    let _turn = alone();
    let at = folder("growth");
    fs::write(at.join("lines.txt"), "x\n".repeat(400)).unwrap();
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    for (kind, seen) in [("square", true), ("linear", false)] {
        fs::write(at.join("kind"), kind).unwrap();
        let _ = fs::remove_file(at.join("race.moves"));
        fs::write(at.join("race.toml"), format!("source = ['kind']\n[[entry]]\nname = 'it'\ncmd = ['{}', '@{{dir}}/kind', '{{in}}', '{{out}}']\n[[case]]\nname = 'a'\nin = 'lines.txt'\n", entrant.display())).unwrap();
        let (code, out) = ultra(&at, &["next", "race.toml"]);
        assert!(code == 0 && out.contains("  pairs: yes, twice the input") == seen && out.contains("  pairs: Is there") != seen, "{out}");
    }
}
