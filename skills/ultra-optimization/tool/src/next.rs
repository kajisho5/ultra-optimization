//! 次に試す変更を、まとめて出す。順番はツールが決め、一覧は見せない。AI の好みで選ばせないため
//!
//! 変更ごとにフォルダを 1 つ作り、今の 1 位の写しを入れておく。AI はそこに 1 つずつ変更を書き、採否は競走で決める

use crate::conf::{self, Conf, Entry};
use crate::race::{Probe, duel, probe, wrong_setting};
use crate::run::program;
use crate::sweep::make;
use crate::{flag, many, misuse, no_more_options, number, option, say};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const HELP: &str = r#"Hand out the next changes to try, likely ones first, a round at a time. You write them, the race decides.

Usage:
  ultra next race.toml                    show what to do now: first the facts to answer, then a round of changes
  ultra next race.toml --facts facts.txt  the facts, one line each: "sorts: no, the only order is that of the input".
                                          A "no" rules out the changes that need it, a "yes" moves others forward
  ultra next race.toml --judge            build and race the whole round, record it, and show the next one
  ultra next race.toml --all              go on after a round that brought nothing, until every change was tried
  ultra next race.toml --report           what won, what lost, what did not apply and why, and what was not tried
  Also: --rounds N (of timing), --batch N (changes in a round, default 6)

Add to race.toml, above the first table:
  source = ["main.rs"]                    # the files and folders that a change may touch
  build = ["rustc", "-O", "-o", "{dir}/main", "{dir}/main.rs"]     # leave it out if nothing has to be built
and in the reference:
  cmd = ["{dir}/main", "{in}", "{out}"]
{dir} is the folder of race.toml for the reference, and moves/1-threads and the like for a change. For cargo:
source = ["Cargo.toml", "Cargo.lock", "src"], build = ["cargo", "build", "--release", "--manifest-path", "{dir}/Cargo.toml"],
cmd = ["{dir}/target/release/name", ...].

Each change gets a folder with a copy of the best so far. Make that one change there, and nothing else. If it does not
apply, leave the code alone and write why into none.txt in that folder, with a line copied from the code that shows it.
A guess about the gain is refused: only the race can tell. A change that comes with a
part has a tested piece of code in its folder (Rust only).

The fastest one is the best from then on. The others that were faster come up again on top of it, so do those that were
wrong, once. Those that did not help get one more try at the very end, if something else has won since. A round without a winner is the end,
unless most of it did not apply.

The record is written beside race.toml, as race.moves. How often each change won, on this computer, is kept in
~/.local/share/ultra-optimization/moves.tsv and moves the likely ones forward. It holds no names, paths or code, and is
not sent anywhere. ULTRA_MOVES=<file> puts it elsewhere, ULTRA_MOVES= (empty) turns it off.

Exit codes: 0 there is something to do / 1 refused, something is missing / 2 bad settings / 3 done"#;

const FACT: &str = "(fact)";
const MOVES: &str = include_str!("../../references/moves.md");
/// 検査済みの部品。候補のフォルダへ写す
const PARTS: [(&str, &str); 3] = [("near", include_str!("../../parts/near.rs")), ("threads", include_str!("../../parts/threads.rs")), ("numbers", include_str!("../../parts/numbers.rs"))];

struct Move {
    id: &'static str,
    title: &'static str,
    /// 効いたときの大きさ、当てはまりやすさ、作る手間（1〜5）
    numbers: [f64; 3],
    /// 1 計算の量を減らす、2 スレッド、3 並べ方、4 1 回ごとの計算を軽くする
    kind: u8,
    act: &'static str,
    skip: &'static str,
    /// この事実がなければ、当てはまらない
    needs: &'static str,
    /// この事実があれば、先に試す
    hit: &'static str,
    part: &'static str,
    /// 当てはまらない理由が、コードの外にありうる（使ってよいライブラリの決まりなど）
    outside: bool,
    #[cfg(test)]
    from: Vec<&'static str>,
}

fn moves() -> Vec<Move> {
    let body = MOVES.split("\n## Not moves").next().unwrap_or_default();
    let one = |part: &'static str| {
        let (head, rest) = part.split_once('\n').unwrap_or((part, ""));
        let (id, title) = head.split_once(" | ").unwrap_or((head, ""));
        let line = |name: &str| rest.lines().find_map(|l| l.strip_prefix("- ")?.strip_prefix(name)?.strip_prefix(": ")).unwrap_or_default();
        let mut numbers = line("numbers").split(' ').map(|n| n.parse().unwrap_or(1.0));
        Move {
            id,
            title,
            numbers: [(); 3].map(|()| numbers.next().unwrap_or(1.0)),
            kind: line("kind").parse().unwrap_or(4),
            act: line("do"),
            skip: line("skip when"),
            needs: line("needs"),
            hit: line("hit"),
            part: line("part"),
            outside: line("outside") == "yes",
            #[cfg(test)]
            from: line("from").split(' ').filter(|w| !w.is_empty()).collect(),
        }
    };
    body.split("\n## ").skip(1).map(one).collect()
}

