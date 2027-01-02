//! 同じ仕事をする実行ファイルを競わせ、正しさ → 速さ（頼まれれば大きさ） → メモリの順に判定する

use crate::card;
use crate::conf::{self, Case, Conf, Entry};
use crate::next;
use crate::judge::{judge, median};
use crate::run::{Answer, Outcome, Scratch, Way, answered, digest, memory, obeys, run, weigh};
use crate::{flag, many as count, misuse, no_more_options, number, option, quiet, say};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const HELP: &str = r#"Race programs that do the same job. Right first, then fast, then lean.

Usage:
  ultra race race.toml                 check the answers, then time every candidate in turns
  ultra race race.toml --check         check the answers only
  ultra race race.toml --against v2    compare with v2 (default: the first entry)
  ultra race race.toml --against v2 --only v3   race just v2 and v3 (enough while you work)
  ultra race race.toml --log race.jsonl  append the result as one line
  ultra race race.toml --card          if a wrong candidate beat the reference, draw red-card.png here
  Also: --rounds N, --timeout SECONDS (limit for one run while checking answers),
  --repeat N (how many times to run each case while checking answers)

race.toml:
  # [[knob]] and build are for ultra sweep, source and {dir} for ultra next (see their --help). Here, every knob has its
  # first value, and {dir} is this folder
  rounds = 11            # rounds of timing (default 11)
  min_gain = 1.03        # anything smaller is "no difference" (default 1.03)

  [[entry]]              # the first one is the reference: plain and correct, and allowed to be slow
  name = "reference"
  cmd = ["./reference", "{in}", "{out}"]

  [[entry]]
  name = "v2"
  cmd = ["./v2", "{in}", "{out}"]

  [[entry]]              # broken on purpose. If it slips through, the judge is too lenient
  name = "broken"
  cmd = ["./broken", "{in}", "{out}"]
  broken = true

  [[case]]
  name = "empty file"
  in = "cases/empty.bin"
  time = false           # for answers only, not for timing (default true)
  want = "cases/empty.want"   # optional: the right answer, from somewhere other than the reference

For things that should get smaller, let the judge weigh them:
  goal = "size"          # at the top: the smallest correct one is best, not the fastest (default "speed")
  [[entry]]
  name = "mine"
  pack = ["./mine", "pack", "{in}", "{packed}"]     # makes the packed file, which is weighed
  cmd = ["./mine", "unpack", "{packed}", "{out}"]   # has to rebuild the answer from it, and never sees {in}
  weigh = ["./mine"]     # optional: files and folders that count too, such as the unpacker, an app or a build
With pack, packing and unpacking are timed separately. Only {packed} is kept between the two: what pack puts beside it is
gone. Data hidden elsewhere on the disk is not found, so read a result that looks too good. An entry without pack counts with the size of its input, so a plain copy is a good reference. Without pack, weigh alone
compares programs. Only the cases that are timed are weighed.

When more than one answer is right (images, approximations), say what every answer has to obey:
  compare = false        # at the top: do not compare bytes with the reference, go by the laws alone
  [[law]]
  name = "error against the slow answer"
  cmd = ["./law-error", "{ref}", "{out}"]   # {in}, {out} (the answer) and {ref} (the reference's answer)
  max = 0.01             # optional: the number in the last line of its output must not be larger
A law ends with 0 if the answer obeys it and with 1 if not. The reference has to obey every law too. Without compare,
an entry that is broken on purpose is required. The same candidate must still give the same answer every time.

For a candidate with a cache, put {cache} in cmd. It gets an empty folder and has to answer correctly
  the first time / the second time with the same input / after the input changed but its size and time did not /
  with its stored data cut short / with its stored data damaged.
The first and the second run are timed separately.

For a candidate that can change its number of threads, put {threads} in cmd. It runs with 1, 2, 3, 7, all cores and
twice as many, 3 times each (--repeat changes that). One different answer disqualifies it.
One thread and all cores are timed separately.

Any candidate whose answer changes while it is being timed is disqualified.
Several ultra processes on one machine check answers side by side, but take turns timing.

Without {out}, standard output is the answer. With {out}, a run that ends with 0 has to write that file, even if it is
empty. The exit code is part of the answer too.
Paths are relative to the folder that holds race.toml.

The red card needs a gain of at least 10 ms that is larger than the wobble of the reference. It names no entry, case or file, and is not sent anywhere.

Exit codes: 0 all correct / 1 a candidate was wrong, or the judge is too lenient / 2 bad settings"#;

pub fn wrong_setting(message: &str) -> ! {
    misuse(&format!("bad settings: {message}"))
}

struct Judge {
    conf: Conf,
    scratch: Scratch,
    timeout: Option<f64>,
    repeat: Option<usize>,
    cores: usize,
}

