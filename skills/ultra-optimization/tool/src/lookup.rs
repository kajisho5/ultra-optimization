//! 古典と現代の一次資料（references/classics.md と modern.md、合計 635 項目）から、使える型を引く。
//! 資料は、ビルドのときに実行ファイルへ埋め込む。どこで動かしても引ける

use crate::{flag, misuse, no_more_options, number, say};

const HELP: &str = "\
古典と現代の一次資料（合計 635 項目）から、使える型を引く。

  ultra lookup --step 1 2 3 4           手順の番号ごとに、効く型と使い方を並べる
  ultra lookup キャッシュ 無効化        語を含む項目を、合いそうな順に題と教えで並べる
  ultra lookup --full classics/63       番号の項目を全文で出す（modern は 章/番号。例 modern/4/26）
  ultra lookup --list                   章の一覧。--list classics/18 でその章の題を並べる

全部の語を含む項目がなければ、どれかを含む項目を並べる（--any で最初からそうする）。並べる数は --max 数（省略時 10）。
終了コード: 0 見つかった / 1 見つからない / 2 書き方の誤り";

const BOOKS: [(&str, &str); 2] = [("modern", include_str!("../../references/modern.md")), ("classics", include_str!("../../references/classics.md"))];
const PATTERNS: &str = include_str!("../../references/patterns.md");
/// 資料の中で言い方が分かれている語。どれで探しても同じ項目が見つかるようにする
const SAME: [&[&str]; 9] = [
    &["計測", "測定", "ベンチマーク"],
    &["索引", "インデックス"],
    &["待ち行列", "待ち時間", "キュー"],
    &["ロック", "排他", "競合"],
    &["再計算", "再利用", "メモ化"],
    &["先読み", "投機"],
    &["遅い", "レイテンシ", "応答時間"],
    &["近似", "誤差"],
    &["事前計算", "前処理", "表引き"],
];
const CARE: &str = "使う前に：その型が成り立つ前提を、今の問題と比べる。合わなければ使わない。数値や製品の現状を外に出すときは、出典か公式の資料で確かめ直す。";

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
            if let Some((number, title)) = numbered(&head[3..]) {
                all.push(Chapter { book, number: number.parse().unwrap_or(0), title: title.trim().into(), body: until(body, "## ").into() });
            }
        }
    }
    all
}

/// `- 教え: …` の … の所
fn lesson(block: &str) -> Option<String> {
    let starts = std::iter::once(0).chain(block.match_indices('\n').map(|(i, _)| i + 1));
    starts.filter_map(|i| block[i..].strip_prefix("- ")).find_map(|line| {
        let line = line.strip_prefix("**").unwrap_or(line);
        let line = line.strip_prefix("ソフトウェアへの教え").or_else(|| line.strip_prefix("教え"))?;
        let line = line.strip_prefix("**").unwrap_or(line);
        let line = line.strip_prefix([':', '：'])?.trim_start();
        Some(line.lines().next().unwrap_or("").trim().into())
    })
}

/// 資料の順に、全部の項目
fn items() -> Vec<Item> {
    let mut all = vec![];
    for chapter in chapters() {
        for block in split(&chapter.body, "### ", |_| true) {
            let block = until(block, "---").trim();
            let Some(((number, title), lesson)) = numbered(&block[4..]).zip(lesson(block)) else { continue };
            let name = if chapter.book == "modern" { format!("modern/{}/{number}", chapter.number) } else { format!("classics/{number}") };
            all.push(Item { name, title: title.trim().into(), lesson, block: block.into(), chapter: format!("{}/{}", chapter.book, chapter.number) });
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
    say!("{}", if found { CARE } else { "手順の番号は 1〜8 です" });
    u8::from(!found)
}

/// 章の一覧か、1 つの章（または 1 冊）の題を出す
fn listing(place: Option<&String>) -> u8 {
    let Some(place) = place else {
        let all = items();
        for c in chapters() {
            let name = format!("{}/{}", c.book, c.number);
            say!("{name}  {}（{}）", c.title, all.iter().filter(|i| i.chapter == name).count());
        }
        return 0;
    };
    let rows: Vec<Item> = items().into_iter().filter(|i| i.chapter == *place || i.chapter.split('/').next() == Some(place)).collect();
    rows.iter().for_each(|i| say!("{} {}", i.name, i.title));
    if rows.is_empty() {
        say!("その章はありません。--list で一覧を見てください");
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
            let (title, lesson, block) = (item.title.to_lowercase(), item.lesson.to_lowercase(), item.block.to_lowercase());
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
            say!("全部の語を含む項目はないので、どれかを含む項目を並べます");
        }
    }
    hits.sort_unstable();
    for (_, _, order) in hits.iter().take(limit) {
        say!("{}  {}\n    {}", all[*order].name, all[*order].title, all[*order].lesson);
    }
    if hits.len() > limit {
        say!("（ほか {} 件。語を足すか --max を増やす）", hits.len() - limit);
    }
    if hits.is_empty() {
        say!("見つかりません。別の言い方で探してください");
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
        misuse("探す語か番号を書いてください（ultra lookup --help で使い方が出ます）");
    }
    if step {
        return steps(&args);
    }
    if full {
        let found: Vec<Item> = items().into_iter().filter(|i| args.contains(&i.name)).collect();
        if found.is_empty() {
            say!("その番号の項目はありません");
            return 1;
        }
        found.iter().for_each(|i| say!("{}\n", i.block));
        say!("{CARE}");
        return 0;
    }
    search(&args, any, limit)
}