/// 始めに 1 回だけ要る事実。`(名前, 問い)`
fn facts() -> Vec<(&'static str, &'static str)> {
    MOVES.lines().filter_map(|l| l.strip_prefix("- fact ")?.split_once(": ")).collect()
}
/// 測って分かる事実。分からないものは入れない
fn measured(seen: &Probe) -> Vec<(&'static str, bool, String)> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut all = vec![("long", cores > 1 && seen.seconds > 0.001, format!("one run takes {:.1} ms, and there are {cores} cores", seen.seconds * 1000.0))];
    if let Some(cpu) = seen.cpu {
        let waits = seen.seconds > cpu * 1.3 && seen.seconds - cpu > 0.01;
        all.push(("waits", waits, format!("{:.1} ms of CPU time in {:.1} ms", cpu * 1000.0, seen.seconds * 1000.0)));
    }
    // 伸びが小さくても、近くの項目を何度も見るループはありうる。そのときは no とせずに聞く
    if let Some(growth) = seen.growth.filter(|growth| *growth > 2.8) {
        all.push(("pairs", true, format!("twice the input takes {growth:.1} times as long")));
    }
    all
}
/// `名前: yes か no、そう言える根拠` を読む。`known` は測った事実。1 つでも抜けていたり、根拠がなかったりすれば、足りないものを返す
fn answers(text: &str, known: &[Step]) -> Result<Vec<Step>, String> {
    let (mut all, mut bad) = (vec![], vec![]);
    for (name, question) in facts().into_iter().filter(|(name, _)| !known.iter().any(|s| s.id == FACT && s.entry == *name)) {
        let said = text.lines().find_map(|l| l.trim().trim_start_matches("- ").strip_prefix(name)?.trim_start().strip_prefix(':')).unwrap_or_default().trim();
        let cut = said.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(said.len());
        let (word, why) = (said[..cut].to_lowercase(), said[cut..].trim_matches(|c: char| !c.is_alphanumeric()));
        if !["yes", "no"].contains(&&*word) || (word == "no" && why.chars().count() < 10) {
            bad.push(format!("  {name}: {question}"));
        }
        all.push(Step::new(FACT, &word, name, why));
    }
    if bad.is_empty() { Ok(all) } else { Err(bad.join("\n")) }
}

/// 記録の 1 行。手・結果・候補のフォルダ・倍率・覚え書き
///
/// 結果は、given（渡した）、faster（新しい 1 位）、later（1 位ではないが速かった）、no difference、slower、mixed、wrong、none（当てはまらない）
#[derive(Clone)]
struct Step {
    id: String,
    word: String,
    entry: String,
    gain: f64,
    note: String,
}
impl Step {
    fn new(id: &str, word: &str, entry: &str, note: &str) -> Self {
        Step { id: id.into(), word: word.into(), entry: entry.into(), gain: 1.0, note: note.into() }
    }
}
fn read(path: &Path) -> Vec<Step> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => misuse(&format!("cannot read {} ({e})", path.display())),
    };
    let step = |line: &str| {
        let mut parts = line.split('\t').map(String::from);
        Some(Step { id: parts.next()?, word: parts.next()?, entry: parts.next()?, gain: parts.next()?.parse().ok()?, note: parts.next()? })
    };
    text.lines().map(|line| step(line).unwrap_or_else(|| misuse(&format!("{} is damaged at: {line}", path.display())))).collect()
}
fn append(path: &Path, text: &str) -> std::io::Result<()> {
    OpenOptions::new().create(true).append(true).open(path)?.write_all(text.as_bytes())
}
fn line(step: &Step) -> String {
    let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    format!("{}\t{}\t{}\t{:.3}\t{}\n", step.id, step.word, clean(&step.entry), step.gain, clean(&step.note))
}

/// この計算機での、手ごとの勝ち負けの置き場
fn home() -> Option<PathBuf> {
    if let Some(set) = std::env::var_os("ULTRA_MOVES") {
        return Some(PathBuf::from(set)).filter(|p| !p.as_os_str().is_empty());
    }
    let data = std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()).map(PathBuf::from);
    let data = data.or_else(|| Some(PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?).join(".local/share")))?;
    Some(data.join("ultra-optimization/moves.tsv"))
}
/// 手ごとの `(勝った回数, 試した回数)`
fn past(id: &str, lines: &str) -> (f64, f64) {
    let words = lines.lines().filter_map(|l| l.split_once('\t')).filter(|(name, _)| *name == id).map(|(_, word)| word);
    words.fold((0.0, 0.0), |(won, all), word| (won + f64::from(u8::from(["faster", "later"].contains(&word))), all + 1.0))
}

