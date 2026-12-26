//! 次に試す手を、1 つだけ出す。順番はツールが決め、一覧は見せない。AI の好みで選ばせないため
//!
//! 結果は競走で決める。飛ばすには、当てはまらない証拠のファイルか、うまくいっても効かないという計測が要る

use crate::conf::{self, Conf};
use crate::hash::sha256;
use crate::count::hex;
use crate::race::{ceiling, duel, wrong_setting};
use crate::{flag, many, misuse, no_more_options, number, option, say};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const HELP: &str = r#"Hand out the next change to try. One at a time, likely ones first, until every one was tried or ruled out.

Usage:
  ultra next race.toml                    show what to do now: first the facts to answer, then one change after another
  ultra next race.toml --facts facts.txt  the facts, one line each: "sorts: no, the only order is that of the input".
                                          Every "no" rules out the changes that need it, all at once
  ultra next race.toml --tried v3         race v3 against the best so far, record the result, show the next change
  ultra next race.toml --none proof.txt   it does not apply here. The file holds the proof that is asked for
  ultra next race.toml --ceiling fake     race a fake of the best case (an entry with broken = true that skips the work
                                          the change would save). If even that brings nothing, the change is ruled out
  ultra next race.toml --report           what was tried, what won, what was ruled out and why
  Also: --rounds N

Do not choose another change, and do not skip one because it seems unlikely. There is no option for that.

A wrong answer keeps the change open for one more attempt. When a change wins, the ones that made no difference before
come up once more at the end, because the rest now has a larger share.

The record is written beside race.toml, as race.moves. How often each change won, on this computer, is kept in
~/.local/share/ultra-optimization/moves.tsv and moves the likely ones forward. It holds no names, paths or code, and is
not sent anywhere. ULTRA_MOVES=<file> puts it elsewhere, ULTRA_MOVES= (empty) turns it off.

Exit codes: 0 there is a change to try / 1 the entry was wrong, or the proof was refused / 2 bad settings / 3 all done"#;

/// 事実に答えたことを表す、記録の行の名前
const FACTS: &str = "(facts)";
const MOVES: &str = include_str!("../../references/moves.md");

struct Move {
    id: &'static str,
    title: &'static str,
    /// 効いたときの大きさ、当てはまりやすさ、作る手間（1〜5）
    numbers: [f64; 3],
    act: &'static str,
    skip: &'static str,
    proof: &'static str,
    /// 証拠のファイルにこの言葉があれば、「当てはまらない」とは言えない
    absent: Vec<&'static str>,
    /// この事実がなければ、当てはまらない
    needs: &'static str,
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
            act: line("do"),
            skip: line("skip when"),
            proof: line("proof"),
            absent: line("absent").split(',').filter(|w| !w.is_empty()).collect(),
            needs: line("needs"),
            from: line("from").split(' ').filter(|w| !w.is_empty()).collect(),
        }
    };
    body.split("\n## ").skip(1).map(one).collect()
}

/// 始めに 1 回だけ聞く事実。`(名前, 問い)`
fn facts() -> Vec<(&'static str, &'static str)> {
    MOVES.lines().filter_map(|l| l.strip_prefix("- fact ")?.split_once(": ")).collect()
}
/// `名前: yes か no、そう言える根拠` を読む。1 つでも抜けていたり、根拠がなかったりすれば、足りないものを返す
fn answers(text: &str) -> Result<Vec<(&'static str, bool, String)>, String> {
    let (mut all, mut bad) = (vec![], vec![]);
    for (name, question) in facts() {
        let said = text.lines().find_map(|l| l.trim().trim_start_matches("- ").strip_prefix(name)?.trim_start().strip_prefix(':')).unwrap_or_default().trim();
        let cut = said.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(said.len());
        let (word, why) = (said[..cut].to_lowercase(), said[cut..].trim_matches(|c: char| !c.is_alphanumeric()));
        if !["yes", "no"].contains(&&*word) || (word == "no" && why.chars().count() < 10) {
            bad.push(format!("  {name}: {question}"));
        }
        all.push((name, word == "yes", why.to_string()));
    }
    if bad.is_empty() { Ok(all) } else { Err(bad.join("\n")) }
}