/// 答え合わせの結果
struct Checked {
    /// 候補ごとの間違い
    wrong: Vec<Vec<String>>,
    /// 速さを測らない小さなケースでかかった、最短の秒。起動などの固定の時間の目安に使う
    fixed: Vec<Option<f64>>,
    /// ケースごとの、参照実装の答え
    wants: Vec<Answer>,
    /// 候補ごと、ケースごとの、計測中も変わってはいけない答え
    mine: Vec<Vec<Answer>>,
    /// 性質ごと、候補ごと、ケースごとの数字
    marks: Vec<Vec<Vec<Option<f64>>>>,
    /// 性質ごとに、わざと壊した実装を見つけたか
    caught: Vec<bool>,
    /// 候補ごと、ケースごとの、詰めた大きさ。詰めない候補では、入力の大きさ
    bytes: Vec<Vec<u64>>,
    /// 参照実装が答えを出さず、正解の分からないケースがあったか
    unknown: bool,
}

impl Judge {
    fn run(&self, entry: &Entry, input: Option<&Path>, timeout: Option<f64>, way: Way) -> Outcome {
        run(entry, input, &self.conf.base, &self.scratch, timeout, way)
    }
    fn way(&self, warm: bool) -> Way {
        Way { warm, threads: self.cores }
    }