/// 事実が、この手を指しているか
fn hits(m: &Move, steps: &[Step]) -> bool {
    steps.iter().any(|s| s.id == FACT && s.entry == m.hit && s.word == "yes")
}
/// 見込み。効いたときの大きさ × 当てはまりやすさ ÷ 手間。最初の見積もりは、3 回試したのと同じ重みとみなす
fn score(m: &Move, sure: bool, lines: &str) -> f64 {
    let [gain, fit, cost] = m.numbers;
    let (won, all) = past(m.id, lines);
    gain * (if sure { 5.0 } else { fit } / 5.0 * 3.0 + won) / (3.0 + all) / cost
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Turn {
    /// 今の 1 位の上で、もう一度試す
    Again,
    Fresh,
    /// 速くならなかった後に、ほかが勝った。新しいものを全部試した後で、もう一度
    Late,
    Closed,
}
fn turn(m: &Move, steps: &[Step]) -> Turn {
    if steps.iter().any(|s| s.id == FACT && s.entry == m.needs && s.word == "no") {
        return Turn::Closed;
    }
    let mine: Vec<usize> = (0..steps.len()).filter(|&i| steps[i].id == m.id && steps[i].word != "given").collect();
    let Some(&last) = mine.last() else { return Turn::Fresh };
    let once = mine.iter().filter(|&&i| steps[i].word == steps[last].word).count() == 1;
    let again = mine.iter().filter(|&&i| ["no difference", "slower", "mixed"].contains(&&*steps[i].word)).count() == 1;
    let won_since = steps[last..].iter().any(|s| s.word == "faster" && s.id != m.id);
    match &*steps[last].word {
        "later" => Turn::Again,
        "wrong" if once => Turn::Again,
        // 2 つのコアに分ける変更のように、周りが変わると効きはじめるものがある
        "no difference" | "slower" | "mixed" if again && won_since => Turn::Late,
        _ => Turn::Closed,
    }
}
/// 残りの手を、試す順に並べる。もう一度試すもの、事実が指すもの、種類、見込みの順
fn queue<'a>(all: &'a [Move], steps: &[Step], lines: &str) -> Vec<&'a Move> {
    let mut left: Vec<(Turn, bool, u8, f64, &Move)> = all.iter().map(|m| (turn(m, steps), !hits(m, steps), m.kind, score(m, hits(m, steps), lines), m)).filter(|x| x.0 != Turn::Closed).collect();
    let place = |x: &(Turn, bool, u8, f64, &Move)| (x.0, x.1, if x.1 { x.2 } else { 0 });
    left.sort_by(|a, b| place(a).cmp(&place(b)).then(b.3.total_cmp(&a.3)));
    left.into_iter().map(|x| x.4).collect()
}
/// 渡したまま、結果の出ていないもの
fn open(steps: &[Step]) -> Vec<&Step> {
    steps.iter().filter(|s| s.word == "given" && !steps.iter().any(|t| t.entry == s.entry && t.word != "given")).collect()
}
/// 今の 1 位のフォルダ
fn best(steps: &[Step]) -> &str {
    steps.iter().rev().find(|s| s.word == "faster").map_or(".", |s| &s.entry)
}
fn round(steps: &[Step]) -> usize {
    steps.iter().rev().find(|s| s.word == "given").and_then(|s| s.entry.strip_prefix("moves/")?.split('-').next()?.parse().ok()).unwrap_or(0)
}

/// フォルダの中も含めて、ファイルを 1 つずつ `(場所, 中身)` にする
fn files(folder: &Path, source: &[String]) -> std::io::Result<Vec<(PathBuf, Vec<u8>)>> {
    fn walk(path: &Path, short: &Path, all: &mut Vec<(PathBuf, Vec<u8>)>) -> std::io::Result<()> {
        if !path.is_dir() {
            all.push((short.into(), fs::read(path)?));
            return Ok(());
        }
        let mut names = fs::read_dir(path)?.map(|item| Ok(item?.file_name())).collect::<std::io::Result<Vec<_>>>()?;
        names.sort_unstable();
        names.iter().try_for_each(|name| walk(&path.join(name), &short.join(name), all))
    }
    let mut all = vec![];
    source.iter().try_for_each(|name| walk(&folder.join(name), Path::new(name), &mut all))?;
    Ok(all)
}
/// Rust のコードのあるフォルダ。部品は、そこに置く
fn rust(all: &[(PathBuf, Vec<u8>)]) -> Option<&Path> {
    let mut code = all.iter().map(|(path, _)| path).filter(|p| p.extension().is_some_and(|e| e == "rs"));
    let first = code.clone().find(|p| p.ends_with("main.rs") || p.ends_with("lib.rs")).or_else(|| code.next())?;
    first.parent()
}
/// 「当てはまらない」の理由に足りないもの。効き目の予想は、理由にならない。コードの 1 行を写してあれば、見て書いたと分かる
fn weak(why: &str, code: &[(PathBuf, Vec<u8>)], outside: bool) -> Option<String> {
    let low = why.to_lowercase();
    if low.split_whitespace().collect::<String>().chars().count() < 15 {
        return Some("none.txt has to say why, and copy a line of the code that shows it".into());
    }
    let words = |text: &str| text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let said = format!(" {} ", words(&low));
    if let Some(guess) = ["expected to", "probably", "likely", "unlikely", "perhaps", "presumably", "not measured", "below the noise", "saving is small", "gain is small"].iter().find(|g| said.contains(&format!(" {g} "))) {
        return Some(format!("\"{guess}\" is a guess about the gain. If the change can be made, make it, and the race will tell"));
    }
    // 空白の違いは見ない。短すぎる行（かっこだけなど）は、写しても何も示さない
    let flat = |text: &str| text.split_whitespace().collect::<String>();
    let all = flat(why);
    let quoted = code.iter().flat_map(|(_, text)| String::from_utf8_lossy(text).lines().map(flat).collect::<Vec<_>>()).any(|line| line.len() >= 12 && all.contains(&line));
    (!quoted && !outside).then(|| "copy the line of the code that shows it into none.txt, as it is".into())
}
/// 元にない行が、いくつあるか
fn changed(old: &[(PathBuf, Vec<u8>)], new: &[(PathBuf, Vec<u8>)]) -> usize {
    let mut have: HashMap<&[u8], usize> = HashMap::new();
    old.iter().flat_map(|(_, text)| text.split(|&b| b == b'\n')).for_each(|l| *have.entry(l).or_default() += 1);
    let lines = new.iter().flat_map(|(_, text)| text.split(|&b| b == b'\n'));
    lines.filter(|l| have.get_mut(l).is_none_or(|n| if *n > 0 { *n -= 1; false } else { true })).count()
}

