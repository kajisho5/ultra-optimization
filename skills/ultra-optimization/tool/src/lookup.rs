//! 古典と現代の一次資料（references/classics.md と modern.md、合計 664 項目）から、使える型を引く。
//! 資料は、ビルドのときに実行ファイルへ埋め込む。どこで動かしても引ける

use std::collections::HashMap;

use crate::{flag, misuse, no_more_options, number, say};

const HELP: &str = "\
Find a pattern to use among 664 classic and modern sources.

  ultra lookup --step 1 2 3 4           patterns that help at these steps of the skill
  ultra lookup cache invalidation       sources that contain the words, best match first (English or Japanese)
  ultra lookup --full classics/63       the full text of a source, in Japanese (modern ones: chapter/number, e.g. modern/4/26)
  ultra lookup --list                   the chapters. --list classics/18 lists the titles of one

If no source contains every word, those with any of them are listed (--any does so from the start). --max N sets how many (default 10).
Exit codes: 0 found / 1 not found / 2 wrong usage";

const BOOKS: [(&str, &str); 2] = [("modern", include_str!("../../references/modern.md")), ("classics", include_str!("../../references/classics.md"))];
/// 英語の題と教え。番号は上の 2 冊と同じ
const INDEX: &str = include_str!("../../references/index.md");
const PATTERNS: &str = include_str!("../../references/patterns.md");
/// 資料の中で言い方が分かれている語。どれで探しても同じ項目が見つかるようにする
const SAME: [&[&str]; 13] = [
    &["計測", "測定", "ベンチマーク"],
    &["索引", "インデックス"],
    &["待ち行列", "待ち時間", "キュー"],
    &["ロック", "排他", "競合"],
    &["再計算", "再利用", "メモ化"],
    &["先読み", "投機"],
    &["遅い", "レイテンシ", "応答時間"],
    &["近似", "誤差"],
    &["事前計算", "前処理", "表引き"],
    &["cache", "caching", "memoization"],
    &["parallel", "concurrency", "concurrent"],
    &["latency", "tail", "response time"],
    &["benchmark", "measure", "measurement"],
];
const CARE: &str = "Before you use one: compare what it assumes with your problem, and drop it if they differ. Check numbers and product facts against a source before you publish them.";

struct Chapter {
    book: &'static str,
    number: usize,
    title: String,
    body: String,
}
struct Item {
    /// 引くときの番号
    name: String,
    title: String,
    lesson: String,
    /// 日本語の題
    old: String,
    block: String,
    /// `本/章`
    chapter: String,
}

/// 行の頭が `mark` で始まり、`fits` に合う所で切る。1 つ目の切れ目より前は捨てる
fn split<'a>(text: &'a str, mark: &str, fits: fn(&str) -> bool) -> Vec<&'a str> {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .filter(|&i| text[i..].starts_with(mark) && fits(&text[i + mark.len()..]))
        .collect();
    let ends = starts.iter().skip(1).copied().chain([text.len()]);
    starts.iter().zip(ends).map(|(&from, to)| &text[from..to]).collect()
}
/// `mark` で始まる最初の行より前
fn until<'a>(text: &'a str, mark: &str) -> &'a str {
    let cut = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).find(|&i| text[i..].starts_with(mark));
    &text[..cut.unwrap_or(text.len())]
}
/// `12. 題` を、番号と題に分ける
fn numbered(text: &str) -> Option<(&str, &str)> {
    let line = text.lines().next()?;
    let (number, title) = line.split_once(". ")?;
    let digits = number.trim_start_matches(|c: char| c.is_ascii_digit());
    let more = match digits.strip_prefix('-') {
        Some(rest) => !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()),
        None => digits.is_empty() || (digits.len() == 1 && digits.as_bytes()[0].is_ascii_lowercase()),
    };
    (digits.len() < number.len() && more).then_some((number, title))
}

fn chapters() -> Vec<Chapter> {
    let mut all = vec![];
    for (book, text) in BOOKS {
        // Windows で取り出すと、行の終わりが変わることがある
        for part in split(&text.replace('\r', ""), "## ", |rest| numbered(rest).is_some_and(|(n, _)| n.bytes().all(|b| b.is_ascii_digit()))) {
            let (head, body) = part.split_once('\n').unwrap_or((part, ""));
            if let Some((number, _)) = numbered(&head[3..]) {
                let mark = format!("## {book}/{number} ");
                let title = INDEX.lines().find_map(|line| line.strip_prefix(&mark)).unwrap_or_default();
                all.push(Chapter { book, number: number.parse().unwrap_or(0), title: title.trim().into(), body: until(body, "## ").into() });
            }
        }
    }
    all
}

/// index.md の行。`- 番号 | 題 | 教え`
fn index() -> HashMap<&'static str, (&'static str, &'static str)> {
    INDEX.lines().filter_map(|line| line.trim_end().strip_prefix("- ")?.split_once(" | ")).filter_map(|(name, rest)| Some((name, rest.split_once(" | ")?))).collect()
}

