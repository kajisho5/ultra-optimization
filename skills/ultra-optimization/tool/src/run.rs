//! 候補を 1 回走らせて、答え・時間・最大メモリを測る

use crate::conf::{Entry, Law};
use crate::hash::sha256;
use crate::misuse;
use crate::quiet::{HELD, code};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// 終わり方と、答えのハッシュ。終了コードも答えの一部とみなす
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Done { code: i32, body: [u8; 32] },
    TimeUp,
    /// `{out}` を受け取って 0 で終わったのに、ファイルを作らなかった
    NoFile,
}
impl Answer {
    /// 答えがあるか。なければ、同じ終わり方どうしでも「一致した」とは言えない
    pub fn exists(&self) -> bool {
        matches!(self, Answer::Done { .. })
    }
    pub fn code(&self) -> String {
        match self {
            Answer::Done { code, .. } => code.to_string(),
            Answer::TimeUp => "timeout".into(),
            Answer::NoFile => "no file".into(),
        }
    }
}

/// 詰める側だけの結果
#[derive(Clone, Copy)]
pub struct Packed {
    pub seconds: f64,
    pub memory: Option<f64>,
    /// 詰めたファイルの大きさ
    pub bytes: u64,
}

pub struct Outcome {
    pub answer: Answer,
    /// かかった時間。詰める候補では、詰めて戻すまでの合計
    pub seconds: f64,
    pub pack: Option<Packed>,
    /// MB。測れない OS では None
    pub memory: Option<f64>,
    /// 使った CPU 時間（秒）。測れない OS では None
    pub cpu: Option<f64>,
    /// 標準エラー出力の 1 行目
    pub error: Option<String>,
}

/// 一時フォルダ。使い終わったら消す
pub struct Scratch(PathBuf);
impl Scratch {
    /// メモリの上のディスクがあれば使う。読み書きの速さが、測定に混ざりにくい
    pub fn new() -> Self {
        let shm = Path::new("/dev/shm");
        Self::on(if shm.is_dir() { shm.to_path_buf() } else { std::env::temp_dir() })
    }
    pub fn on(root: PathBuf) -> Self {
        let when = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
        let path = root.join(format!("ultra-{}-{when}", std::process::id()));
        fs::create_dir(&path).unwrap_or_else(|e| misuse(&format!("cannot create a temporary folder: {} ({e})", path.display())));
        Scratch(path)
    }
    pub fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn digest(path: &Path) -> [u8; 32] {
    File::open(path).and_then(sha256).unwrap_or_else(|e| misuse(&format!("cannot read {} ({e})", path.display())))
}

/// 走らせ方
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Way {
    /// 偽なら、キャッシュ用のフォルダを空にしてから走らせる
    pub warm: bool,
    /// `{threads}` に渡す数
    pub threads: usize,
}

/// 起動するファイルの場所。区切りを含む名前は `base` から見た位置、含まない名前は PATH から探す
pub fn program(base: &Path, name: &str) -> PathBuf {
    let path = PathBuf::from(name);
    if name.contains(['/', std::path::MAIN_SEPARATOR]) { std::path::absolute(base.join(&path)).unwrap_or(path) } else { path }
}

/// 1 回走らせる
pub fn run(entry: &Entry, input: Option<&Path>, base: &Path, scratch: &Scratch, timeout: Option<f64>, way: Way) -> Outcome {
    let (out, cache, stdout, stderr) = (scratch.at("out"), scratch.at("cache"), scratch.at("stdout"), scratch.at("stderr"));
    let _ = fs::remove_file(&out);
    if entry.reuses() && !way.warm {
        let _ = fs::remove_dir_all(&cache);
        let _ = fs::create_dir(&cache);
    }
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let input = input.map_or(String::new(), text);
    let (out_text, cache, threads) = (text(&out), text(&cache), way.threads.to_string());
    let file = |path: &Path| File::create(path).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", path.display())));
    // コマンドを 1 つ走らせる。時間切れや、作るはずのファイルがないときの答えも、ここで決める
    let step = |parts: &[String], packed: &Path, makes: Option<(&Path, &str)>| {
        let packed = text(packed);
        let fill = |part: &String| part.replace("{in}", &input).replace("{packed}", &packed).replace("{out}", &out_text).replace("{cache}", &cache).replace("{threads}", &threads);
        let cmd: Vec<String> = parts.iter().map(fill).collect();
        let mut command = Command::new(program(base, &cmd[0]));
        command.args(&cmd[1..]).current_dir(base).env(HELD, "1").stdin(Stdio::null()).stdout(file(&stdout)).stderr(file(&stderr));
        let start = Instant::now();
        let child = command.spawn().unwrap_or_else(|e| misuse(&format!("bad settings: cannot start {} ({e})", entry.name)));
        let end = match timeout {
            Some(limit) => within(child, limit),
            None => Some(memory::wait(child)),
        };
        let seconds = start.elapsed().as_secs_f64();
        let Some((status, (memory, cpu))) = end else {
            return Outcome { answer: Answer::TimeUp, seconds, pack: None, memory: None, cpu: None, error: Some(format!("stopped after {} s", timeout.unwrap_or_default())) };
        };
        let mut error = vec![];
        let _ = File::open(&stderr).and_then(|f| f.take(300).read_to_end(&mut error));
        let error = String::from_utf8_lossy(&error).trim().lines().next().map(String::from);
        if let Some((_, mark)) = makes.filter(|(made, _)| code(status) == 0 && !made.is_file()) {
            return Outcome { answer: Answer::NoFile, seconds, pack: None, memory, cpu, error: Some(format!("ended with 0 but did not write {mark}")) };
        }
        let body = digest(&answered(scratch));
        Outcome { answer: Answer::Done { code: code(status), body }, seconds, pack: None, memory, cpu, error }
    };

    let packed = scratch.at("packed");
    let Some(pack) = &entry.pack else { return step(&entry.cmd, &packed, entry.writes().then_some((&out, "{out}"))) };
    // 空のフォルダの中で詰めさせ、詰めたファイルだけを別の場所へ移す。隣に何かを隠しても、戻すときには残っていない
    let (bag, _) = (scratch.at("bag"), fs::remove_file(&packed));
    let fresh = || fs::remove_dir_all(&bag).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) });
    let trouble = |e: std::io::Error| -> ! { misuse(&format!("cannot use the temporary folder ({e})")) };
    fresh().and_then(|()| fs::create_dir(&bag)).unwrap_or_else(|e| trouble(e));
    let inside = bag.join("packed");
    let first = step(pack, &inside, Some((&inside, "{packed}")));
    // 詰める側が失敗で終わるのが正しい入力もある。そのときは、それが答え
    if !matches!(first.answer, Answer::Done { code: 0, .. }) {
        return first;
    }
    let bytes = fs::metadata(&inside).map(|about| about.len()).unwrap_or_else(|e| trouble(e));
    fs::rename(&inside, &packed).and_then(|()| fresh()).unwrap_or_else(|e| trouble(e));
    let _ = fs::remove_file(&out);
    let then = step(&entry.cmd, &packed, entry.writes().then_some((&out, "{out}")));
    Outcome { seconds: first.seconds + then.seconds, pack: Some(Packed { seconds: first.seconds, memory: first.memory, bytes }), cpu: first.cpu.zip(then.cpu).map(|(a, b)| a + b), ..then }
}

