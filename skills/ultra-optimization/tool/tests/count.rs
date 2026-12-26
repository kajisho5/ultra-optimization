//! 本当にコンパイルして、同じ仕事だけを数えることと、元のコマンドを変えないことを確かめる

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn folder(name: &str) -> PathBuf {
    let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&at);
    fs::create_dir_all(&at).unwrap();
    at
}
fn write(at: &Path, name: &str, text: &str) {
    fs::create_dir_all(at.join(name).parent().unwrap()).unwrap();
    fs::write(at.join(name), text).unwrap();
}
/// `args` を数えながら走らせる。外の cargo の設定は持ち込まない
fn count(at: &Path, args: &[&str]) -> (Output, String) {
    let mut ultra = Command::new(env!("CARGO_BIN_EXE_ultra"));
    ultra.arg("count").args(args).current_dir(at);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("CARGO") && name != "CARGO_HOME" || name == "RUSTC_WRAPPER" {
            ultra.env_remove(name);
        }
    }
    let done = ultra.output().unwrap();
    let report = String::from_utf8_lossy(&done.stderr).into_owned();
    (done, report)
}

/// 1 つの部品を使う、別々のプロジェクト。部品は 2 回作られ、本体は 1 回ずつ
#[test]
fn a_part_that_is_built_twice() {
    let at = folder("count-cargo");
    let project = |name: &str, more: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n{more}");
    write(&at, "part/Cargo.toml", &project("part", ""));
    write(&at, "part/src/lib.rs", "pub fn part() -> u32 { 7 }");
    for name in ["one", "two"] {
        write(&at, &format!("{name}/Cargo.toml"), &project(name, "[dependencies]\npart = { path = \"../part\" }"));
        write(&at, &format!("{name}/src/main.rs"), "fn main() { println!(\"{}\", part::part()) }");
        write(&at, &format!("both/tests/{name}.rs"), &format!("#[test] fn build() {{ assert!(std::process::Command::new(\"cargo\").args([\"build\", \"--target-dir\", \"target\"]).current_dir(\"../{name}\").status().unwrap().success()) }}"));
    }
    write(&at, "both/Cargo.toml", &project("both", ""));
    write(&at, "both/src/lib.rs", "");
    // 試験の中から呼ばれた cargo の、そのまた中の rustc まで数える
    let test = ["--", "cargo", "test", "--manifest-path", "both/Cargo.toml"];
    let (done, report) = count(&at, &test);
    assert!(done.status.success(), "{report}");
    let line = report.lines().find(|l| l.contains("rustc part ")).unwrap_or_else(|| panic!("{report}"));
    assert!(line.contains("  2 runs") && line.contains("1 could be saved"), "{report}");
    assert!(!report.contains("rustc one") && !report.contains("rustc two") && report.contains("in 1 repeat"), "{report}");

    // 数えたことで、作り直しが起きない
    let plain = Command::new("cargo").args(["build", "--target-dir", "target", "-v"]).current_dir(at.join("one")).output().unwrap();
    let said = String::from_utf8_lossy(&plain.stderr);
    assert!(said.contains("Fresh part") && !said.contains("Compiling"), "{said}");
    let (_, report) = count(&at, &["--", "cargo", "build", "--target-dir", "one/target", "--manifest-path", "one/Cargo.toml"]);
    assert!(report.contains("nothing was compiled through PATH"), "{report}");
}

