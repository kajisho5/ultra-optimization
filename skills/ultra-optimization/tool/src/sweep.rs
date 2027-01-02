//! 設定（最適化の強さ、バッファの大きさなど）を、AI を使わずに総当たりする。1 つずつ変えて競わせ、勝った値を残して次へ進む

use crate::conf::{self, Conf, Entry};
use crate::race::{Verdict, duel, wrong_setting};
use crate::run::{Scratch, program, weigh};
use crate::{flag, many, misuse, no_more_options, number, option, quiet, say};
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const HELP: &str = r#"Try every setting without an agent: change one at a time, race it, and keep the winner.

Usage:
  ultra sweep race.toml              sweep the settings of the last entry that is not broken
  ultra sweep race.toml --entry v2   sweep the settings of v2
  Also: --rounds N

Add to race.toml:
  build = ["cargo", "build", "--release", "--config", "profile.release.lto='{lto}'"]   # above the first table

  [[knob]]
  name = "lto"
  values = ["off", "thin", "fat"]    # the first one is what you use now

The value goes wherever {lto} stands: in build, or in the cmd of an entry (a buffer size, a number of threads, the
threshold between two ways). With build, the program named first in cmd is copied after each build, so it has to be one
file that runs from anywhere. Without build, only cmd changes. For steps such as PGO, let build call a script.

With goal = "size" at the top of race.toml and weigh or pack in the entry, the smallest one wins, whatever it does to the
speed. How much faster or slower it got stands next to it. At the same size, the faster one wins.

Six knobs with three values are 729 combinations, but 12 races one at a time. What only helps in combination can be
missed. At the end, every changed knob is put back once, and stays back if that is not slower (or larger).

A value that changes an answer, or does not build, is out. At the end, the winning values race the first ones directly, and
the last build is made with whichever won.

Exit codes: 0 done / 2 bad settings"#;

/// ビルドのコマンドを走らせる。失敗したら、最後の行を返す
pub fn make(base: &Path, build: &[String]) -> Result<(), String> {
    let _turn = quiet::wait(false);
    let done = Command::new(program(base, &build[0])).args(&build[1..]).current_dir(base).stdin(Stdio::null()).output();
    let done = done.map_err(|e| format!("cannot start {} ({e})", build[0]))?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr);
    // rustc の最後の行は、件数だけのことが多い。始めの error の行のほうが役に立つ
    let first = said.lines().find(|l| l.starts_with("error")).or_else(|| said.lines().rev().find(|l| !l.trim().is_empty()));
    Err(first.unwrap_or("the build failed").trim().into())
}

