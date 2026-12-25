//! 同じ仕事をする実行ファイルを競わせ、正しさ → 速さ → メモリの順に判定する

use crate::conf::{self, Case, Conf, Entry};
use crate::judge::{judge, median};
use crate::run::{Answer, Outcome, Scratch, digest, memory, run};
use crate::{flag, misuse, no_more_options, number, option, say};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const HELP: &str = r#"同じ仕事をする実行ファイルを競わせ、正しさ → 速さ → メモリの順に判定する。

使い方:
  ultra race race.toml                 正しさを調べ、全候補を交互に走らせて判定する
  ultra race race.toml --check         正しさだけ調べる（速さは測らない）
  ultra race race.toml --against v2    v2 を相手に勝ち負けを決める（省略時は先頭の候補）
  ultra race race.toml --against v2 --only v3   v2 と v3 だけを競わせる（途中の確認はこれで足りる）
  ultra race race.toml --log race.jsonl  結果を 1 行ずつ書き足す
  ほかに --rounds 回数、--timeout 秒（正しさを調べるときの、1 回の上限）

race.toml:
  rounds = 11            # 往復の回数（省略時 11）
  min_gain = 1.03        # これ未満の差は「差なし」（省略時 1.03）

  [[entry]]              # 先頭が参照実装。遅くてよいので、仕様どおりの素直な実装を置く
  name = "reference"
  cmd = ["./reference", "{in}", "{out}"]

  [[entry]]
  name = "v2"
  cmd = ["./v2", "{in}", "{out}"]

  [[entry]]              # わざと壊した実装。見逃したら、判定が甘い
  name = "broken"
  cmd = ["./broken", "{in}", "{out}"]
  broken = true

  [[case]]
  name = "空のファイル"
  in = "cases/empty.bin"
  time = false           # 正しさだけに使う（省略時 true）
  want = "cases/empty.want"   # 任意。参照実装とは出どころの違う正解

キャッシュを使う候補は、cmd に {cache} を書く。空のフォルダを渡し、次の 5 つで正しく答えるか調べる。
  1 回目 / 同じ入力の 2 回目 / 大きさと更新時刻を変えずに中身だけ変えた入力 /
  保存データが途中で切れていたとき / 保存データの中身が壊れていたとき
速さは「初回」と「2 回目」に分けて出す。

{out} を使わない候補は、標準出力を答えとして比べる。終了コードも答えの一部とみなす。
パスは race.toml のあるフォルダから見た位置。

終了コード: 0 全部正しい / 1 間違えた候補がある、または判定が甘い / 2 設定の誤り"#;

fn wrong_setting(message: &str) -> ! {
    misuse(&format!("設定の誤り: {message}"))
}

struct Judge {
    conf: Conf,
    scratch: Scratch,
    timeout: Option<f64>,
}

impl Judge {
    fn run(&self, entry: &Entry, input: Option<&Path>, timeout: Option<f64>, warm: bool) -> Outcome {
        run(entry, input, &self.conf.base, &self.scratch, timeout, warm)
    }