    /// スレッドの数を変えても、何度走らせても、同じ答えになるか。変わったら、いつ変わったかを返す
    fn steady(&self, entry: &Entry, input: Option<&Path>, want: Answer) -> Option<String> {
        let mut counts = if entry.spreads() { vec![1, 2, 3, 7, self.cores, self.cores * 2] } else { vec![self.cores] };
        counts.sort_unstable();
        counts.dedup();
        for threads in counts {
            for time in 1..=self.repeat.unwrap_or(3) {
                let got = self.run(entry, input, self.timeout, Way { warm: false, threads });
                if got.answer != want {
                    let with = if entry.spreads() { format!(" with {threads} threads") } else { String::new() };
                    return Some(format!("the answer changed on run {time}{with}{}", tail(&got)));
                }
            }
        }
        None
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
        let fresh = Scratch::new();
        let mut same = |what: &str, warm: bool| {
            // 参照実装と同じ答えとは限らないときは、キャッシュなしで走らせた自分の答えと比べる
            let want = if self.conf.compare {
                self.run(&self.conf.entries[0], Some(&source), self.timeout, self.way(true)).answer
            } else {
                run(entry, Some(&source), &self.conf.base, &fresh, self.timeout, self.way(false)).answer
            };
            let got = self.run(entry, Some(&source), self.timeout, self.way(warm));
            differs |= *first.get_or_insert(want) != want;
            if !want.exists() {
                bad.push(format!("{}: no answer to compare with while the cache was checked ({})", case.name, want.code()));
            } else if got.answer != want {
                bad.push(format!("{}: {what}{}", case.name, tail(&got)));
            }
        };
        same("wrong answer on the first run", false);
        same("wrong answer on the second run", true);
        for (how, spoil) in [("cut short", cut as Spoil), ("damaged", flip_middle)] {
            if each_file(&self.scratch.at("cache"), spoil)? > 0 {
                same(&format!("used stored data that was {how}"), true);
            }
            self.run(entry, Some(&source), self.timeout, self.way(false));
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
                    same(&format!("used an old result although byte {at} had changed"), true);
                }
            }
        }
        Ok((bad, differs))
    }

    /// 直前に走らせた候補の答えが、性質を守っているか。破った性質を返す
    fn breaks(&self, i: usize, input: Option<&Path>, marks: &mut [Vec<Vec<Option<f64>>>]) -> Vec<(usize, String)> {
        let mut bad = vec![];
        for (n, law) in self.conf.laws.iter().enumerate() {
            let (kept, number) = obeys(law, input, &self.scratch.at("reference"), &self.conf.base, &self.scratch, self.timeout);
            *marks[n][i].last_mut().expect("ケースごとに足してある") = number;
            if !kept {
                let over = number.zip(law.max).filter(|(number, max)| number > max || number.is_nan());
                bad.push((n, format!("breaks the law \"{}\"{}", law.name, over.map_or(String::new(), |(number, max)| format!(" ({number} > {max})")))));
            }
        }
        bad
    }

    /// 全候補に全部のケースを解かせる
    fn check(&self) -> Checked {
        let entries = &self.conf.entries;
        let mut wrong = vec![vec![]; entries.len()];
        let mut fixed: Vec<Option<f64>> = vec![None; entries.len()];
        let mut told = vec![false; entries.len()];
        let mut wants = vec![];
        let mut mine = vec![vec![]; entries.len()];
        let mut marks = vec![vec![vec![]; entries.len()]; self.conf.laws.len()];
        let mut caught = vec![false; self.conf.laws.len()];
        let mut unknown = false;
        let mut bytes = vec![vec![]; entries.len()];
        for case in &self.conf.cases {
            let input = case.input.as_deref();
            let plain = input.and_then(|input| fs::metadata(input).ok()).map_or(0, |about| about.len());
            bytes.iter_mut().for_each(|row| row.push(plain));
            let mut keep = |i: usize, got: &Outcome| {
                if !case.time {
                    // 速さの表の 1 行目（戻す側か、全体）と比べるので、詰める側は引く
                    let seconds = got.seconds - got.pack.map_or(0.0, |pack| pack.seconds);
                    fixed[i] = Some(fixed[i].map_or(seconds, |old: f64| old.min(seconds)));
                }
                if let Some(pack) = got.pack {
                    *bytes[i].last_mut().expect("ケースごとに足してある") = pack.bytes;
                }
            };
            let twin = self.run(&entries[0], input, self.timeout, self.way(false));
            keep(0, &twin);
            wants.push(twin.answer);
            mine[0].push(twin.answer);
            marks.iter_mut().flatten().for_each(|row| row.push(None));
            if !twin.answer.exists() {
                // 正解が分からないので、このケースでは誰も合格にも失格にもしない
                wrong[0].push(format!("{}: no answer from the reference, so the right answer is unknown{}", case.name, tail(&twin)));
                mine[1..].iter_mut().for_each(|row| row.push(twin.answer));
                unknown = true;
                continue;
            }
            // 途中で落ちるのが正しいケースでは、答えがないので、性質は調べない
            let lawful = !self.conf.laws.is_empty() && matches!(twin.answer, Answer::Done { code: 0, .. });
            if lawful {
                let kept = fs::copy(answered(&self.scratch), self.scratch.at("reference"));
                kept.unwrap_or_else(|e| misuse(&format!("cannot keep the reference's answer ({e})")));
                wrong[0].extend(self.breaks(0, input, &mut marks).into_iter().map(|(_, why)| format!("{}: {why}", case.name)));
            }
            if let Some(want) = &case.want
                && twin.answer != (Answer::Done { code: 0, body: digest(want) })
            {
                wrong[0].push(format!("{}: differs from the independent answer", case.name));
            }
            for (i, entry) in entries.iter().enumerate().skip(1) {
                // まず 1 スレッドで合うかを見る
                let way = if entry.spreads() { Way { warm: false, threads: 1 } } else { self.way(false) };
                let got = self.run(entry, input, self.timeout, way);
                keep(i, &got);
                mine[i].push(got.answer);
                let same = if self.conf.compare { got.answer == twin.answer } else { got.answer.code() == twin.answer.code() };
                // 参照実装とまったく同じ答えなら、性質も同じ
                if lawful && got.answer.code() == "0" && got.answer != twin.answer {
                    let bad = self.breaks(i, input, &mut marks);
                    if entry.broken {
                        bad.iter().for_each(|(n, _)| caught[*n] = true);
                    }
                    if same && !bad.is_empty() {
                        wrong[i].extend(bad.into_iter().map(|(_, why)| format!("{}: {why}", case.name)));
                        continue;
                    }
                }
                if !same {
                    let (code, right) = (got.answer.code(), twin.answer.code());
                    let why = if got.answer == Answer::NoFile { "no answer".into() } else if code == right { "wrong answer".into() } else { format!("wrong exit code ({code})") };
                    wrong[i].push(format!("{}: {why}{}", case.name, tail(&got)));
                    // 候補ではなく、参照実装のほうが揺れていることもある
                    if !entry.broken && wrong[0].is_empty() && self.run(&entries[0], input, self.timeout, self.way(false)).answer != twin.answer {
                        wrong[0].push(format!("{}: the reference answers differently each time (look for time, randomness or thread order)", case.name));
                    }
                    continue;
                }
                if (entry.spreads() || self.repeat.is_some())
                    && let Some(why) = self.steady(entry, input, got.answer)
                {
                    wrong[i].push(format!("{}: {why}", case.name));
                    continue;
                }
                if let Some(input) = input.filter(|_| entry.reuses()) {
                    let (bad, differs) = self.honest(entry, case, input).unwrap_or_else(|e| misuse(&format!("cannot use the temporary folder ({e})")));
                    wrong[i].extend(bad);
                    told[i] |= differs;
                }
            }
        }
        for (i, entry) in entries.iter().enumerate().skip(1) {
            if entry.reuses() && !told[i] && !unknown && wrong[i].is_empty() {
                wrong[i].push("no case changes the reference's answer when its input changes, so a stale result would go unnoticed".into());
            }
        }
        Checked { wrong, fixed, wants, mine, marks, caught, bytes, unknown }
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
    let (check_only, card) = (flag(&mut args, "--check"), flag(&mut args, "--card"));
    if check_only && card {
        misuse("--card needs timings, so it cannot go with --check");
    }
    let (against, only) = (option(&mut args, "--against"), option(&mut args, "--only"));
    let (rounds, timeout) = (number::<usize>(&mut args, "--rounds"), number::<f64>(&mut args, "--timeout"));
    let repeat = number::<usize>(&mut args, "--repeat");
    if repeat == Some(0) {
        wrong_setting("repeat must be 1 or more, or an answer that changes with the number of threads goes unnoticed");
    }
    let log = option(&mut args, "--log").map(PathBuf::from);
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("name one race.toml (format: ultra race --help)") };

    let mut conf = conf::load(Path::new(path)).unwrap_or_else(|e| wrong_setting(&e));
    conf.settle();
    let rounds = rounds.unwrap_or(conf.rounds);
    if rounds < 4 {
        wrong_setting("rounds must be 4 or more, or noise cannot be told from speed");
    }
    let against = against.unwrap_or(conf.entries[0].name.clone());
    if !conf.entries.iter().any(|e| e.name == against && !e.broken) {
        wrong_setting(&format!("--against {against}: no such entry"));
    }
    let races: Option<Vec<String>> = only.as_ref().map(|only| only.split(',').map(|n| n.trim().into()).chain([against.clone()]).collect());
    if races.as_ref().is_some_and(|races| races.iter().any(|n| !conf.entries.iter().any(|e| e.name == *n))) {
        wrong_setting(&format!("--only {}: no such entry", only.unwrap_or_default()));
    }
    let races = |name: &String| races.as_ref().is_none_or(|races| races.contains(name));
    let first = conf.entries[0].name.clone();
    conf.entries.retain(|e| e.name == first || e.broken || races(&e.name));

    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let all = Judge { conf, scratch: Scratch::new(), timeout, repeat, cores };
    let turn = quiet::wait(false);
    let Checked { wrong, fixed, wants, mine, marks, caught, bytes, unknown } = all.check();
    drop(turn);
    let entries = &all.conf.entries;
    let mut failed = false;
    say!("Answers ({})", count(all.conf.cases.len(), "case"));
    for (entry, bad) in entries.iter().zip(&wrong) {
        failed |= entry.broken == bad.is_empty();
        say!("  {}: {}", entry.name, match (entry.broken, bad.first()) {
            (true, Some(example)) => format!("caught, as it should be ({example})"),
            (_, None) if unknown => "not judged, because the reference gave no answer in at least one case".into(),
            (true, None) => "slipped through. Add cases before anything else".into(),
            (false, Some(example)) => format!("disqualified, {}, e.g. {example}", count(bad.len(), "failure")),
            (false, None) => "correct".into(),
        });
    }
    if !entries.iter().any(|e| e.broken) {
        say!("  note: no entry is broken on purpose (broken = true), so nobody knows how strict this judge is");
    }
    laws(&all.conf, &marks, &caught);
    let scale = Scale::new(&all.conf, &bytes);
    let light = |i: &usize| !entries[*i].broken && races(&entries[*i].name) && wrong[*i].is_empty();
    let rival = entries.iter().position(|e| e.name == against).filter(light);
    let weights = scale.as_ref().zip(rival).map_or(vec![], |(scale, rival)| scale.show(&all.conf, rival, &(0..entries.len()).filter(light).collect::<Vec<_>>()));
    if card && wrong[0].is_empty() {
        red_card(&all, &wrong, &wants, rounds);
    }
    if !check_only && wrong[0].is_empty() {
        let racers: Vec<usize> = (0..entries.len()).filter(|&i| !entries[i].broken && races(&entries[i].name) && wrong[i].is_empty()).collect();
        let Some(rival) = racers.iter().copied().find(|&i| entries[i].name == against) else {
            wrong_setting(&format!("--against {against}: disqualified, so there is nothing to compare with"));
        };
        let cpu = cpu();
        let turn = quiet::wait(true);
        let (results, changed, _) = race(&all, &racers, rival, rounds, fixed[rival], &mine, &bytes);
        drop(turn);
        for (&i, why) in racers.iter().filter_map(|i| Some((i, changed.get(i)?))) {
            failed = true;
            say!("  {}: disqualified, {why}", entries[i].name);
        }
        if let Some(scale) = scale.filter(|_| all.conf.smallest)
            && let Some(&best) = racers.iter().filter(|i| !changed.contains_key(i)).min_by_key(|&&i| scale.total(i))
        {
            say!("\nSmallest: {} ({} bytes)", entries[best].name, thousands(scale.total(best)));
        }
        if let Some(log) = log {
            let bad = |i: &usize| !wrong[*i].is_empty() || changed.contains_key(i);
            let out: Vec<_> = (0..entries.len()).filter(bad).map(|i| quoted(&entries[i].name)).collect();
            let commit = output("git", &["rev-parse", "--short", "HEAD"], &all.conf.base).map_or("null".into(), |c| quoted(&c));
            let line = format!(
                "{{\"at\": {}, \"commit\": {commit}, \"cpu\": {}, \"threads\": {cores}, \"against\": {}, \"rounds\": {rounds}, \"disqualified\": [{}], \"results\": [{}]{}}}\n",
                quoted(&now()), quoted(&cpu), quoted(&against), out.join(", "), results.join(", "),
                if weights.is_empty() { String::new() } else { format!(", \"sizes\": [{}]", weights.join(", ")) }
            );
            let written = OpenOptions::new().create(true).append(true).open(&log).and_then(|mut f| f.write_all(line.as_bytes()));
            written.unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", log.display())));
        }
    }
    if !failed {
        next::hint(path, &all.conf);
    }
    u8::from(failed)
}

