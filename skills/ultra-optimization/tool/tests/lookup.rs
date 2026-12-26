//! 資料を引く側の試験。資料を足したり直したりしたときに、読めなくなった項目がないかも見る

use std::process::Command;

fn lookup(args: &[&str]) -> (i32, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_ultra")).arg("lookup").args(args).output().unwrap();
    (done.status.code().unwrap(), String::from_utf8(done.stdout).unwrap())
}

/// README と SKILL.md に書いた 635 項目が、全部引ける。題・教え・本文がそろっていない項目は、ここで数に入らない
#[test]
fn every_item_can_be_looked_up() {
    let names = |book| lookup(&["--list", book]).1.lines().map(|l| l.split(' ').next().unwrap().to_string()).collect::<Vec<_>>();
    let all = [names("modern"), names("classics")].concat();
    assert_eq!(all.len(), 635);
    let mut args = vec!["--full"];
    args.extend(all.iter().map(String::as_str));
    let (code, text) = lookup(&args);
    assert_eq!((code, text.lines().filter(|l| l.starts_with("### ")).count()), (0, 635));
    // 章の一覧に出る数も、合わせて同じ
    let counts = lookup(&["--list"]).1.lines().map(|l| l.rsplit('(').next().unwrap().trim_end_matches(')').parse::<usize>().unwrap()).sum::<usize>();
    assert_eq!(counts, 635);
    // index.md に、資料にない番号や重なりがない。手順ごとの型も、同じ題と教えを使う
    let index = include_str!("../../references/index.md");
    let lines: std::collections::HashSet<_> = index.lines().filter(|l| l.starts_with("- ")).collect();
    assert_eq!((lines.len(), index.matches("\n- ").count()), (635, 635));
    include_str!("../../references/patterns.md").lines().filter(|l| l.starts_with("- ")).for_each(|l| assert!(lines.contains(l), "{l}"));
}

#[test]
fn search() {
    let (code, text) = lookup(&["--max", "3", "計測"]);
    assert!(code == 0 && text.lines().count() == 7 && text.contains(" more. Add a word"), "{text}");
    // 言い方が違っても、同じ項目が見つかる
    assert_eq!(lookup(&["ベンチマーク"]), lookup(&["計測"]));
    // 英語でも引ける
    assert!(lookup(&["cache", "stampede"]).1.contains("classics/328  Cache Stampede\n"));
    assert_eq!(lookup(&["存在しない語zzz"]), (1, "nothing found. Try other words\n".into()));
    assert!(lookup(&["計測", "存在しない語zzz"]).1.starts_with("no source contains every word"));
    assert_eq!(lookup(&[]).0, 2);
}

#[test]
fn steps() {
    let (code, text) = lookup(&["--step", "1", "8"]);
    assert_eq!((code, text.lines().filter(|l| l.starts_with("## ")).count()), (0, 2));
    assert_eq!(lookup(&["--step", "9"]), (1, "the steps are 1 to 8\n".into()));
}