struct Work {
    conf: Conf,
    path: String,
    record: PathBuf,
    all: Vec<Move>,
    steps: Vec<Step>,
    lines: String,
    batch: usize,
}
impl Work {
    fn keep(&mut self, new: Vec<Step>) {
        let text: String = new.iter().map(line).collect();
        append(&self.record, &text).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", self.record.display())));
        self.steps.extend(new);
    }
    fn source(&self, folder: &str) -> Vec<(PathBuf, Vec<u8>)> {
        files(&self.conf.base.join(folder), &self.conf.source).unwrap_or_else(|e| wrong_setting(&format!("cannot read the source in {folder} ({e})")))
    }
    fn build(&self, folder: &str) -> Result<(), String> {
        let Some(build) = &self.conf.build else { return Ok(()) };
        let build: Vec<String> = build.iter().map(|part| part.replace("{dir}", folder)).collect();
        make(&self.conf.base, &self.conf.fill(&build, &vec![0; self.conf.knobs.len()]))
    }

    /// 参照実装の写しを新しいフォルダで作ってみて、`cmd` が走らせるものが、本当にそこにできるか確かめる。
    /// 別の所にある実行ファイルを走らせていると、何を書いても「差なし」になる
    fn rehearse(&self) {
        let name = "moves/0-check";
        let folder = self.conf.base.join(name);
        let _ = fs::remove_dir_all(&folder);
        for (path, text) in self.source(".") {
            let to = folder.join(path);
            to.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&to, text)).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", to.display())));
        }
        let made = self.build(name);
        let missing = self.conf.entries[0].cmd.iter().find(|part| part.starts_with("{dir}/") && !self.conf.base.join(part.replace("{dir}", name)).exists());
        let _ = fs::remove_dir_all(&folder);
        if let Err(why) = made {
            wrong_setting(&format!("a copy of source does not build in a folder of its own: {why}. Is something missing in source?"));
        }
        if let Some(part) = missing {
            wrong_setting(&format!("the reference runs {part}, but build does not make it from source. Its cmd has to run what build makes, or every change would race a copy of the reference. Leave the reference where source names it; it needs no folder of its own"));
        }
    }

    /// 参照実装を測り、測れなかった事実を聞く
    fn ask(&mut self) -> u8 {
        if !self.steps.iter().any(|s| s.id == FACT) {
            let extra: Vec<&str> = self.conf.entries.iter().skip(1).filter(|e| !e.broken).map(|e| &*e.name).collect();
            if !extra.is_empty() {
                say!("Refused: race.toml holds candidates already ({}). Start from the reference: take them out, and do not write a faster version yet.", extra.join(", "));
                return 1;
            }
            self.rehearse();
            self.build(".").unwrap_or_else(|why| wrong_setting(&format!("the reference does not build: {why}")));
            let mut conf = self.conf.clone();
            conf.settle();
            let seen = measured(&probe(conf));
            self.keep(seen.iter().map(|(name, yes, why)| Step::new(FACT, if *yes { "yes" } else { "no" }, name, why)).collect());
        }
        let known: Vec<&Step> = self.steps.iter().filter(|s| s.id == FACT).collect();
        say!("Measured on the reference:");
        known.iter().for_each(|s| say!("  {}: {}, {}", s.entry, s.word, s.note));
        say!("\nNow the other facts, about the reference as it is. Do not write a faster version yet. Put one line for each into a file:");
        say!("  <name>: yes   or   <name>: no, <what in the code shows it>\n");
        facts().iter().filter(|(name, _)| !known.iter().any(|s| s.entry == *name)).for_each(|(name, question)| say!("  {name}: {question}"));
        say!("\nThen: ultra next {} --facts <file>", self.path);
        0
    }

    /// 次のまとまりのフォルダを作る
    fn hand_out(&mut self, next: &[&str]) {
        let number = round(&self.steps) + 1;
        let from = best(&self.steps).to_string();
        let source = self.source(&from);
        let place = rust(&source).map(Path::to_path_buf);
        let mut new = vec![];
        for m in next.iter().filter_map(|id| self.all.iter().find(|m| m.id == *id)) {
            let name = format!("moves/{number}-{}", m.id);
            let folder = self.conf.base.join(&name);
            let put = |path: &Path, text: &[u8]| {
                let to = folder.join(path);
                to.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&to, text)).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", to.display())));
            };
            source.iter().for_each(|(path, text)| put(path, text));
            for (part, text) in PARTS {
                let Some(short) = place.as_ref().map(|place| place.join(format!("{part}.rs"))) else { continue };
                // 前の候補が使った部品は、1 位と一緒に引き継ぐ
                let used = from != "." && self.conf.base.join(&from).join(&short).is_file() && !source.iter().any(|(path, _)| *path == short);
                if m.part == part || used {
                    put(&short, text.as_bytes());
                }
            }
            new.push(Step::new(m.id, "given", &name, &format!("from {from}")));
        }
        self.keep(new);
    }

    fn show(&mut self, go_on: bool) -> u8 {
        if facts().iter().any(|(name, _)| !self.steps.iter().any(|s| s.id == FACT && s.entry == *name)) {
            return self.ask();
        }
        if open(&self.steps).is_empty() {
            let last = round(&self.steps);
            let mine: Vec<&Step> = self.steps.iter().filter(|s| s.word != "given" && s.entry.starts_with(&format!("moves/{last}-"))).collect();
            // 半分も競わせていないまとまりは、終わりの理由にしない。「当てはまらない」と書くだけで終えられてしまうため
            let dry = last > 0 && !mine.iter().any(|s| s.word == "faster") && mine.iter().filter(|s| s.word != "none").count() * 2 >= mine.len();
            let mut left: Vec<&Move> = queue(&self.all, &self.steps, &self.lines);
            let count = left.len();
            if dry && !go_on {
                // 間違えたものの直しと、周りが変わったものの再挑戦は、終わる前に済ませる
                left.retain(|m| turn(m, &self.steps) != Turn::Fresh);
            }
            if left.is_empty() {
                say!("Done: {}. The best is {}", if count == 0 { "everything was tried".into() } else { format!("round {last} brought nothing. Not tried: {}", many(count, "change")) }, self.name(best(&self.steps)));
                say!("What won, and what was not tried: ultra next {} --report{}", self.path, if count == 0 { "" } else { ". To try the rest as well: --all" });
                return 3;
            }
            let next: Vec<&'static str> = left.iter().take(self.batch).map(|m| m.id).collect();
            self.hand_out(&next);
        }
        let now = open(&self.steps);
        say!("Round {}, {}. Each folder holds a copy of the best so far ({}).", round(&self.steps), many(now.len(), "change"), self.name(best(&self.steps)));
        say!("Write every one, each in its own folder: exactly that change, nothing else, however clear a better idea looks.\n");
        for step in &now {
            let Some(m) = self.all.iter().find(|m| m.id == step.id) else { continue };
            say!("{}: {}", step.entry, m.title);
            say!("  do:   {}", m.act);
            say!("  not if: {}", m.skip);
            if self.conf.base.join(&step.entry).is_dir() && !m.part.is_empty() && rust(&self.source(&step.entry)).is_some() {
                say!("  part: {}.rs lies beside the code, tested. Its first lines show how to use it. Connect it instead of writing your own", m.part);
            }
            if let Some(old) = self.steps.iter().rev().find(|s| s.id == step.id && s.word != "given") {
                say!("  before: {} in {}{}", if old.word == "later" { "faster" } else { &old.word }, old.entry, if old.note.is_empty() { String::new() } else { format!(" ({})", old.note) });
            }
        }
        say!("\nIf one does not apply, leave its code alone and write why into none.txt in its folder, with a line copied from the code that shows it. \"It will not gain much\" is no reason.");
        say!("Do not time anything yourself. When all are written: ultra next {} --judge", self.path);
        0
    }
    fn name(&self, folder: &str) -> String {
        if folder == "." { format!("the reference, {}", self.conf.entries[0].name) } else { folder.into() }
    }

    /// 渡したものを全部作って、競わせる
    fn judge(&mut self, rounds: usize, home: Option<PathBuf>) -> u8 {
        let now: Vec<Step> = open(&self.steps).into_iter().cloned().collect();
        if now.is_empty() {
            return self.show(false);
        }
        let top = best(&self.steps).to_string();
        // 部品は、置いただけでは変更に数えない
        let code = |folder: &str| self.source(folder).into_iter().filter(|(_, text)| !PARTS.iter().any(|(_, part)| part.as_bytes() == text)).collect::<Vec<_>>();
        let old = code(&top);
        let (mut missing, mut new, mut racers, mut seen) = (vec![], vec![], vec![], vec![]);
        for step in &now {
            let folder = self.conf.base.join(&step.entry);
            let text = code(&step.entry);
            if let Ok(why) = fs::read_to_string(folder.join("none.txt")) {
                let outside = self.all.iter().any(|m| m.id == step.id && m.outside);
                if let Some(lack) = weak(&why, &text, outside) {
                    missing.push(format!("{}: {lack}", step.entry));
                }
                new.push(Step::new(&step.id, "none", &step.entry, &why));
            } else if text == old {
                missing.push(format!("{}: nothing has changed yet, and there is no none.txt", step.entry));
            } else if let Some((twin, _)) = seen.iter().find(|(_, other)| *other == text) {
                missing.push(format!("{}: the same code as in {twin}", step.entry));
            } else {
                racers.push((step.clone(), changed(&old, &text)));
                seen.push((step.entry.clone(), text));
            }
        }
        if !missing.is_empty() {
            say!("Not ready:");
            missing.iter().for_each(|why| say!("  {why}"));
            return 1;
        }
        let wrong = |step: &Step, why: &str| Step::new(&step.id, "wrong", &step.entry, why);
        let mut ready = vec![];
        for (step, lines) in racers {
            match self.build(&step.entry) {
                Ok(()) => ready.push((step, lines)),
                Err(why) => new.push(wrong(&step, &format!("does not build: {why}"))),
            }
        }
        if !ready.is_empty() {
            let mut conf = self.conf.clone();
            let first = conf.entries[0].clone();
            let at = |folder: &str| Entry { name: folder.into(), broken: false, ..first.map(|parts| parts.iter().map(|part| part.replace("{dir}", folder)).collect()) };
            // 前の候補の実行ファイルは、消してあることもある
            if top != "." {
                self.build(&top).unwrap_or_else(|why| wrong_setting(&format!("{top} does not build any more: {why}")));
                conf.entries.push(at(&top));
            }
            conf.entries.extend(ready.iter().map(|(step, _)| at(&step.entry)));
            conf.settle();
            let missing = conf.entries.iter().find(|e| e.cmd[0].contains('/') && !program(&conf.base, &e.cmd[0]).exists());
            if let Some(entry) = missing {
                wrong_setting(&format!("{}: there is no {} after the build", entry.name, entry.cmd[0]));
            }
            let names: Vec<String> = ready.iter().map(|(step, _)| step.entry.clone()).collect();
            let verdicts = duel(conf, if top == "." { &first.name } else { &top }, &names, rounds);
            let won = verdicts.iter().filter(|v| v.word == "faster").max_by(|a, b| a.gain.total_cmp(&b.gain)).map(|v| v.name.clone());
            let mut middle: Vec<usize> = ready.iter().map(|(_, lines)| *lines).collect();
            middle.sort_unstable();
            let much = 40.max(middle[middle.len() / 2] * 3);
            for ((step, lines), v) in ready.iter().zip(verdicts) {
                if let Some(why) = v.wrong {
                    new.push(wrong(step, &why));
                    continue;
                }
                let word = if v.word == "faster" && won.as_ref() != Some(&v.name) { "later" } else { v.word };
                let note = format!("{} changed{}", many(*lines, "line"), if *lines > much { ", far more than the others: is it really one change?" } else { "" });
                new.push(Step { gain: v.gain, ..Step::new(&step.id, word, &step.entry, &note) });
            }
        }
        // 手元の傾向は、あれば助かるだけのもの。書けなくても仕事は止めない
        if let Some(home) = home {
            let text: String = new.iter().filter(|s| s.word != "wrong").map(|s| format!("{}\t{}\n", s.id, s.word)).collect();
            let _ = home.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| append(&home, &text));
        }
        say!("\nRound {}", round(&self.steps));
        // 1 位を最後に書く。後から勝ったものとして、ほかの手をもう一度出せるように
        new.sort_by_key(|s| s.word == "faster");
        for s in new.iter().rev() {
            say!("  {}: {}", s.entry, match &*s.word {
                "faster" => format!("{:.2}x, the best now ({})", s.gain, s.note),
                "later" => format!("{:.2}x, faster too. It comes up again on top of the new best ({})", s.gain, s.note),
                "none" => "does not apply".into(),
                "wrong" => format!("wrong, {}", s.note),
                "mixed" => "faster in some cases, slower in others".into(),
                word => word.into(),
            });
        }
        say!("");
        self.keep(new);
        // 順番は、始めに読んだ傾向のまま決める
        self.show(false)
    }

    fn report(&self) {
        let title = |id: &str| self.all.iter().find(|m| m.id == id).map_or("", |m| m.title);
        let last = |m: &Move| self.steps.iter().rev().find(|s| s.id == m.id && s.word != "given");
        let won: Vec<&Step> = self.steps.iter().filter(|s| s.word == "faster").collect();
        say!("Best: {} ({:.2}x the reference, multiplied up)", self.name(best(&self.steps)), won.iter().map(|s| s.gain).product::<f64>());
        say!("Won: {}", won.len());
        won.iter().for_each(|s| say!("  {:.2}x  {} ({})", s.gain, title(&s.id), s.entry));
        for (name, words) in [("Tried, not kept", &["later", "no difference", "slower", "mixed", "wrong"][..]), ("Did not apply", &["none"][..])] {
            let list: Vec<_> = self.all.iter().filter_map(|m| Some((m, last(m)?))).filter(|(_, s)| words.contains(&&*s.word)).collect();
            say!("{name}: {}", list.len());
            list.iter().for_each(|(m, s)| say!("  {} ({}{}{})", m.title, if s.word == "later" { "faster, but not on top of the best yet" } else { &s.word }, if s.note.is_empty() { "" } else { ", " }, s.note.trim()));
        }
        let no = |m: &&Move| self.steps.iter().any(|s| s.id == FACT && s.entry == m.needs && s.word == "no");
        let out: Vec<_> = self.all.iter().filter(no).map(|m| m.title).collect();
        say!("Ruled out by the facts: {}{}", out.len(), if out.is_empty() { String::new() } else { format!("\n  {}", out.join("; ")) });
        self.steps.iter().filter(|s| s.id == FACT && s.word == "no").for_each(|s| say!("  {}: no, {}", s.entry, s.note));
        let left: Vec<_> = self.all.iter().filter(|m| !no(m) && last(m).is_none()).map(|m| m.title).collect();
        say!("Not tried: {}{}", left.len(), if left.is_empty() { String::new() } else { format!("\n  {}", left.join("; ")) });
    }
}