/// 全部のケースをまとめた判定
pub struct Verdict {
    pub name: String,
    /// 答えを間違えたときの、最初の例
    pub wrong: Option<String>,
    /// 今の 1 位の何倍速いか（ケースごとの比の幾何平均）
    pub gain: f64,
    /// 今の 1 位の何分の 1 の大きさか。速さで決めるときは 1
    pub smaller: f64,
    /// faster、slower、no difference、mixed（速いケースも遅いケースもある）、wrong。大きさで決めるときは smaller、larger も
    pub word: &'static str,
}
impl Verdict {
    pub fn wins(&self) -> bool {
        ["faster", "smaller"].contains(&self.word)
    }
    /// 勝ち方を 1 行で
    pub fn how(&self, smallest: bool) -> String {
        if smallest { format!("{}, {:.2}x the speed", change(self.smaller), self.gain) } else { format!("{:.2}x", self.gain) }
    }
}

/// `against` と `others` だけを競わせる。答え合わせも、わざと壊した実装の確認も、`ultra race` と同じように行う
pub fn duel(mut conf: Conf, against: &str, others: &[String], rounds: usize) -> Vec<Verdict> {
    let first = conf.entries[0].name.clone();
    conf.entries.retain(|e| e.name == first || e.broken || e.name == against || others.contains(&e.name));
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let all = Judge { conf, scratch: Scratch::new(), timeout: None, repeat: None, cores };
    let turn = quiet::wait(false);
    let Checked { wrong, fixed, mine, bytes, .. } = all.check();
    drop(turn);
    let entries = &all.conf.entries;
    let at = |name: &str| entries.iter().position(|e| e.name == name).unwrap_or_else(|| wrong_setting(&format!("no such entry: {name}")));
    let rival = at(against);
    if let Some(i) = [0, rival].into_iter().find(|&i| !wrong[i].is_empty()) {
        wrong_setting(&format!("{} gives a wrong answer itself: {}", entries[i].name, wrong[i][0]));
    }
    if let Some(i) = (0..entries.len()).find(|&i| entries[i].broken && wrong[i].is_empty()) {
        wrong_setting(&format!("{} is broken on purpose, but slipped through. Add cases before anything else", entries[i].name));
    }
    let racers: Vec<usize> = (0..entries.len()).filter(|&i| wrong[i].is_empty() && (i == rival || others.contains(&entries[i].name))).collect();
    let (changed, marks) = if racers.len() > 1 {
        let _turn = quiet::wait(true);
        let (_, changed, marks) = race(&all, &racers, rival, rounds, fixed[rival], &mine, &bytes);
        (changed, marks)
    } else {
        (Changed::new(), vec![])
    };
    let scale = Scale::new(&all.conf, &bytes).filter(|_| all.conf.smallest);
    let verdict = |name: &String| {
        let i = at(name);
        let bad = wrong[i].first().or_else(|| changed.get(&i)).cloned();
        let mine: Vec<&Mark> = marks.iter().filter(|mark| mark.0 == i).collect();
        let gain = if mine.is_empty() { 1.0 } else { (mine.iter().map(|mark| mark.1.ln()).sum::<f64>() / mine.len() as f64).exp() };
        let any = |word: &str| mine.iter().any(|mark| mark.2 == word);
        let word = match (bad.is_some(), any("faster"), any("slower")) {
            (true, ..) => "wrong",
            (_, true, true) => "mixed",
            (_, true, _) => "faster",
            (_, _, true) => "slower",
            _ => "no difference",
        };
        let smaller = scale.as_ref().map_or(1.0, |scale| scale.smaller(i, rival));
        // 大きさが同じなら、速さで決める
        let word = match smaller {
            _ if word == "wrong" => word,
            s if s > 1.0 => "smaller",
            s if s < 1.0 => "larger",
            _ => word,
        };
        Verdict { name: name.clone(), wrong: bad, gain, smaller, word }
    };
    others.iter().map(verdict).collect()
}