/// ファイルとフォルダの大きさの合計。フォルダは中まで数え、リンクの先は数えない
pub fn weigh(base: &Path, paths: &[String]) -> Result<u64, String> {
    fn one(path: &Path) -> std::io::Result<u64> {
        let about = fs::symlink_metadata(path)?;
        if !about.is_dir() {
            return Ok(about.len());
        }
        fs::read_dir(path)?.map(|item| one(&item?.path())).sum()
    }
    // 名前で指した 1 つ目だけは、リンクの先を量る
    paths.iter().map(|path| fs::canonicalize(base.join(path)).and_then(|at| one(&at)).map_err(|e| format!("cannot weigh {path} ({e})"))).sum()
}

/// 答えの入ったファイル。`{out}` を受け取らない候補と、ファイルを作る前にエラーで終わった候補は、標準出力
pub fn answered(scratch: &Scratch) -> PathBuf {
    let out = scratch.at("out");
    if out.is_file() { out } else { scratch.at("stdout") }
}

/// 直前に走らせた候補の答えが、性質を守っているか。`(守ったか, 最後の行の数字)`。調べるプログラム自身の故障は、設定の誤りとして止める
pub fn obeys(law: &Law, input: Option<&Path>, reference: &Path, base: &Path, scratch: &Scratch, timeout: Option<f64>) -> (bool, Option<f64>) {
    let text = |path: &Path| path.to_string_lossy().into_owned();
    let (input, out, reference) = (input.map_or(String::new(), text), text(&answered(scratch)), text(reference));
    let cmd: Vec<String> = law.cmd.iter().map(|part| part.replace("{in}", &input).replace("{out}", &out).replace("{ref}", &reference)).collect();
    let bad = |what: String| -> ! { misuse(&format!("bad settings: law {}: {what}", law.name)) };
    let (stdout, stderr) = (scratch.at("law-stdout"), scratch.at("law-stderr"));
    let file = |path: &Path| File::create(path).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", path.display())));
    let mut command = Command::new(program(base, &cmd[0]));
    command.args(&cmd[1..]).current_dir(base).env(HELD, "1").stdin(Stdio::null()).stdout(file(&stdout)).stderr(file(&stderr));
    let child = command.spawn().unwrap_or_else(|e| bad(format!("cannot start {} ({e})", cmd[0])));
    let end = match timeout {
        Some(limit) => within(child, limit),
        None => Some(memory::wait(child)),
    };
    let Some((status, _)) = end else { bad(format!("still running after {} s", timeout.unwrap_or_default())) };
    let said = |path: &Path| fs::read(path).map_or(String::new(), |bytes| String::from_utf8_lossy(&bytes).trim().to_string());
    let kept = match code(status) {
        0 => true,
        1 => false,
        other => bad(format!("ended with {other}, but only 0 (kept) and 1 (broken) are answers  {}", said(&stderr).lines().next().unwrap_or_default())),
    };
    let Some(max) = law.max else { return (kept, None) };
    let said = said(&stdout);
    let Some(number) = said.lines().last().and_then(|line| line.trim().parse::<f64>().ok()) else {
        bad("has a max, so its last line of output must be a number".into())
    };
    // 数でないもの（NaN）は、上限より小さいとは言えないので、失格になる
    (kept && number <= max, Some(number))
}

