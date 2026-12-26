//! 設定の総当たりと、次の手を出す仕組みを、本当に走らせて確かめる

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    let wait = if cfg!(speed = "60") { 60 } else if cfg!(speed = "30") { 30 } else { 5 };
    std::thread::sleep(std::time::Duration::from_millis(wait + args[3].parse::<u64>().unwrap()));
    let end = if cfg!(speed = "wrong") || args[3] == "1" { "!" } else { "" };
    std::fs::write(&args[2], format!("{}{end}", data.len())).unwrap();
}"#;

/// いちばん速い正しい値を見つけ、間違えた値は速くても採らず、最後はその値で作ってある
#[test]
fn sweep() {
    let at = folder("sweep");
    fs::write(at.join("prog.rs"), PROGRAM).unwrap();
    let prog = format!("./prog{}", std::env::consts::EXE_SUFFIX);
    let conf = |speeds: &str| {
        let text = format!(
            "rounds = 5\nbuild = ['rustc', '--cfg', 'speed=\"{{speed}}\"', '-A', 'unexpected_cfgs', '-o', '{prog}', 'prog.rs']\n\
             [[entry]]\nname = \"it\"\ncmd = ['{prog}', '{{in}}', '{{out}}', '{{more}}']\n[[case]]\nname = \"a\"\nin = \"a.bin\"\n\
             [[knob]]\nname = \"speed\"\nvalues = [{speeds}]\n[[knob]]\nname = \"more\"\nvalues = [\"40\", \"0\", \"1\"]\n"
        );
        fs::write(at.join("race.toml"), text).unwrap();
    };
    conf("'60', '30', 'wrong', 'no build'");
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 0 && out.contains("speed=no build: does not build") && out.contains("speed=wrong more=40: disqualified"), "{out}");
    assert!(out.contains("Use speed=30 more=0 (") && out.contains("faster)"), "{out}");
    let left = Command::new(at.join(&prog)).args(["a.bin", "left", "0"]).current_dir(&at).status().unwrap();
    assert!(left.success() && fs::read_to_string(at.join("left")).unwrap() == "10");

    // 使われない設定と、値が 1 つだけの設定は、設定の誤り
    fs::write(at.join("race.toml"), "[[entry]]\nname = \"a\"\ncmd = [\"a\"]\n[[case]]\nname = \"a\"\n[[knob]]\nname = \"x\"\nvalues = [\"1\", \"2\"]\n").unwrap();
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 2 && out.contains("{x} is in no cmd"), "{out}");
    conf("'60'");
    let (code, out) = ultra(&at, &["sweep", "race.toml"]);
    assert!(code == 2 && out.contains("two or more"), "{out}");
}

/// 結果は競走で決まり、証拠なしでは飛ばせない
#[test]
fn next() {
    let at = folder("next");
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    fs::write(at.join("4096.bin"), [7; 4096]).unwrap();
    let mut conf = String::from("rounds = 4\n");
    for (name, kind) in [("slow", "slow"), ("same", "slow"), ("cheats", "cheats"), ("right", "right"), ("fake", "broken"), ("fake-slow", "broken-slow")] {
        conf += &format!("[[entry]]\nname = \"{name}\"\ncmd = ['{}', '{kind}', '{{in}}', '{{out}}']\nbroken = {}\n", entrant.display(), name.starts_with("fake"));
    }
    fs::write(at.join("race.toml"), conf + "[[case]]\nname = \"a\"\nin = \"a.bin\"\n[[case]]\nname = \"4096\"\nin = \"4096.bin\"\ntime = false\n").unwrap();
    let next = |more: &[&str]| ultra(&at, &[&["next", "race.toml"], more].concat());

    // 始めに事実を聞く。根拠のない no は断り、no が必要とする手は、まとめて外れる
    let (code, asked) = next(&["--tried", "same"]);
    assert!(code == 1 && asked.contains("First the facts") && asked.contains("  sorts: "), "{asked}");
    let names: Vec<&str> = asked.lines().filter_map(|l| l.strip_prefix("  ")?.split_once(": ").map(|(name, _)| name)).filter(|n| !n.starts_with('<')).collect();
    let answer = |no: &str| fs::write(at.join("facts.txt"), names.iter().map(|n| if *n == "sorts" { format!("{n}: {no}\n") } else { format!("{n}: yes\n") }).collect::<String>()).unwrap();
    answer("no");
    let (code, out) = next(&["--facts", "facts.txt"]);
    assert!(code == 1 && out.contains("Refused") && out.contains("sorts") && !out.contains("waits"), "{out}");
    answer("no, the input is never reordered");
    let (code, out) = next(&["--facts", "facts.txt"]);
    assert!(code == 0 && out.contains("2 changes ruled out") && out.contains("(41 left"), "{out}");

    let (code, first) = next(&[]);
    assert!(code == 0 && first.contains("(41 left, best so far: slow)") && first == next(&[]).1, "{first}");
    // 空の証拠、使い回した証拠は断る
    fs::write(at.join("empty.txt"), " \n").unwrap();
    let (code, out) = next(&["--none", "empty.txt"]);
    assert!(code == 1 && out.contains("Refused") && next(&[]).1 == first, "{out}");
    fs::write(at.join("proof.txt"), "searched a, b and c: none fits").unwrap();
    let (code, second) = next(&["--none", "proof.txt"]);
    assert!(code == 0 && second.contains(": none") && second.contains("(40 left"), "{second}");
    let (code, out) = next(&["--none", "proof.txt"]);
    assert!(code == 1 && out.contains("the same file already ruled out"), "{out}");

    // うまくいっても効かないなら、飛ばせる。効きうるなら、飛ばせない
    let (code, out) = next(&["--ceiling", "fake"]);
    assert!(code == 0 && out.contains("That is worth trying") && out.contains("(40 left"), "{out}");
    let (code, out) = next(&["--ceiling", "fake-slow"]);
    assert!(code == 0 && out.contains(": capped") && out.contains("(39 left"), "{out}");
    let (code, out) = next(&["--ceiling", "right"]);
    assert!(code == 2 && out.contains("broken = true"), "{out}");

    // 差なしは閉じる。間違いは 1 回だけ直せる。勝てば 1 位が替わり、差なしだった手がもう一度出る
    let (code, out) = next(&["--tried", "same"]);
    assert!(code == 0 && out.contains(": no difference") && out.contains("(38 left, best so far: slow)"), "{out}");
    let (code, out) = next(&["--tried", "cheats"]);
    assert!(code == 1 && out.contains(": wrong (") && out.contains("(38 left"), "{out}");
    let (code, out) = next(&["--tried", "right"]);
    assert!(code == 0 && out.contains("right is the best now") && out.contains("(38 left, best so far: right)"), "{out}");
    let (code, out) = next(&["--tried", "right"]);
    assert!(code == 2 && out.contains("an entry of its own"), "{out}");

    let (_, out) = next(&["--report"]);
    assert!(out.contains("Won: 1") && out.contains("Tried, no gain: 1") && out.contains("Ruled out: 4") && out.contains("Not tried yet: 37"), "{out}");
    // 手元の傾向には、手の名前と結果だけが残る
    let past = fs::read_to_string(at.join("past.tsv")).unwrap();
    assert!(past.lines().count() == 4 && !past.contains("right") && !past.contains("proof"), "{past}");
}