/// 参照実装そのものを測った結果
pub struct Probe {
    /// いちばん長くかかるケースの、経過時間と CPU 時間（秒）
    pub seconds: f64,
    pub cpu: Option<f64>,
    /// 入力の行数を 2 倍にしたとき、時間が何倍になるか。入力が文字でないときや、短すぎるときは None
    pub growth: Option<f64>,
}

/// AI に答えさせず、参照実装を走らせて測る
pub fn probe(conf: Conf) -> Probe {
    let all = Judge { conf, scratch: Scratch::new(), timeout: None, repeat: None, cores: 1 };
    let entry = &all.conf.entries[0];
    let _turn = quiet::wait(true);
    let least = |input: Option<&Path>| (0..3).map(|_| all.run(entry, input, None, all.way(false))).min_by(|a, b| a.seconds.total_cmp(&b.seconds)).expect("3 回走らせた");
    let timed = all.conf.cases.iter().filter(|case| case.time).map(|case| (case, least(case.input.as_deref())));
    let Some((case, long)) = timed.max_by(|a, b| a.1.seconds.total_cmp(&b.1.seconds)) else { wrong_setting("no [[case]] is timed") };
    let half = || {
        let input = case.input.as_deref().filter(|_| long.seconds > 0.02)?;
        let text = fs::read_to_string(input).ok()?;
        let lines = text.lines().count();
        let half: String = text.split_inclusive('\n').take(lines / 2).collect();
        let path = all.scratch.at(&format!("half{}", input.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()))));
        fs::write(&path, half).ok().filter(|()| lines >= 200)?;
        let short = least(Some(&path));
        (short.answer.code() == long.answer.code()).then_some(long.seconds / short.seconds)
    };
    Probe { seconds: long.seconds, cpu: long.cpu, growth: half() }
}