/// `ultra race` の後に、次にすることを見せる。設定に source がなければ、この仕組みを使わない人なので、邪魔をしない
pub fn hint(path: &str, conf: &Conf) {
    if !conf.source.is_empty() {
        say!("\nNext: ultra next {path}");
    }
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let known = option(&mut args, "--facts");
    let (judge, report, go_on) = (flag(&mut args, "--judge"), flag(&mut args, "--report"), flag(&mut args, "--all"));
    let (rounds, batch) = (number::<usize>(&mut args, "--rounds"), number::<usize>(&mut args, "--batch"));
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("name one race.toml (help: ultra next --help)") };
    if [known.is_some(), judge, report, go_on].into_iter().filter(|&is| is).count() > 1 {
        misuse("use one of --facts, --judge, --all and --report at a time");
    }
    let conf = conf::load(Path::new(path)).unwrap_or_else(|e| wrong_setting(&e));
    if conf.smallest {
        wrong_setting("ultra next only hands out changes for speed, so it does not go with goal = \"size\". For size, see \"Smaller\" in references/ideas.md, and ultra sweep");
    }
    if conf.source.is_empty() || !conf.entries[0].cmd.iter().any(|part| part.contains("{dir}")) {
        wrong_setting("ultra next needs source = [...] at the top, and {dir} in the cmd of the reference (see ultra next --help)");
    }
    if conf.source.iter().any(|name| !Path::new(name).components().all(|c| matches!(c, std::path::Component::Normal(_)))) {
        wrong_setting("source takes names inside the folder of race.toml, without .. or a leading /");
    }
    if conf.build.as_ref().is_some_and(|build| !build.iter().any(|part| part.contains("{dir}"))) {
        wrong_setting("build needs {dir}, or it builds the same code for every change (see ultra next --help)");
    }
    let rounds = rounds.unwrap_or(conf.rounds);
    if rounds < 4 || batch == Some(0) {
        wrong_setting("rounds must be 4 or more, or noise cannot be told from speed, and batch 1 or more");
    }
    let record = Path::new(path).with_extension("moves");
    let home = home();
    let lines = home.as_ref().and_then(|h| fs::read_to_string(h).ok()).unwrap_or_default();
    let steps = read(&record);
    let mut work = Work { conf, path: path.clone(), record, all: moves(), steps, lines, batch: batch.unwrap_or(6) };
    if report {
        work.report();
        return 0;
    }
    if let Some(file) = known {
        if !work.steps.iter().any(|s| s.id == FACT) {
            say!("First: ultra next {path}. It measures the reference and says which facts it needs");
            return 1;
        }
        let text = fs::read_to_string(&file).unwrap_or_else(|e| misuse(&format!("cannot read the facts {file} ({e})")));
        match answers(&text, &work.steps) {
            Ok(new) if new.is_empty() => wrong_setting("the facts are answered already"),
            Ok(new) => work.keep(new),
            Err(missing) => {
                say!("Refused: these need \"yes\", or \"no\" and what shows it:\n{missing}");
                return 1;
            }
        }
    }
    if judge { work.judge(rounds, home) } else { work.show(go_on) }
}