/// `limit` 秒まで待つ。過ぎたら止めて、None を返す
fn within(mut child: Child, limit: f64) -> Option<(ExitStatus, memory::Used)> {
    let end = Instant::now() + Duration::try_from_secs_f64(limit).unwrap_or_default();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some((status, (None, None)));
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// struct rusage の並びを確かめてある OS だけで測る。間違った数字を出すより、「未計測」と出す
#[cfg(all(target_pointer_width = "64", any(target_os = "linux", target_vendor = "apple")))]
pub mod memory {
    use std::ffi::{c_int, c_long};
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Child, ExitStatus};

    /// 最大メモリ（MB）と、CPU 時間（秒）
    pub type Used = (Option<f64>, Option<f64>);
    /// struct rusage。初めの 2 つ（CPU 時間）が long 4 つ分で、その次が最大メモリ。後ろは、OS ごとの違いに備えて広く取る
    type Usage = [c_long; 64];
    const PEAK: usize = 4;

    unsafe extern "C" {
        fn wait4(pid: c_int, status: *mut c_int, options: c_int, usage: *mut Usage) -> c_int;
        fn getrusage(who: c_int, usage: *mut Usage) -> c_int;
    }

    /// Linux は KB、macOS はバイトで返す
    fn mb(usage: &Usage) -> f64 {
        usage[PEAK] as f64 / if cfg!(target_vendor = "apple") { 1024.0 * 1024.0 } else { 1024.0 }
    }

    /// ユーザーとシステムの合計。マイクロ秒は、macOS では 32 ビットで、残りの 32 ビットは詰め物
    fn seconds(usage: &Usage) -> f64 {
        let part = |at: usize| usage[at] as f64 + (usage[at + 1] & 0xffff_ffff) as f64 / 1e6;
        part(0) + part(2)
    }

    /// 終わるまで待ち、そのプロセスだけの最大メモリと CPU 時間も受け取る
    pub fn wait(mut child: Child) -> (ExitStatus, Used) {
        let (mut status, mut usage) = (0, [0; 64]);
        loop {
            // SAFETY: 書き込む先は、どちらもこの関数の変数で、struct rusage より大きい。待つのは、自分が作った子だけ
            let got = unsafe { wait4(child.id() as c_int, &mut status, 0, &mut usage) };
            if got == child.id() as c_int {
                return (ExitStatus::from_raw(status), (Some(mb(&usage)), Some(seconds(&usage))));
            }
            if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
                return (child.wait().unwrap_or(ExitStatus::from_raw(-1)), (None, None));
            }
        }
    }

    /// これ以下のメモリは測れない。子の最大値には、起動した側（このツール）の分が含まれる
    pub fn floor() -> f64 {
        let mut usage = [0; 64];
        // SAFETY: 書き込む先はこの関数の変数で、struct rusage より大きい。0 は「自分」
        if unsafe { getrusage(0, &mut usage) } == 0 { mb(&usage) } else { 0.0 }
    }
}

#[cfg(not(all(target_pointer_width = "64", any(target_os = "linux", target_vendor = "apple"))))]
pub mod memory {
    use std::process::{Child, ExitStatus};

    pub type Used = (Option<f64>, Option<f64>);
    pub fn wait(mut child: Child) -> (ExitStatus, Used) {
        (child.wait().unwrap_or_else(|e| crate::misuse(&format!("cannot wait for the candidate ({e})"))), (None, None))
    }
    pub fn floor() -> f64 {
        0.0
    }
}