/// 候補ごとの重さ。詰めたものと、一緒に配るもの（戻すプログラムなど）を足す
struct Scale {
    packs: bool,
    /// 候補ごと、量るケースごとの大きさ
    packed: Vec<Vec<u64>>,
    program: Vec<u64>,
}
impl Scale {
    /// 量るものがなければ None
    fn new(conf: &Conf, bytes: &[Vec<u64>]) -> Option<Self> {
        let fair = || conf.entries.iter().filter(|e| !e.broken);
        let packs = fair().any(|e| e.pack.is_some());
        if !packs && fair().all(|e| e.weigh.is_empty()) {
            return None;
        }
        let timed = |row: &Vec<u64>| conf.cases.iter().zip(row).filter(|(case, _)| case.time && packs).map(|(_, &long)| long).collect();
        let program = conf.entries.iter().map(|e| e.weight.unwrap_or_else(|| weigh(&conf.base, &e.weigh).unwrap_or_else(|why| wrong_setting(&format!("{}: {why}", e.name))))).collect();
        Some(Scale { packs, packed: bytes.iter().map(timed).collect(), program })
    }
    fn total(&self, i: usize) -> u64 {
        self.packed[i].iter().sum::<u64>() + self.program[i]
    }
    fn smaller(&self, i: usize, rival: usize) -> f64 {
        ratio(self.total(rival), self.total(i))
    }
    /// 表に出し、記録用の JSON を返す
    fn show(&self, conf: &Conf, rival: usize, all: &[usize]) -> Vec<String> {
        let mut rows = vec![];
        say!("\nSize (bytes, against {})", conf.entries[rival].name);
        let cases: Vec<&str> = conf.cases.iter().filter(|case| case.time && self.packs).map(|case| &*case.name).collect();
        let mut table = |name: &str, of: &dyn Fn(usize) -> u64, whole: bool| {
            say!("  {name}");
            for &i in all {
                let verdict = if i == rival { "(baseline)".into() } else { change(ratio(of(rival), of(i))) };
                let parts = if whole && self.packs && self.program[i] > 0 { format!("  = {} packed + {} beside it", thousands(of(i) - self.program[i]), thousands(self.program[i])) } else { String::new() };
                say!("    {:<16} {:>15}  {verdict}{parts}", conf.entries[i].name, thousands(of(i)));
                rows.push(format!("{{\"case\": {}, \"entry\": {}, \"bytes\": {}}}", if whole { "null".into() } else { quoted(name) }, quoted(&conf.entries[i].name), of(i)));
            }
        };
        for (n, name) in cases.iter().enumerate() {
            table(name, &|i| self.packed[i][n], false);
        }
        let beside = all.iter().any(|&i| self.program[i] > 0);
        if cases.len() != 1 || beside {
            table(if self.packs { "all together" } else { "what weigh names" }, &|i| self.total(i), true);
        }
        if let Some(&i) = all.iter().find(|&&i| beside && conf.entries[i].weigh.is_empty() && (!self.packs || conf.entries[i].pack.is_some())) {
            say!("    note: {} has no weigh, so nothing beside it was counted", conf.entries[i].name);
        }
        rows
    }
}
/// 相手の大きさ ÷ 自分の大きさ。1 より大きければ、自分のほうが小さい
fn ratio(theirs: u64, mine: u64) -> f64 {
    if theirs == mine { 1.0 } else { theirs.max(1) as f64 / mine.max(1) as f64 }
}
/// 大きさの比を、言葉にする
fn change(ratio: f64) -> String {
    // 差があるのに 0.0% と出さない
    let percent = |part: f64| if part < 0.05 { "less than 0.1%".into() } else { format!("{part:.1}%") };
    match ratio {
        r if r > 1.0 => format!("{} smaller", percent((1.0 - 1.0 / r) * 100.0)),
        r if r < 1.0 => format!("{} larger", percent((1.0 / r - 1.0) * 100.0)),
        _ => "same size".into(),
    }
}
/// 3 桁ごとに区切る
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let head = digits.len() % 3;
    let parts: Vec<&str> = [&digits[..head]].into_iter().filter(|part| !part.is_empty()).chain((head..digits.len()).step_by(3).map(|at| &digits[at..at + 3])).collect();
    parts.join(",")
}

/// 性質ごとに、候補とケースの数字を並べる。何も見つけていない性質は、そう知らせる
fn laws(conf: &Conf, marks: &[Vec<Vec<Option<f64>>>], caught: &[bool]) {
    for ((law, rows), caught) in conf.laws.iter().zip(marks).zip(caught) {
        if let Some(max) = law.max {
            say!("  {} (at most {max})", law.name);
            for (entry, row) in conf.entries.iter().zip(rows) {
                let cells: Vec<String> = conf.cases.iter().zip(row).filter_map(|(case, number)| Some(format!("{} {}", case.name, (*number)?))).collect();
                if !cells.is_empty() {
                    say!("    {:<16} {}", entry.name, cells.join(", "));
                }
            }
        }
        if !caught && conf.entries.iter().any(|e| e.broken) {
            say!("  note: the law \"{}\" caught no broken entry, so nobody knows whether it finds anything", law.name);
        }
    }
}