#[cfg(test)]
mod tests {
    use super::{FACT, Step, Turn, changed, moves, queue, turn};

    fn step(id: &str, word: &str) -> Step {
        Step::new(id, word, "e", "")
    }
    /// `yes` の事実だけがあるプログラム
    fn program(yes: &str) -> Vec<Step> {
        super::facts().iter().map(|(name, _)| Step::new(FACT, if yes.split(' ').any(|y| y == *name) { "yes" } else { "no" }, name, "")).collect()
    }

    /// 全部の項目が、手か、手にしないものの、どちらか 1 つにだけ入っている
    #[test]
    fn every_source_has_one_place() {
        let all = moves();
        let rest = super::MOVES.split("\n## Not moves").nth(1).unwrap().lines().last().unwrap();
        let mut found: Vec<&str> = all.iter().flat_map(|m| m.from.iter().copied()).chain(rest.split(' ')).collect();
        let mut index: Vec<&str> = include_str!("../../references/index.md").lines().filter_map(|l| l.strip_prefix("- ")?.split(" | ").next()).collect();
        found.sort_unstable();
        index.sort_unstable();
        assert_eq!(found, index);
        let known = super::facts();
        for m in &all {
            assert!([m.needs, m.hit].iter().all(|f| f.is_empty() || known.iter().any(|(name, _)| name == f)), "{}", m.id);
            assert!(![m.title, m.act, m.skip].contains(&"") && m.numbers.iter().all(|n| (1.0..=5.0).contains(n)) && (1..=4).contains(&m.kind), "{}", m.id);
            assert!(m.part.is_empty() || super::PARTS.iter().any(|(name, _)| *name == m.part), "{}", m.id);
        }
    }