    /// キャッシュを使う候補が、古い結果や壊れた結果を答えないか調べる。
    ///
    /// `(おかしな点, 入力を変えたとき参照実装の答えも変わったか)` を返す。参照実装の答えが変わらないケースでは、
    /// 古い結果を答えても見分けがつかない。
    fn honest(&self, entry: &Entry, case: &Case, input: &Path) -> std::io::Result<(Vec<String>, bool)> {
        let suffix = input.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));
        let source = self.scratch.at(&format!("in{suffix}"));
        fs::copy(input, &source)?;
        writable(&source)?;
        let (mut bad, mut first, mut differs) = (vec![], None, false);
        let mut same = |what: &str, warm: bool| {
            let want = self.run(&self.conf.entries[0], Some(&source), self.timeout, true).answer;
            let got = self.run(entry, Some(&source), self.timeout, warm);
            differs |= *first.get_or_insert(want) != want;
            if got.answer != want {
                bad.push(format!("{}: {what}{}", case.name, tail(&got)));
            }
        };
        same("1回目の答えが違う", false);
        same("2回目の答えが違う", true);
        for (how, spoil) in [("切れた", cut as Spoil), ("壊れた", flip_middle)] {
            if each_file(&self.scratch.at("cache"), spoil)? > 0 {
                same(&format!("保存データが{how}のに、そのまま使った"), true);
            }
            self.run(entry, Some(&source), self.timeout, false);
        }
        let before = fs::metadata(&source)?;
        let times = FileTimes::new().set_accessed(before.accessed()?).set_modified(before.modified()?);
        let long = before.len();
        let mut spots = if long == 0 { vec![] } else { vec![0, long / 2, long - 1] };
        spots.dedup();
        for at in spots {
            for changed in [true, false] {
                // 変えて調べ、元に戻す
                flip(&source, at)?;
                OpenOptions::new().write(true).open(&source)?.set_times(times)?;
                if changed {
                    same(&format!("{at} バイト目を変えたのに、古い結果を使った"), true);
                }
            }
        }
        Ok((bad, differs))
    }

    /// 全候補に全部のケースを解かせる。
    ///
    /// `(候補ごとの間違い, 速さを測らない小さなケースでかかった最短の秒)` を返す。後ろの値は、起動などの固定の時間の目安に使う。
    fn check(&self) -> (Vec<Vec<String>>, Vec<Option<f64>>) {
        let entries = &self.conf.entries;
        let mut wrong = vec![vec![]; entries.len()];
        let mut fixed: Vec<Option<f64>> = vec![None; entries.len()];
        let mut told = vec![false; entries.len()];
        for case in &self.conf.cases {
            let input = case.input.as_deref();
            let mut keep = |i: usize, seconds: f64| {
                if !case.time {
                    fixed[i] = Some(fixed[i].map_or(seconds, |old: f64| old.min(seconds)));
                }
            };
            let twin = self.run(&entries[0], input, self.timeout, false);
            keep(0, twin.seconds);
            if let Some(want) = &case.want
                && twin.answer != (Answer::Done { code: 0, body: digest(want) })
            {
                wrong[0].push(format!("{}: 別の出どころの正解と違う", case.name));
            }
            for (i, entry) in entries.iter().enumerate().skip(1) {
                let got = self.run(entry, input, self.timeout, false);
                keep(i, got.seconds);
                if got.answer != twin.answer {
                    let (code, right) = (got.answer.code(), twin.answer.code());
                    let why = if code == right { "答えが違う".into() } else { format!("終わり方が違う（{code}）") };
                    wrong[i].push(format!("{}: {why}{}", case.name, tail(&got)));
                } else if let Some(input) = input.filter(|_| entry.reuses()) {
                    let (bad, differs) = self.honest(entry, case, input).unwrap_or_else(|e| misuse(&format!("一時フォルダを使えません（{e}）")));
                    wrong[i].extend(bad);
                    told[i] |= differs;
                }
            }
        }
        for (i, entry) in entries.iter().enumerate().skip(1) {
            if entry.reuses() && !told[i] && wrong[i].is_empty() {
                wrong[i].push("入力を変えると参照実装の答えも変わるケースがなく、古い結果かどうか見分けられない".into());
            }
        }
        (wrong, fixed)
    }
}

fn tail(got: &Outcome) -> String {
    got.error.as_ref().map_or(String::new(), |error| format!("  {error}"))
}

type Spoil = fn(&Path, u64) -> std::io::Result<()>;

/// `at` バイト目を 1 ビットだけ変える。もう一度呼ぶと元に戻る
fn flip(path: &Path, at: u64) -> std::io::Result<()> {
    let mut file = File::options().read(true).write(true).open(path)?;
    let mut byte = [0];
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(&mut byte)?;
    file.seek(SeekFrom::Start(at))?;
    file.write_all(&[byte[0] ^ 1])
}
fn flip_middle(path: &Path, long: u64) -> std::io::Result<()> {
    flip(path, long / 2)
}
fn cut(path: &Path, long: u64) -> std::io::Result<()> {
    OpenOptions::new().write(true).open(path)?.set_len(long / 2)
}
#[allow(clippy::permissions_set_readonly_false)] // 自分だけが使う一時フォルダの中
fn writable(path: &Path) -> std::io::Result<()> {
    let mut may = fs::metadata(path)?.permissions();
    #[cfg(unix)]
    std::os::unix::fs::PermissionsExt::set_mode(&mut may, 0o600);
    #[cfg(not(unix))]
    may.set_readonly(false);
    fs::set_permissions(path, may)
}

/// フォルダの中の、空でないファイル全部に `spoil` をかける。かけた数を返す
fn each_file(folder: &Path, spoil: Spoil) -> std::io::Result<usize> {
    let mut count = 0;
    for item in fs::read_dir(folder)? {
        let path = item?.path();
        let kind = fs::symlink_metadata(&path)?;
        if kind.is_dir() {
            count += each_file(&path, spoil)?;
        } else if kind.is_file() && kind.len() > 0 {
            writable(&path)?;
            spoil(&path, kind.len())?;
            count += 1;
        }
    }
    Ok(count)
}