/// 資料の順に、全部の項目
fn items() -> Vec<Item> {
    let (index, mut all) = (index(), vec![]);
    for chapter in chapters() {
        for block in split(&chapter.body, "### ", |_| true) {
            let block = until(block, "---").trim();
            let Some((number, old)) = numbered(&block[4..]) else { continue };
            let name = if chapter.book == "modern" { format!("modern/{}/{number}", chapter.number) } else { format!("classics/{number}") };
            let Some((title, lesson)) = index.get(name.as_str()) else { continue };
            all.push(Item { title: title.to_string(), lesson: lesson.to_string(), old: old.trim().into(), block: block.into(), chapter: format!("{}/{}", chapter.book, chapter.number), name });
        }
    }
    all
}

/// patterns.md から、頼まれた手順の行だけを出す
fn steps(numbers: &[String]) -> u8 {
    let text = PATTERNS.replace('\r', "");
    let mut found = false;
    for part in split(&text, "## ", |_| true) {
        let number: String = part[3..].chars().take_while(char::is_ascii_digit).collect();
        if numbers.contains(&number) {
            say!("{}\n", part.trim());
            found = true;
        }
    }
    say!("{}", if found { CARE } else { "the steps are 1 to 8" });
    u8::from(!found)
}

/// 章の一覧か、1 つの章（または 1 冊）の題を出す
fn listing(place: Option<&String>) -> u8 {
    let Some(place) = place else {
        let all = items();
        for c in chapters() {
            let name = format!("{}/{}", c.book, c.number);
            say!("{name}  {} ({})", c.title, all.iter().filter(|i| i.chapter == name).count());
        }
        return 0;
    };
    let rows: Vec<Item> = items().into_iter().filter(|i| i.chapter == *place || i.chapter.split('/').next() == Some(place)).collect();
    rows.iter().for_each(|i| say!("{} {}", i.name, i.title));
    if rows.is_empty() {
        say!("no such chapter. See --list");
    }
    u8::from(rows.is_empty())
}

/// 題に当たった項目、教えに当たった項目、本文に何度も出る項目の順に並べる
fn search(words: &[String], either: bool, limit: usize) -> u8 {
    let words: Vec<Vec<String>> = words
        .iter()
        .map(|w| SAME.iter().find(|same| same.contains(&w.as_str())).map_or(vec![w.to_lowercase()], |same| same.iter().map(|w| w.to_string()).collect()))
        .collect();
    let all = items();
    let mut hits = vec![];
    for every in if either { &[false][..] } else { &[true, false] } {
        for (order, item) in all.iter().enumerate() {
            let (title, lesson) = (format!("{} {}", item.title, item.old).to_lowercase(), item.lesson.to_lowercase());
            let block = format!("{lesson}\n{}", item.block.to_lowercase());
            let found: Vec<Vec<&String>> = words.iter().map(|same| same.iter().filter(|w| block.contains(*w)).collect()).collect();
            let count = found.iter().filter(|f| !f.is_empty()).count();
            if count > 0 && (!every || count == words.len()) {
                let score = |w: &&String| 6 * usize::from(title.contains(*w)) + 3 * usize::from(lesson.contains(*w)) + block.matches(*w).count().min(5);
                hits.push((words.len() - count, usize::MAX - found.iter().flatten().map(score).sum::<usize>(), order));
            }
        }
        if !hits.is_empty() {
            break;
        }
        if *every && words.len() > 1 {
            say!("no source contains every word, so here are those with any of them");
        }
    }
    hits.sort_unstable();
    for (_, _, order) in hits.iter().take(limit) {
        say!("{}  {}\n    {}", all[*order].name, all[*order].title, all[*order].lesson);
    }
    if hits.len() > limit {
        say!("({} more. Add a word, or raise --max)", hits.len() - limit);
    }
    if hits.is_empty() {
        say!("nothing found. Try other words");
    }
    u8::from(hits.is_empty())
}

pub fn main(mut args: Vec<String>) -> u8 {
    if flag(&mut args, "--help") || flag(&mut args, "-h") {
        say!("{HELP}");
        return 0;
    }
    let (list, step, full, any) = (flag(&mut args, "--list"), flag(&mut args, "--step"), flag(&mut args, "--full"), flag(&mut args, "--any"));
    let limit = number(&mut args, "--max").unwrap_or(10);
    no_more_options(&args);
    if list {
        return listing(args.first());
    }
    if args.is_empty() {
        misuse("name words or a number to look up (see ultra lookup --help)");
    }
    if step {
        return steps(&args);
    }
    if full {
        let found: Vec<Item> = items().into_iter().filter(|i| args.contains(&i.name)).collect();
        if found.is_empty() {
            say!("no such number");
            return 1;
        }
        found.iter().for_each(|i| say!("{} | {}\n{}\n\n{}\n", i.name, i.title, i.lesson, i.block));
        say!("{CARE}");
        return 0;
    }
    search(&args, any, limit)
}