    /// 人とエージェントが読む ideas.md に、同じ手が同じ言葉で全部ある
    #[test]
    fn the_list_to_read_is_complete() {
        let ideas = include_str!("../../references/ideas.md");
        for m in moves() {
            let act = m.act.split(" Without the part").next().unwrap();
            assert!(ideas.contains(&format!("- **{}.** {act}", m.title)), "{}", m.id);
        }
        let faster = ideas.split("\n## Smaller").next().unwrap();
        assert_eq!(faster.matches("\n- **").count(), moves().len());
    }

    #[test]
    fn facts_need_reasons() {
        let known = super::facts();
        let all = |said: &str| known.iter().map(|(name, _)| format!("{name}: {said}\n")).collect::<String>();
        let ask = |text: &str| super::answers(text, &[]);
        assert!(ask(&all("yes")).is_ok() && ask(&all("no, the loop in main shows it")).unwrap().iter().all(|s| s.word == "no"));
        assert!(ask(&all("no")).is_err() && ask(&all("maybe")).is_err() && ask("").is_err());
        assert!(ask(&all("いいえ")).is_err() && ask(&all("no、並べ替える所はコードに 1 つもない")).is_ok());
        // 測ってあるものは、聞かない
        assert!(super::answers("", &program("")).unwrap().is_empty());
    }