fn output(program: &str, args: &[&str], at: &Path) -> Option<String> {
    let done = Command::new(program).args(args).current_dir(at).output().ok().filter(|done| done.status.success())?;
    Some(String::from_utf8_lossy(&done.stdout).trim().to_string()).filter(|text| !text.is_empty())
}
fn cpu() -> String {
    let linux = || fs::read_to_string("/proc/cpuinfo").ok()?.lines().find(|l| l.starts_with("model name"))?.split_once(':').map(|(_, name)| name.trim().to_string());
    let apple = || if cfg!(target_vendor = "apple") { output("sysctl", &["-n", "machdep.cpu.brand_string"], Path::new("/")) } else { None };
    linux().or_else(apple).or_else(|| std::env::var("PROCESSOR_IDENTIFIER").ok()).unwrap_or(std::env::consts::ARCH.into())
}

/// 今の時刻（協定世界時）。2026-12-25T13:00:00Z の形
fn now() -> String {
    let all = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs()) as i64;
    let (days, rest) = (all / 86400, all % 86400);
    // 400 年を 1 周として数える（3 月 1 日を年の始まりにすると、うるう日が最後に来る）
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

/// JSON の文字列
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out + "\""
}
fn rounded(value: f64, digits: i32) -> f64 {
    let scale = 10_f64.powi(digits);
    (value * scale).round() / scale
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let check_only = flag(&mut args, "--check");
    let (against, only) = (option(&mut args, "--against"), option(&mut args, "--only"));
    let (rounds, timeout) = (number::<usize>(&mut args, "--rounds"), number::<f64>(&mut args, "--timeout"));
    let log = option(&mut args, "--log").map(PathBuf::from);
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("race.toml を 1 つだけ書いてください（ultra race --help で書式が出ます）") };

    let mut conf = conf::load(Path::new(path)).unwrap_or_else(|e| wrong_setting(&e));
    let rounds = rounds.unwrap_or(conf.rounds);
    if rounds < 4 {
        wrong_setting("rounds は 4 以上にしてください（少ないと、ばらつきを見分けられません）");
    }
    let against = against.unwrap_or(conf.entries[0].name.clone());
    if !conf.entries.iter().any(|e| e.name == against && !e.broken) {
        wrong_setting(&format!("--against {against} という候補はありません"));
    }
    let races: Option<Vec<String>> = only.as_ref().map(|only| only.split(',').map(|n| n.trim().into()).chain([against.clone()]).collect());
    if races.as_ref().is_some_and(|races| races.iter().any(|n| !conf.entries.iter().any(|e| e.name == *n))) {
        wrong_setting(&format!("--only {} に、ない候補が入っています", only.unwrap_or_default()));
    }
    let races = |name: &String| races.as_ref().is_none_or(|races| races.contains(name));
    let first = conf.entries[0].name.clone();
    conf.entries.retain(|e| e.name == first || e.broken || races(&e.name));

    let all = Judge { conf, scratch: Scratch::new(), timeout };
    let (wrong, fixed) = all.check();
    let entries = &all.conf.entries;
    let mut failed = false;
    say!("正しさ（{} ケース）", all.conf.cases.len());
    for (entry, bad) in entries.iter().zip(&wrong) {
        failed |= entry.broken == bad.is_empty();
        say!("  {}: {}", entry.name, match (entry.broken, bad.first()) {
            (true, Some(example)) => format!("わざと壊した実装を見つけた（{example}）"),
            (true, None) => "見逃した。ケースが足りないので、先に足す".into(),
            (false, Some(example)) => format!("失格 {} ケース  例 {example}", bad.len()),
            (false, None) => "正しい".into(),
        });
    }
    if !entries.iter().any(|e| e.broken) {
        say!("  注意: わざと壊した実装（broken = true）がないので、判定が厳しいかどうかは分からない");
    }
    if !check_only && wrong[0].is_empty() {
        let racers: Vec<usize> = (0..entries.len()).filter(|&i| !entries[i].broken && races(&entries[i].name) && wrong[i].is_empty()).collect();
        let Some(rival) = racers.iter().copied().find(|&i| entries[i].name == against) else {
            wrong_setting(&format!("--against {against} は失格なので、相手にできません"));
        };
        let cpu = cpu();
        let results = race(&all, &racers, rival, rounds, fixed[rival], &cpu);
        if let Some(log) = log {
            let out: Vec<_> = entries.iter().zip(&wrong).filter(|(_, bad)| !bad.is_empty()).map(|(e, _)| quoted(&e.name)).collect();
            let commit = output("git", &["rev-parse", "--short", "HEAD"], &all.conf.base).map_or("null".into(), |c| quoted(&c));
            let threads = std::thread::available_parallelism().map_or(1, usize::from);
            let line = format!(
                "{{\"at\": {}, \"commit\": {commit}, \"cpu\": {}, \"threads\": {threads}, \"against\": {}, \"rounds\": {rounds}, \"disqualified\": [{}], \"results\": [{}]}}\n",
                quoted(&now()), quoted(&cpu), quoted(&against), out.join(", "), results.join(", ")
            );
            let written = OpenOptions::new().create(true).append(true).open(&log).and_then(|mut f| f.write_all(line.as_bytes()));
            written.unwrap_or_else(|e| misuse(&format!("{} に書けません（{e}）", log.display())));
        }
    }
    u8::from(failed)
}