/// 記録の 1 行。手・結果・候補の名前・倍率・覚え書き
struct Step {
    id: String,
    word: String,
    entry: String,
    gain: f64,
    note: String,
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
fn write(path: &Path, line: &str) -> std::io::Result<()> {
    OpenOptions::new().create(true).append(true).open(path)?.write_all(format!("{line}\n").as_bytes())
}

fn line(step: &Step) -> String {
    let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    format!("{}\t{}\t{}\t{:.3}\t{}", step.id, step.word, clean(&step.entry), step.gain, clean(&step.note))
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
    words.fold((0.0, 0.0), |(won, all), word| (won + f64::from(u8::from(word == "faster")), all + 1.0))
}
/// 見込み。効いたときの大きさ × 当てはまりやすさ ÷ 手間。最初の見積もりは、3 回試したのと同じ重みとみなす
fn score(m: &Move, lines: &str) -> f64 {
    let [gain, fit, cost] = m.numbers;
    let (won, all) = past(m.id, lines);
    gain * (fit / 5.0 * 3.0 + won) / (3.0 + all) / cost
}

/// 終わった手か。間違えた手は、もう 1 回だけ直せる
fn closed(id: &str, steps: &[Step]) -> bool {
    let mine: Vec<&Step> = steps.iter().filter(|s| s.id == id).collect();
    let wrong = mine.iter().rev().take_while(|s| s.word == "wrong").count();
    match mine.last() {
        None => false,
        Some(_) if wrong > 0 => wrong >= 2,
        Some(_) => true,
    }
}
/// 差が出なかった後に、ほかの手が勝った。1 回だけ、もう一度試す
fn again(id: &str, steps: &[Step]) -> bool {
    let mine: Vec<usize> = (0..steps.len()).filter(|&i| steps[i].id == id).collect();
    let same = mine.iter().filter(|&&i| steps[i].word == "no difference").count();
    let last = mine.last().is_some_and(|&i| steps[i].word == "no difference" && steps[i..].iter().any(|s| s.word == "faster"));
    last && same == 1
}
fn pick<'a>(all: &'a [Move], steps: &[Step], lines: &str) -> Option<&'a Move> {
    // 直している途中の手があれば、それを続ける
    if let Some(open) = steps.last().filter(|s| s.word == "wrong" && !closed(&s.id, steps)) {
        return all.iter().find(|m| m.id == open.id);
    }
    let best = |list: Vec<&'a Move>| list.into_iter().rev().max_by(|a, b| score(a, lines).total_cmp(&score(b, lines)));
    best(all.iter().filter(|m| !closed(m.id, steps)).collect()).or_else(|| best(all.iter().filter(|m| again(m.id, steps)).collect()))
}

/// 今の 1 位
fn best<'a>(conf: &'a Conf, steps: &'a [Step]) -> &'a str {
    steps.iter().rev().find(|s| s.word == "faster").map_or(&conf.entries[0].name, |s| &s.entry)
}

fn show(all: &[Move], steps: &[Step], lines: &str, conf: &Conf) -> u8 {
    let left = all.iter().filter(|m| !closed(m.id, steps) || again(m.id, steps)).count();
    if !steps.iter().any(|s| s.id == FACTS) {
        say!("First the facts, once. Look at the code and measure; do not write a faster version yet. Put one line for each into a file:");
        say!("  <name>: yes   or   <name>: no, <what in the code or in a measurement shows it>\n");
        facts().iter().for_each(|(name, question)| say!("  {name}: {question}"));
        say!("\nThen: ultra next race.toml --facts <file>");
        return 0;
    }
    let Some(m) = pick(all, steps, lines) else {
        say!("All {} are done. Report: ultra next race.toml --report", many(all.len(), "change"));
        return 3;
    };
    say!("{} ({} left, best so far: {})", m.title, left, best(conf, steps));
    say!("  do:        {}", m.act);
    say!("  only skip: {}", m.skip);
    say!("  proof:     {}", m.proof);
    if !m.from.is_empty() {
        say!("  more:      ultra lookup --full {}", m.from.iter().take(3).copied().collect::<Vec<_>>().join(" "));
    }
    0
}