    /// 比較に使う 3 つの課題で、いちばん効く変更が、最初の 6 個に入る
    #[test]
    fn the_big_ones_come_first() {
        let all = moves();
        let first = |yes: &str| queue(&all, &program(yes), "").iter().take(6).map(|m| m.id).collect::<Vec<_>>();
        for (yes, want) in [
            ("searches pairs text large pointers allocates ranges stages long", &["prune-pairs", "threads"][..]),
            ("pairs ranges stages long large pointers", &["precompute", "threads"]),
            ("searches sorts text allocates pointers stages long large", &["numbers", "sort", "threads"]),
        ] {
            assert!(want.iter().all(|id| first(yes).contains(id)), "{yes}: {:?}", first(yes));
        }
    }

    /// どの手も必ず出る。同じ記録なら同じ順番になる。no が必要とする手だけは、出ない
    #[test]
    fn nothing_is_left_out() {
        let all = moves();
        let run = |yes: &str| {
            let (mut steps, mut order) = (program(yes), vec![]);
            while let Some(m) = queue(&all, &steps, "").first() {
                order.push(m.id);
                steps.push(step(m.id, "no difference"));
            }
            order
        };
        let everything = super::facts().iter().map(|(name, _)| *name).collect::<Vec<_>>().join(" ");
        let order = run(&everything);
        assert_eq!((order.len(), &order), (all.len(), &run(&everything)));
        let mut sorted = order.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len());
        assert_eq!(run("").len(), all.iter().filter(|m| m.needs.is_empty()).count());
    }

    /// 1 位ではないが速かったもの、1 回目の間違い、ほかが勝った後の「差なし」は、もう一度出る
    #[test]
    fn second_chances() {
        let all = moves();
        let [a, b, c] = [&all[0], &all[4], &all[8]];
        let (mut steps, name) = (vec![], |m: &super::Move| m.id);
        steps.extend([step(name(a), "no difference"), step(name(b), "wrong"), step(name(c), "later")]);
        assert!(turn(a, &steps) == Turn::Closed && turn(b, &steps) == Turn::Again && turn(c, &steps) == Turn::Again);
        steps.push(step(name(c), "faster"));
        assert!(turn(a, &steps) == Turn::Late && turn(c, &steps) == Turn::Closed);
        steps.extend([step(name(a), "slower"), step(name(b), "wrong"), step("other", "faster")]);
        assert!(turn(a, &steps) == Turn::Closed && turn(b, &steps) == Turn::Closed);
    }

    /// 手元で勝ってきた手は前に、負けてきた手は後ろに動く
    #[test]
    fn experience_changes_the_order() {
        let all = moves();
        let place = |id: &str, lines: &str| queue(&all, &[], lines).iter().position(|m| m.id == id).unwrap();
        let first = queue(&all, &[], "")[0].id;
        assert!(place(first, &format!("{first}\tno difference\n").repeat(9)) > 0);
        assert!(place("transform", &"transform\tlater\n".repeat(200)) < place("transform", ""));
    }

    #[test]
    fn reasons_need_the_code() {
        let code = [("main.rs".into(), b"fn main() {\n    let total: u64 = numbers.iter().sum();\n}\n".to_vec())];
        let weak = |why: &str, outside| super::weak(why, &code, outside).is_some();
        assert!(!weak("There is one pass only: `let total: u64  = numbers.iter().sum();`", false));
        assert!(weak("There is one pass only, see the loop in main", false) && !weak("Only the standard library may be used", true));
        assert!(weak("let total: u64 = numbers.iter().sum(); so the gain is expected to be nothing", false));
        assert!(weak("no", true) && weak("fn main() { is all there is, no loop", false));
    }

    #[test]
    fn changed_lines() {
        let one = |text: &str| vec![("a".into(), text.as_bytes().to_vec())];
        assert_eq!([changed(&one("a\nb\nb"), &one("b\nb\na")), changed(&one("a\nb"), &one("a\nb\nb\nc")), changed(&one("a"), &one(""))], [0, 2, 1]);
    }
}