/// 参照実装より速いのに答えを間違えた候補があれば、いちばん速いものの絵を書く。
///
/// 速さは、参照実装と同じ終わり方をしたケースだけで測る。途中で落ちたものは、速くても数えない。
/// 比べるケースは、参照実装がいちばん長くかかったもの。縮んだ時間が、参照実装そのもののばらつきより小さければ、
/// 偶然かもしれないので書かない。10 ミリ秒も縮まないときも同じ（起動だけの短い処理は、混んだ機械で何倍にも揺れる）
fn red_card(all: &Judge, wrong: &[Vec<String>], wants: &[Answer], rounds: usize) {
    let (entries, cases) = (&all.conf.entries, &all.conf.cases);
    let _turn = quiet::wait(true);
    let mut best: Option<(f64, usize)> = None;
    for (entry, bad) in entries.iter().zip(wrong).skip(1).filter(|(entry, bad)| !entry.broken && !bad.is_empty()) {
        let failed = cases.iter().filter(|case| bad.iter().any(|why| why.starts_with(&format!("{}: ", case.name)))).count();
        let mut longest: Option<(f64, f64)> = None;
        for (case, want) in cases.iter().zip(wants).filter(|(case, _)| case.time) {
            let one = |entry: &Entry| all.run(entry, case.input.as_deref(), all.timeout, all.way(false));
            if one(entry).answer.code() != want.code() {
                continue;
            }
            let (mut theirs, mut ours, mut ratios) = (vec![], vec![], vec![]);
            for round in 0..rounds {
                // 先に走るほうを、交互に替える
                let (reference, got) = if round % 2 == 0 { (one(&entries[0]), one(entry)) } else { let got = one(entry); (one(&entries[0]), got) };
                theirs.push(reference.seconds);
                ours.push(got.seconds);
                ratios.push(reference.seconds / got.seconds);
            }
            let (gain, verdict) = judge(&mut ratios, all.conf.min_gain);
            let long = median(&theirs);
            let (least, most) = theirs.iter().fold((f64::MAX, 0.0_f64), |(a, b), &t| (a.min(t), b.max(t)));
            let clear = verdict == "faster" && long - median(&ours) > (most - least).max(0.01);
            if longest.is_none_or(|(old, _)| long > old) {
                longest = Some((long, if clear { gain } else { 0.0 }));
            }
        }
        if let Some((_, gain)) = longest.filter(|(_, gain)| *gain >= 1.1 && failed > 0)
            && best.is_none_or(|(old, _)| gain > old)
        {
            best = Some((gain, failed));
        }
    }
    let Some((gain, failed)) = best else {
        say!("  no red card: no wrong candidate was clearly faster than the reference");
        return;
    };
    let path = Path::new("red-card.png");
    fs::write(path, card::draw(gain, failed, cases.len())).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", path.display())));
    say!("  red card: {} faster than the reference, wrong in {failed} of {}. See {}", card::times(gain), count(cases.len(), "case"), path.display());
}