fn report(all: &[Move], steps: &[Step], conf: &Conf) {
    let last = |id: &str| steps.iter().rev().find(|s| s.id == id);
    let with = |words: &[&str]| all.iter().filter_map(|m| Some((m, last(m.id)?))).filter(|(_, s)| words.contains(&&*s.word)).collect::<Vec<_>>();
    let won: Vec<&Step> = steps.iter().filter(|s| s.word == "faster").collect();
    say!("Best: {} ({:.2}x the first entry, multiplied up)", best(conf, steps), won.iter().map(|s| s.gain).product::<f64>());
    let title = |id: &str| all.iter().find(|m| m.id == id).map_or("", |m| m.title);
    say!("Won: {}", won.len());
    won.iter().for_each(|s| say!("  {:.2}x  {} ({})", s.gain, title(&s.id), s.entry));
    for (name, words) in [("Tried, no gain", &["no difference", "slower", "mixed", "wrong"][..]), ("Ruled out", &["none", "capped"][..])] {
        let list = with(words);
        say!("{name}: {}", list.len());
        list.iter().for_each(|(m, s)| say!("  {} ({}{}{})", m.title, s.word, if s.note.is_empty() { "" } else { ", " }, s.note));
    }
    say!("Not tried yet: {}", all.iter().filter(|m| !closed(m.id, steps)).count());
}