struct Sweep<'a> {
    conf: &'a Conf,
    at: usize,
    scratch: Scratch,
    made: usize,
}
impl Sweep<'_> {
    fn label(&self, chosen: &[usize]) -> String {
        self.conf.knobs.iter().zip(chosen).map(|(knob, &i)| format!("{}={}", knob.name, knob.values[i])).collect::<Vec<_>>().join(" ")
    }
    fn build(&self, chosen: &[usize]) -> Result<(), String> {
        let Some(build) = &self.conf.build else { return Ok(()) };
        make(&self.conf.base, &self.conf.fill(build, chosen))
    }
    /// この設定で作った実行ファイルを、次のビルドで消えない所へ写す
    fn entry(&mut self, chosen: &[usize]) -> Result<Entry, String> {
        self.build(chosen)?;
        let mut entry = self.conf.entries[self.at].map(|parts| self.conf.fill(parts, chosen));
        // 次のビルドで変わってしまうので、今のうちに量る
        entry.weight = Some(weigh(&self.conf.base, &entry.weigh)?);
        let from = program(&self.conf.base, &entry.cmd[0]);
        if self.conf.build.is_some() && from.is_file() {
            self.made += 1;
            let folder = self.scratch.at(&self.made.to_string());
            let to = folder.join(from.file_name().unwrap_or_default());
            fs::create_dir(&folder).and_then(|()| fs::copy(&from, &to)).map_err(|e| format!("cannot copy {} ({e})", from.display()))?;
            // 詰めるのと戻すのが同じプログラムなら、どちらも写しを使う
            let (old, new) = (entry.cmd[0].clone(), to.to_string_lossy().into_owned());
            match &mut entry.pack {
                Some(pack) if pack[0] != old => return Err(format!("pack and cmd have to start the same program, because only {old} is kept after a build")),
                Some(pack) => pack[0] = new.clone(),
                None => {}
            }
            entry.cmd[0] = new;
        }
        Ok(Entry { name: self.label(chosen), broken: false, ..entry })
    }
    /// 参照実装とわざと壊した実装に、`others` を足したもの
    fn with(&self, others: &[&Entry]) -> Conf {
        let first = vec![0; self.conf.knobs.len()];
        let mut conf = self.conf.clone();
        conf.entries = vec![];
        for (i, e) in self.conf.entries.iter().enumerate().filter(|(i, e)| *i == 0 || e.broken) {
            // 参照実装そのものを変えていくときは、最初の設定で作った写しを参照実装にする
            conf.entries.push(if i == self.at { others[0].clone() } else { e.map(|parts| self.conf.fill(parts, &first)) });
        }
        conf.entries[0].name = "(reference)".into();
        conf.entries.extend(others.iter().map(|&e| e.clone()));
        conf
    }
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let (name, rounds) = (option(&mut args, "--entry"), number::<usize>(&mut args, "--rounds"));
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("name one race.toml (format: ultra sweep --help)") };
    let conf = conf::load(Path::new(path)).unwrap_or_else(|e| wrong_setting(&e));
    let rounds = rounds.unwrap_or(conf.rounds);
    if rounds < 4 {
        wrong_setting("rounds must be 4 or more, or noise cannot be told from speed");
    }
    if conf.knobs.is_empty() {
        wrong_setting("there is no [[knob]] (see ultra sweep --help)");
    }
    let at = match &name {
        Some(name) => conf.entries.iter().position(|e| e.name == *name && !e.broken).unwrap_or_else(|| wrong_setting(&format!("--entry {name}: no such entry"))),
        None => conf.entries.iter().rposition(|e| !e.broken).unwrap_or(0),
    };
    let mut sweep = Sweep { conf: &conf, at, scratch: Scratch::on(std::env::temp_dir()), made: 0 };

    let start = vec![0; conf.knobs.len()];
    let first = sweep.entry(&start).unwrap_or_else(|e| wrong_setting(&format!("the first values do not build: {e}")));
    let (mut best, mut chosen) = (first.clone(), start.clone());
    let mut tried = 1;
    for (k, knob) in conf.knobs.iter().enumerate() {
        say!("\n== {} (now {})", knob.name, knob.values[chosen[k]]);
        let mut rivals = vec![];
        for value in (0..knob.values.len()).filter(|&value| value != chosen[k]) {
            let mut other = chosen.clone();
            other[k] = value;
            tried += 1;
            match sweep.entry(&other) {
                Ok(entry) => rivals.push((other, entry)),
                Err(why) => say!("  {}={}: does not build ({why})", knob.name, knob.values[value]),
            }
        }
        if rivals.is_empty() {
            continue;
        }
        let names: Vec<String> = rivals.iter().map(|(_, e)| e.name.clone()).collect();
        let field: Vec<&Entry> = [&first, &best].into_iter().take(if best.name == first.name { 1 } else { 2 }).chain(rivals.iter().map(|(_, e)| e)).collect();
        let verdicts = duel(sweep.with(&field), &best.name, &names, rounds);
        for Verdict { name, wrong, .. } in &verdicts {
            if let Some(wrong) = wrong {
                say!("  {name}: disqualified, {wrong}");
            }
        }
        let won = verdicts.iter().enumerate().filter(|(_, v)| v.wins()).max_by(|a, b| a.1.smaller.total_cmp(&b.1.smaller).then(a.1.gain.total_cmp(&b.1.gain)));
        if let Some((i, verdict)) = won {
            let (other, entry) = rivals.swap_remove(i);
            say!("  -> {}={}, {}", knob.name, knob.values[other[k]], verdict.how(conf.smallest));
            (chosen, best) = (other, entry);
        } else {
            say!("  -> stays {}", knob.values[chosen[k]]);
        }
    }

    // 変えた設定を 1 つずつ戻し、遅くならなければ戻したままにする
    let changed: Vec<usize> = (0..chosen.len()).filter(|&k| chosen[k] != 0).collect();
    if changed.len() > 1 {
        say!("\n== is every change needed?");
        for k in changed {
            let mut other = chosen.clone();
            other[k] = 0;
            tried += 1;
            let Ok(entry) = sweep.entry(&other) else { continue };
            let verdict = duel(sweep.with(&[&first, &best, &entry]), &best.name, std::slice::from_ref(&entry.name), rounds);
            if verdict[0].wins() || verdict[0].word == "no difference" {
                say!("  -> {} goes back to {}", conf.knobs[k].name, conf.knobs[k].values[0]);
                (chosen, best) = (other, entry);
            }
        }
    }
    // 1 つずつの勝ちが偶然だったこともある。始めの設定と直接競わせて、勝たなければ始めの設定に戻す
    let gain = if best.name == first.name { None } else { duel(sweep.with(&[&first, &best]), &first.name, std::slice::from_ref(&best.name), rounds).pop() };
    let gain = gain.filter(Verdict::wins);
    if let Err(e) = sweep.build(if gain.is_some() { &chosen } else { &start }) {
        misuse(&format!("the last build failed: {e}"));
    }
    say!("\n{} tried.", many(tried, "setting"));
    match gain {
        Some(verdict) => say!("Use {} ({}{})", best.name, verdict.how(conf.smallest), if conf.smallest { "" } else { ", faster" }),
        None => say!("Keep {}: nothing was {}", first.name, if conf.smallest { "smaller" } else { "clearly faster" }),
    }
    0
}