/// 出力先だけが違えば同じ仕事。中身・設定・読み込むファイルが違えば、別の仕事
#[test]
fn what_counts_as_the_same_work() {
    let at = folder("count-same");
    write(&at, "code/main.rs", r#"
use std::{fs, process::Command};
fn build(to: &str, more: &[&str]) {
    let done = Command::new("rustc").args(["--crate-name", "x", "--crate-type", "lib", "--emit=metadata", "x/lib.rs", "--out-dir", to]).args(more).status().unwrap();
    assert!(done.success());
}
fn main() {
    let which = std::env::args().nth(1).unwrap();
    fs::create_dir_all("x").unwrap();
    fs::write("x/lib.rs", "mod inner;").unwrap();
    fs::write("x/inner.rs", "").unwrap();
    build("a", &["-C", "metadata=1"]);
    match which.as_str() {
        "place" => build("b", &["-C", "metadata=2"]),
        "flag" => build("b", &["-C", "opt-level=1"]),
        // 引数に出てこないファイルが変わった
        "inner" => { fs::write("x/inner.rs", "pub fn f() {}").unwrap(); build("b", &[]) }
        _ => panic!(),
    }
    Command::new("rustc").arg("--version").status().unwrap();
}"#);
    let run = format!("run{}", std::env::consts::EXE_SUFFIX);
    assert!(Command::new("rustc").args(["code/main.rs", "-o", &run]).current_dir(&at).status().unwrap().success());
    let run = at.join(run);
    let run = run.to_str().unwrap();
    for (which, twice) in [("place", true), ("flag", false), ("inner", false)] {
        let (done, report) = count(&at, &["--", run, which]);
        assert!(done.status.success() && report.contains("ultra count: 2 compilations"), "{which}: {report}");
        assert_eq!((report.contains("2 runs"), report.contains("none of them ran twice")), (twice, !twice), "{which}: {report}");
    }
}

/// 出力も終了コードも、そのまま返す
#[test]
fn the_command_stays_the_same() {
    let at = folder("count-plain");
    write(&at, "bad.rs", "fn main() { 1 + }");
    let (done, _) = count(&at, &["--", "rustc", "--version"]);
    let plain = Command::new("rustc").arg("--version").output().unwrap();
    assert_eq!((done.status.code(), &done.stdout), (Some(0), &plain.stdout));
    let (done, report) = count(&at, &["--", "rustc", "bad.rs"]);
    assert!(done.status.code() == Some(1) && report.contains("error: ") && report.contains("ultra count: 1 compilation,"), "{report}");
    for (args, says) in [(&["cargo"][..], "write the command after --"), (&["--"], "write the command after --"), (&["--tool", "a/b", "--", "x"], "needs a name, not a path"), (&["--", "no-such-program"], "cannot start no-such-program")] {
        let (done, report) = count(&at, args);
        assert!(done.status.code() == Some(2) && report.contains(says), "{args:?}: {report}");
    }
}

/// 自分で足したコマンドも数える。その中で呼ばれたものは、二重に数えない
#[test]
#[cfg(unix)]
fn other_programs() {
    use std::os::unix::fs::PermissionsExt;
    let at = folder("count-tool");
    write(&at, "bin/draw", "#!/bin/sh\nrustc --crate-type lib --emit=metadata -o m.rmeta \"$1\"\nkill -9 $$\n");
    write(&at, "a.rs", "");
    fs::set_permissions(at.join("bin/draw"), fs::Permissions::from_mode(0o755)).unwrap();
    let line = format!("PATH=\"$PATH:{}\"; draw a.rs; echo $?; draw a.rs; exit 5", at.join("bin").display());
    // PATH に足す前なので、まだ見つからない
    let (_, report) = count(&at, &["--tool", "draw", "--", "sh", "-c", &line]);
    assert!(report.contains("rustc a.rs"), "{report}");
    let path = format!("{}:{}", at.join("bin").display(), std::env::var("PATH").unwrap());
    let done = Command::new(env!("CARGO_BIN_EXE_ultra")).args(["count", "--tool=draw", "--", "sh", "-c", "draw a.rs; echo $?; draw a.rs; exit 5"]).env("PATH", path).current_dir(&at).output().unwrap();
    let report = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.code() == Some(5) && done.stdout == b"137\n" && report.contains("2 runs") && report.contains("draw a.rs") && !report.contains("rustc a.rs"), "{report}");
}