/// `ultra race` の後に、次の 1 手を見せる。自分で選んだ案だけを競わせて終わるのを防ぐ。手順を使わない人の邪魔はしない
pub fn hint(path: &str, conf: &Conf) {
    let candidates = conf.entries.iter().skip(1).filter(|e| !e.broken).count();
    let steps = read(&Path::new(path).with_extension("moves"));
    if steps.is_empty() {
        say!("\nNext: ultra next {path}{}", if candidates > 0 { " (it decides what to try; nothing here was handed out by it yet)" } else { "" });
    } else if let Some(m) = pick(&moves(), &steps, &home().and_then(|h| fs::read_to_string(h).ok()).unwrap_or_default()) {
        say!("\nNext: {}. To record a candidate: ultra next {path} --tried <name>", m.title);
    }
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let (tried, none, fake) = (option(&mut args, "--tried"), option(&mut args, "--none"), option(&mut args, "--ceiling"));
    let known = option(&mut args, "--facts");
    let (rounds, wants_report) = (number::<usize>(&mut args, "--rounds"), flag(&mut args, "--report"));
    no_more_options(&args);
    let [path] = args.as_slice() else { misuse("name one race.toml (help: ultra next --help)") };
    if [tried.is_some(), none.is_some(), fake.is_some(), known.is_some(), wants_report].into_iter().filter(|&is| is).count() > 1 {
        misuse("use one of --facts, --tried, --none, --ceiling and --report at a time");
    }
    let mut conf = conf::load(Path::new(path)).unwrap_or_else(|e| wrong_setting(&e));
    conf.settle();
    let rounds = rounds.unwrap_or(conf.rounds);
    if rounds < 4 {
        wrong_setting("rounds must be 4 or more, or noise cannot be told from speed");
    }
    let record = Path::new(path).with_extension("moves");
    let (all, mut steps) = (moves(), read(&record));
    if let Some(gone) = steps.iter().find(|s| s.word == "faster" && s.entry == best(&conf, &steps) && !conf.entries.iter().any(|e| e.name == s.entry)) {
        wrong_setting(&format!("{} is the best so far, but it is no longer in {path}", gone.entry));
    }
    let home = home();
    let lines = home.as_ref().and_then(|h| fs::read_to_string(h).ok()).unwrap_or_default();
    if wants_report {
        report(&all, &steps, &conf);
        return 0;
    }
    if let Some(file) = known {
        if steps.iter().any(|s| s.id == FACTS) {
            wrong_setting("the facts are answered already");
        }
        let text = fs::read_to_string(&file).unwrap_or_else(|e| misuse(&format!("cannot read the facts {file} ({e})")));
        let said = answers(&text).unwrap_or_else(|missing| {
            say!("Refused: these need \"yes\", or \"no\" and what shows it:\n{missing}");
            std::process::exit(1)
        });
        let mut new = vec![Step { id: FACTS.into(), word: "answered".into(), entry: "-".into(), gain: 1.0, note: file }];
        for (name, _, why) in said.iter().filter(|(_, yes, _)| !yes) {
            new.extend(all.iter().filter(|m| m.needs == *name).map(|m| Step { id: m.id.into(), word: "none".into(), entry: "-".into(), gain: 1.0, note: format!("{name}: no, {why}") }));
        }
        let text: Vec<String> = new.iter().map(line).collect();
        write(&record, &text.join("\n")).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", record.display())));
        say!("{} ruled out by the facts.\n", many(new.len() - 1, "change"));
        steps.extend(new);
        return show(&all, &steps, &lines, &conf);
    }
    if !steps.iter().any(|s| s.id == FACTS) {
        show(&all, &steps, &lines, &conf);
        return if tried.is_none() && none.is_none() && fake.is_none() { 0 } else { 1 };
    }
    if tried.is_none() && none.is_none() && fake.is_none() {
        return show(&all, &steps, &lines, &conf);
    }
    let Some(now) = pick(&all, &steps, &lines) else { return show(&all, &steps, &lines, &conf) };
    let top = best(&conf, &steps).to_string();
    let broken = |name: &str| conf.entries.iter().find(|e| e.name == name).unwrap_or_else(|| wrong_setting(&format!("no such entry: {name}"))).broken;

    let step = if let Some(name) = tried {
        if broken(&name) || name == top || steps.iter().any(|s| s.entry == name && s.word != "wrong") {
            wrong_setting(&format!("{name} cannot be the new candidate: give every attempt an entry of its own"));
        }
        let verdict = duel(conf.clone(), &top, std::slice::from_ref(&name), rounds).remove(0);
        let note = verdict.wrong.unwrap_or_default();
        Step { id: now.id.into(), word: verdict.word.into(), entry: name, gain: verdict.gain, note }
    } else if let Some(file) = none {
        let text = fs::read(&file).unwrap_or_else(|e| misuse(&format!("cannot read the proof {file} ({e})")));
        let low = String::from_utf8_lossy(&text).to_lowercase();
        if low.split_whitespace().count() < 3 {
            say!("Refused: {file} is empty. Asked for: {}", now.proof);
            return 1;
        }
        if let Some(word) = now.absent.iter().find(|word| low.contains(*word)) {
            say!("Refused: {file} mentions \"{word}\", so \"{}\" may well apply. Try it, or measure the ceiling (--ceiling).", now.title);
            return 1;
        }
        let mark = sha256(&text[..]).map(hex).unwrap_or_default();
        if let Some(old) = steps.iter().find(|s| s.word == "none" && s.note.ends_with(&mark[..12]) && s.id != now.id) {
            say!("Refused: the same file already ruled out \"{}\". Asked for now: {}", old.id, now.proof);
            return 1;
        }
        Step { id: now.id.into(), word: "none".into(), entry: "-".into(), gain: 1.0, note: format!("{} {}", file, &mark[..12]) }
    } else {
        let name = fake.unwrap_or_default();
        if !broken(&name) {
            wrong_setting(&format!("{name} has to be marked broken = true, so that a fake can never win"));
        }
        let most = ceiling(conf.clone(), &top, &name, rounds);
        if most >= conf.min_gain {
            say!("Even at best {most:.2}x. That is worth trying:");
            show(&all, &steps, &lines, &conf);
            return 0;
        }
        Step { id: now.id.into(), word: "capped".into(), entry: name, gain: most, note: format!("at best {most:.2}x") }
    };

    write(&record, &line(&step)).unwrap_or_else(|e| misuse(&format!("cannot write {} ({e})", record.display())));
    // 手元の傾向は、あれば助かるだけのもの。書けなくても仕事は止めない
    if let Some(home) = home.filter(|_| step.word != "wrong") {
        let _ = home.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| write(&home, &format!("{}\t{}", step.id, step.word)));
    }
    say!("\n{}: {}{}\n", now.title, step.word, match &*step.word {
        "faster" => format!(", {:.2}x. {} is the best now", step.gain, step.entry),
        "wrong" => format!(" ({})", step.note),
        "mixed" => ": faster in some cases, slower in others. Think of a switch by size when it comes up".into(),
        _ => String::new(),
    });
    let wrong = step.word == "wrong";
    steps.push(step);
    // 順番は、始めに読んだ傾向のまま決める。1 回の結果で、並びが途中から変わらないように
    let code = show(&all, &steps, &lines, &conf);
    if wrong { 1 } else { code }
}

