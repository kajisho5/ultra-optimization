//! 計測と、ほかの仕事が重ならないことを確かめる

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// ロックのファイルを、試験ごとの一時フォルダに置く
fn ultra(at: &Path) -> Command {
    let mut ultra = Command::new(env!("CARGO_BIN_EXE_ultra"));
    ultra.current_dir(at).envs(["TMPDIR", "TMP", "TEMP"].map(|name| (name, at))).env_remove("ULTRA_HELD").stdout(Stdio::piped()).stderr(Stdio::piped());
    ultra
}
fn folder(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    let entrant = Path::new(env!("CARGO_BIN_EXE_ultra")).with_file_name("examples").join(format!("entrant{}", std::env::consts::EXE_SUFFIX));
    fs::write(at.join("a.bin"), "abc").unwrap();
    let entry = |name: &str| format!("[[entry]]\nname = \"{name}\"\ncmd = ['{}', '{name}', '{{in}}', '{}']\n", entrant.display(), if name == "stdout" { "-" } else { "{out}" });
    fs::write(at.join("race.toml"), format!("rounds = 4\n{}{}[[case]]\nname = \"a\"\nin = \"a.bin\"\n", entry("right"), entry("stdout"))).unwrap();
    at
}
const SOON: Duration = Duration::from_millis(400);

/// ほかの仕事が走っている間、答え合わせは進むが、計測は始まらない
#[test]
fn a_race_waits_for_other_work() {
    let at = folder("quiet-race");
    let busy = File::create(at.join("ultra-busy.lock")).unwrap();
    busy.lock_shared().unwrap();
    assert!(ultra(&at).args(["race", "race.toml", "--check"]).output().unwrap().status.success());

    let mut race = ultra(&at).args(["race", "race.toml"]).spawn().unwrap();
    std::thread::sleep(SOON * 3);
    assert!(race.try_wait().unwrap().is_none(), "待たずに測った");
    busy.unlock().unwrap();
    let done = race.wait_with_output().unwrap();
    let (out, err) = (String::from_utf8(done.stdout).unwrap(), String::from_utf8(done.stderr).unwrap());
    assert!(done.status.success() && out.contains("Speed (median of 4 rounds") && err.contains("waiting for another timing or job to finish"), "{out}{err}");
}

/// 計測が待っている間は、新しい仕事を始めさせない。仕事が途切れずに来ても、計測の番が回ってくる
#[test]
fn new_work_waits_for_a_waiting_race() {
    let at = folder("quiet-turn");
    let (turn, busy) = (File::create(at.join("ultra-turn.lock")).unwrap(), File::create(at.join("ultra-busy.lock")).unwrap());
    // 計測の番を待っている人の代わり
    turn.lock().unwrap();
    busy.lock_shared().unwrap();
    let mut work = ultra(&at).args(["busy", "--", env!("CARGO_BIN_EXE_ultra"), "--version"]).spawn().unwrap();
    std::thread::sleep(SOON);
    assert!(work.try_wait().unwrap().is_none(), "割り込んだ");
    turn.unlock().unwrap();
    let done = work.wait_with_output().unwrap();
    assert!(done.status.success() && String::from_utf8(done.stdout).unwrap().starts_with("ultra "));
}

/// 中のコマンドの終了コードを返す。中で走る ultra は、外の ultra を待って止まったりしない
#[test]
fn busy_runs_the_command() {
    let at = folder("quiet-busy");
    let start = Instant::now();
    let me = env!("CARGO_BIN_EXE_ultra");
    let done = ultra(&at).args(["busy", "--", me, "race", "race.toml"]).output().unwrap();
    assert!(done.status.success() && String::from_utf8_lossy(&done.stderr).contains("other work may overlap"), "{done:?}");
    assert_eq!(ultra(&at).args(["busy", me, "race"]).output().unwrap().status.code(), Some(2));
    assert_eq!(ultra(&at).args(["busy", "--"]).output().unwrap().status.code(), Some(2));
    assert!(start.elapsed() < Duration::from_secs(60));
}