/// 同じ名前の偽物が前に置かれて、中継役を呼び返しても、終わらなくなったりしない
#[test]
#[cfg(unix)]
fn no_endless_calls() {
    use std::os::unix::fs::PermissionsExt;
    let at = folder("count-loop");
    write(&at, "a.rs", "");
    // 1 つ目は、ビルドの途中で前に足した偽物が、元の rustc を場所で呼ぶ。2 つ目は、本物のほうが、PATH で自分の次を探す（ccache と同じ）
    write(&at, "late/rustc", "#!/bin/sh\necho late >> calls\n[ $(wc -l < calls) -lt 9 ] && exec \"$REAL\" \"$@\"\n");
    write(&at, "first/rustc", &format!("#!/bin/sh\necho first >> calls\n[ $(wc -l < calls) -lt 9 ] || exit 1\nPATH=$(echo \"$PATH\" | tr : '\\n' | grep -v '{}' | paste -sd : -)\nexec rustc \"$@\"\n", at.join("first").display()));
    for name in ["late/rustc", "first/rustc"] {
        fs::set_permissions(at.join(name), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let build = "--crate-type lib --emit=metadata -o m.rmeta a.rs";
    let (done, report) = count(&at, &["--", "sh", "-c", &format!("REAL=$(command -v rustc) PATH=\"{}:$PATH\" exec rustc {build}", at.join("late").display())]);
    assert!(done.status.success() && report.contains("1 compilation,") && fs::read_to_string(at.join("calls")).unwrap() == "late\n", "{report}");

    fs::remove_file(at.join("calls")).unwrap();
    let path = format!("{}:{}", at.join("first").display(), std::env::var("PATH").unwrap());
    let done = Command::new(env!("CARGO_BIN_EXE_ultra")).args(["count", "--", "sh", "-c", &format!("rustc {build}")]).env("PATH", path).current_dir(&at).output().unwrap();
    let report = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success() && report.contains("1 compilation,") && fs::read_to_string(at.join("calls")).unwrap() == "first\n", "{report}");
}

/// ultra count の中の ultra count は、本物の rustc を呼ぶ
#[test]
fn a_count_inside_a_count() {
    let at = folder("count-inside");
    write(&at, "a.rs", "");
    let ultra = env!("CARGO_BIN_EXE_ultra");
    let (done, report) = count(&at, &["--", ultra, "count", "--", "rustc", "--crate-type", "lib", "--emit=metadata", "-o", "m.rmeta", "a.rs"]);
    assert!(done.status.success() && report.contains("1 compilation,") && at.join("m.rmeta").is_file(), "{report}");
}

/// 写しを別のフォルダで作っただけなら、引数に自分の場所が入っていても同じ仕事。よその場所を指すなら別の仕事
#[test]
fn copies_in_other_folders() {
    let at = folder("count-copies");
    for copy in ["copy1", "copy10", "copy2", "copy3"] {
        write(&at, &format!("{copy}/a.rs"), "pub fn a() {}");
    }
    write(&at, "main.rs", r#"
fn main() {
    let at = std::env::current_dir().unwrap();
    // copy3 だけは、自分ではなく copy10 の場所を指す
    for (copy, names) in [("copy1", "copy1"), ("copy10", "copy10"), ("copy2", "copy2"), ("copy3", "copy10")] {
        let map = format!("--remap-path-prefix={}=.", at.join(names).display());
        let done = std::process::Command::new("rustc").args(["--crate-name", "a", "--crate-type", "lib", "--emit=metadata", "-o", "a.rmeta", &map, "a.rs"]).current_dir(at.join(copy)).status();
        assert!(done.unwrap().success());
    }
}"#);
    let run = at.join(format!("run{}", std::env::consts::EXE_SUFFIX));
    assert!(Command::new("rustc").arg("-o").arg(&run).arg(at.join("main.rs")).status().unwrap().success());
    let (done, report) = count(&at, &["--", run.to_str().unwrap()]);
    assert!(done.status.success() && report.contains("4 compilations") && report.contains("  3 runs") && report.contains("in 2 repeats"), "{report}");
}