#[cfg(test)]
mod tests {
    use super::{Step, again, closed, moves, pick};

    fn step(id: &str, word: &str) -> Step {
        Step { id: id.into(), word: word.into(), entry: "e".into(), gain: 1.0, note: String::new() }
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
            assert!(m.needs.is_empty() || known.iter().any(|(name, _)| *name == m.needs), "{}", m.id);
            assert!(![m.title, m.act, m.skip, m.proof].contains(&"") && m.numbers.iter().all(|n| (1.0..=5.0).contains(n)), "{}", m.id);
        }
    }

    #[test]
    fn facts_need_reasons() {
        let known = super::facts();
        let all = |said: &str| known.iter().map(|(name, _)| format!("{name}: {said}\n")).collect::<String>();
        assert!(super::answers(&all("yes")).is_ok() && super::answers(&all("no, the loop in main shows it")).unwrap().iter().all(|(_, yes, _)| !yes));
        assert!(super::answers(&all("no")).is_err() && super::answers(&all("maybe")).is_err() && super::answers("").is_err());
        assert!(super::answers(&all("いいえ")).is_err() && super::answers(&all("no、並べ替える所はコードに 1 つもない")).is_ok());
    }

    /// どの手も必ず出る。同じ記録なら同じ順番になる
    #[test]
    fn nothing_is_left_out() {
        let all = moves();
        let run = || {
            let (mut steps, mut order) = (vec![], vec![]);
            while let Some(m) = pick(&all, &steps, "") {
                order.push(m.id);
                steps.push(step(m.id, "no difference"));
            }
            order
        };
        let order = run();
        assert_eq!((order.len(), &order), (all.len(), &run()));
        let mut sorted = order.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len());
    }

    /// 勝った後は、差がなかった手を 1 回だけもう一度出す。間違えた手は、1 回だけ直せる
    #[test]
    fn second_chances() {
        let mut steps = vec![step("a", "no difference")];
        assert!(closed("a", &steps) && !again("a", &steps));
        steps.push(step("b", "faster"));
        assert!(again("a", &steps) && !again("b", &steps));
        steps.push(step("a", "no difference"));
        steps.push(step("c", "faster"));
        assert!(!again("a", &steps));
        steps.push(step("d", "wrong"));
        assert!(!closed("d", &steps));
        steps.push(step("d", "wrong"));
        assert!(closed("d", &steps));
    }

    /// 手元で勝ってきた手は前に、負けてきた手は後ろに動く
    #[test]
    fn experience_changes_the_order() {
        let all = moves();
        let first = pick(&all, &[], "").unwrap().id;
        let lost = format!("{first}\tno difference\n").repeat(9);
        assert_ne!(pick(&all, &[], &lost).unwrap().id, first);
        let won = "approximate\tfaster\n".repeat(200);
        let place = |lines: &str| {
            let mut order: Vec<_> = all.iter().collect();
            order.sort_by(|a, b| super::score(b, lines).total_cmp(&super::score(a, lines)));
            order.iter().position(|m| m.id == "approximate").unwrap()
        };
        assert!(place(&won) < place(""));
    }
}