/// 計測中に答えが変わった候補の番号と、その場所
type Changed = HashMap<usize, String>;
/// 候補の番号と、1 つのケースでの相手との比と判定
type Mark = (usize, f64, &'static str);

/// 交互に走らせて、表に出す。記録用の 1 行ずつの JSON と、計測中に答えが変わった候補を返す
fn race(all: &Judge, racers: &[usize], rival: usize, rounds: usize, fixed: Option<f64>, mine: &[Vec<Answer>], bytes: &[Vec<u64>]) -> (Vec<String>, Changed, Vec<Mark>) {
    let entries = &all.conf.entries;
    say!("\nSpeed (median of {rounds} rounds, against {}, {}, {} threads)", entries[rival].name, cpu(), all.cores);
    let floor = memory::floor() * 1.05;
    let (mut rows, mut changed, mut marks) = (vec![], Changed::new(), vec![]);
    // キャッシュを使う候補は初回と 2 回目を、スレッドの数を変えられる候補は全コアと 1 スレッドを、分けて測る
    let main = all.way(false);
    let lanes: Vec<(usize, Way)> = racers
        .iter()
        .flat_map(|&i| {
            let ways = [(true, main), (entries[i].reuses(), all.way(true)), (entries[i].spreads() && all.cores > 1, Way { threads: 1, ..main })];
            ways.into_iter().filter(|(is, _)| *is).map(move |(_, way)| (i, way))
        })
        .collect();
    let label = |i: usize, way: Way, part: &str| {
        let notes = [(!part.is_empty(), part.into()), (entries[i].spreads(), count(way.threads, "thread")), (way.warm, "2nd run".into())];
        let notes: Vec<String> = notes.into_iter().filter(|(is, _)| *is).map(|(_, note)| note).collect();
        if notes.is_empty() { entries[i].name.clone() } else { format!("{} ({})", entries[i].name, notes.join(", ")) }
    };
    for (at, case) in all.conf.cases.iter().enumerate().filter(|(_, case)| case.time) {
        let mut times: HashMap<(usize, Way), Vec<f64>> = HashMap::new();
        let mut peaks: HashMap<(usize, Way), f64> = HashMap::new();
        // 詰める候補では、times は合計、packs は詰める側だけ
        let mut packs: HashMap<(usize, Way), Vec<f64>> = HashMap::new();
        let mut pack_peaks: HashMap<(usize, Way), f64> = HashMap::new();
        let mut uneven: Vec<usize> = vec![];
        for &i in racers {
            all.run(&entries[i], case.input.as_deref(), None, main); // 1 回目は捨てる（ファイルの読み込みなどで遅い）
        }
        for round in 0..rounds {
            let order: Vec<usize> = if round % 2 == 0 { racers.to_vec() } else { racers.iter().rev().copied().collect() };
            for lane in order.into_iter().flat_map(|i| lanes.iter().filter(move |lane| lane.0 == i)) {
                let got = all.run(&entries[lane.0], case.input.as_deref(), None, lane.1);
                if got.answer != mine[lane.0][at] {
                    let place = || format!("{}: the answer of {} changed in timing round {}{}", case.name, label(lane.0, lane.1, ""), round + 1, tail(&got));
                    changed.entry(lane.0).or_insert_with(place);
                }
                times.entry(*lane).or_default().push(got.seconds);
                let highest = |peaks: &mut HashMap<(usize, Way), f64>, memory: Option<f64>| {
                    let peak = peaks.entry(*lane).or_default();
                    *peak = peak.max(memory.unwrap_or(0.0));
                };
                highest(&mut peaks, got.memory);
                if let Some(pack) = got.pack {
                    highest(&mut pack_peaks, pack.memory);
                    packs.entry(*lane).or_default().push(pack.seconds);
                    if pack.bytes != bytes[lane.0][at] && !uneven.contains(&lane.0) {
                        uneven.push(lane.0);
                    }
                }
            }
        }
        say!("  {}", case.name);
        // 詰める候補では、詰める時間と戻す時間を、相手の同じ所と比べる。相手が詰めないなら、戻す時間だけを相手の全体と比べる
        let rest = |lane: &(usize, Way)| -> Vec<f64> { times[lane].iter().enumerate().map(|(n, all)| all - packs.get(lane).map_or(0.0, |packs| packs[n])).collect() };
        let compare = |theirs: &[f64], mine: &[f64]| judge(&mut theirs.iter().zip(mine).map(|(theirs, mine)| theirs / mine).collect::<Vec<_>>(), all.conf.min_gain);
        for lane in &lanes {
            if lane.1 == main {
                let (gain, verdict) = compare(&times[&(rival, main)], &times[lane]);
                marks.push((lane.0, gain, verdict));
            }
            let parts = match packs.get(lane) {
                Some(mine) => vec![("pack", mine.clone(), packs.get(&(rival, main)).cloned(), pack_peaks[lane]), ("unpack", rest(lane), Some(rest(&(rival, main))), peaks[lane])],
                None => vec![("", times[lane].clone(), Some(rest(&(rival, main))), peaks[lane])],
            };
            for (part, mine, theirs, peak) in parts {
                let name = label(lane.0, lane.1, part);
                let judged = theirs.map(|theirs| compare(&theirs, &mine));
                let verdict = match judged {
                    _ if *lane == (rival, main) => "(baseline)".into(),
                    Some((gain, verdict)) => format!("{gain:5.2}x {verdict}"),
                    None => String::new(),
                };
                let small = peak > 0.0 && peak <= floor;
                let size = if peak == 0.0 { "memory n/a".into() } else { format!("{}{:4.0} MB", if small { '≤' } else { ' ' }, peak.max(floor)) };
                let (least, most) = mine.iter().fold((f64::MAX, 0.0_f64), |(a, b), &t| (a.min(t), b.max(t)));
                let middle = median(&mine) * 1000.0;
                say!("{}", format!("    {name:<16} {middle:9.1} ms  ({:.1}-{:.1})  {size}  {verdict}", least * 1000.0, most * 1000.0).trim_end());
                let mb = if peak == 0.0 || small { "null".into() } else { rounded(peak, 1).to_string() };
                rows.push(format!(
                    "{{\"case\": {}, \"entry\": {}, \"ms\": {}, \"mb\": {mb}, \"gain\": {}, \"verdict\": {}}}",
                    quoted(&case.name), quoted(&name), rounded(middle, 2), judged.map_or("null".into(), |(gain, _)| rounded(gain, 3).to_string()), quoted(verdict.trim())
                ));
            }
        }
        uneven.iter().for_each(|&i| say!("    note: the packed size of {} changes from run to run, or with the number of threads. The table of sizes shows the first run", entries[i].name));
        let share = fixed.unwrap_or(0.0) / median(&rest(&(rival, main)));
        if share > 0.2 {
            say!("    note: about {:.0}% is fixed cost such as startup, which hides differences. Use a larger input", share.min(1.0) * 100.0);
        }
    }
    (rows, changed, marks)
}