/// 交互に走らせて、表に出す。記録用に、1 行ずつの JSON を返す
fn race(all: &Judge, racers: &[usize], rival: usize, rounds: usize, fixed: Option<f64>, cpu: &str) -> Vec<String> {
    let entries = &all.conf.entries;
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    say!("\n速さ（{rounds} 往復の中央値、相手は {}、{cpu}、{threads} スレッド）", entries[rival].name);
    let floor = memory::floor() * 1.05;
    let mut rows = vec![];
    for case in all.conf.cases.iter().filter(|c| c.time) {
        // キャッシュを使う候補は、初回と 2 回目を分けて測る
        let lanes: Vec<(usize, bool)> = racers.iter().flat_map(|&i| [(i, false), (i, true)]).filter(|&(i, warm)| !warm || entries[i].reuses()).collect();
        let mut times: HashMap<(usize, bool), Vec<f64>> = HashMap::new();
        let mut peaks: HashMap<(usize, bool), f64> = HashMap::new();
        for &i in racers {
            all.run(&entries[i], case.input.as_deref(), None, false); // 1 回目は捨てる（ファイルの読み込みなどで遅い）
        }
        for round in 0..rounds {
            let order: Vec<usize> = if round % 2 == 0 { racers.to_vec() } else { racers.iter().rev().copied().collect() };
            for lane in order.into_iter().flat_map(|i| lanes.iter().filter(move |lane| lane.0 == i)) {
                let got = all.run(&entries[lane.0], case.input.as_deref(), None, lane.1);
                times.entry(*lane).or_default().push(got.seconds);
                let peak = peaks.entry(*lane).or_default();
                *peak = peak.max(got.memory.unwrap_or(0.0));
            }
        }
        say!("  {}", case.name);
        for lane in &lanes {
            let (mine, theirs, peak) = (&times[lane], &times[&(rival, false)], peaks[lane]);
            let name = format!("{}{}", entries[lane.0].name, if lane.1 { "（2回目）" } else { "" });
            let mut ratios: Vec<f64> = theirs.iter().zip(mine).map(|(theirs, mine)| theirs / mine).collect();
            let (gain, verdict) = judge(&mut ratios, all.conf.min_gain);
            let verdict = if *lane == (rival, false) { "（相手）".into() } else { format!("{gain:5.2} 倍 {verdict}") };
            let small = peak > 0.0 && peak <= floor;
            let size = if peak == 0.0 { "メモリ未計測".into() } else { format!("{}{:4.0} MB", if small { '≤' } else { ' ' }, peak.max(floor)) };
            let (least, most) = mine.iter().fold((f64::MAX, 0.0_f64), |(a, b), &t| (a.min(t), b.max(t)));
            let middle = median(mine) * 1000.0;
            say!("    {name:<16} {middle:9.1} ms  （{:.1}〜{:.1}）  {size}  {verdict}", least * 1000.0, most * 1000.0);
            let mb = if peak == 0.0 || small { "null".into() } else { rounded(peak, 1).to_string() };
            rows.push(format!(
                "{{\"case\": {}, \"entry\": {}, \"ms\": {}, \"mb\": {mb}, \"gain\": {}, \"verdict\": {}}}",
                quoted(&case.name), quoted(&name), rounded(middle, 2), rounded(gain, 3), quoted(verdict.trim())
            ));
        }
        let share = fixed.unwrap_or(0.0) / median(&times[&(rival, false)]);
        if share > 0.2 {
            say!("    注意: 起動などの固定の時間が約 {:.0}% ある。差が薄まって見えるので、入力を大きくして測り直す", share.min(1.0) * 100.0);
        }
    }
    rows
}
