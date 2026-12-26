//! 試験で競わせる小さな候補。どれも「入力に、0〜255 のバイトがそれぞれ何回出るか」を書き出す
//!
//! 使い方: entrant 種類か@ファイル 入力 出力 [キャッシュのフォルダか、スレッドの数]
//!
//! `law-` で始まる種類は、答えが守るべき性質を調べる側。`entrant law-total 入力 答え`、`entrant law-error 参照実装の答え 答え`

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
use std::{env, fs, hint, process, thread};

fn count(data: &[u8]) -> String {
    let mut all = [0u64; 256];
    data.iter().for_each(|&b| all[usize::from(b)] += 1);
    all.map(|n| format!("{n}\n")).concat()
}
/// `threads` 本に分けて数える。`tail` が偽なら、割り切れなかった残りを忘れる
fn spread(data: &[u8], threads: usize, tail: bool) -> String {
    let each = data.len() / threads;
    let all = thread::scope(|s| {
        let part = |i: usize| &data[i * each..if tail && i + 1 == threads { data.len() } else { (i + 1) * each }];
        let hands: Vec<_> = (0..threads).map(|i| s.spawn(move || part(i).iter().fold([0u64; 256], |mut all, &b| (all[usize::from(b)] += 1, all).1))).collect();
        hands.into_iter().map(|h| h.join().unwrap()).fold([0u64; 256], |mut all, one| (all.iter_mut().zip(one).for_each(|(a, b)| *a += b), all).1)
    });
    all.map(|n| format!("{n}\n")).concat()
}
fn sum(data: &[u8]) -> String {
    format!("{:016x}", data.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)))
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    // @ファイル は、種類をファイルの 1 行目から読む。build は、それがビルドできるかを調べるふり
    if args[0] == "build" {
        return assert!(!fs::read_to_string(&args[1]).unwrap().contains("no build"), "error: does not compile");
    }
    if let Some(file) = args[0].strip_prefix('@') {
        args[0] = fs::read_to_string(file).unwrap().lines().next().unwrap().into();
    }
    let (kind, input, out) = (args[0].as_str(), Path::new(&args[1]), &args[2]);
    let data = fs::read(input).unwrap();
    if let Some(law) = kind.strip_prefix("law-") {
        let numbers = |text: &[u8]| -> Vec<f64> { String::from_utf8_lossy(text).lines().map(|l| l.parse().unwrap_or(f64::NAN)).collect() };
        let got = numbers(&fs::read(out).unwrap());
        match law {
            // 数の合計は、入力の長さと同じ
            "total" => process::exit(i32::from(got.iter().sum::<f64>() != data.len() as f64)),
            "error" => return println!("途中の説明\n{}", numbers(&data).iter().zip(&got).fold(0.0, |worst: f64, (a, b)| if b.is_nan() { *b } else { worst.max((a - b).abs()) })),
            "useless" => return,
            "crashes" => process::exit(3),
            "silent" => return println!("数ではない"),
            _ => panic!("知らない性質です: {law}"),
        }
    }
    let mut answer = count(&data);
    match kind {
        "right" => {}
        "slow" => thread::sleep(Duration::from_millis(60)),
        // 混んだ計算機でも見分けられるほど、差が大きい 2 つ
        "long" => thread::sleep(Duration::from_millis(400)),
        "half" => thread::sleep(Duration::from_millis(150)),
        // 行の数の 2 乗か、行の数だけ待つ。混んだ計算機では数十 ms 余分に待つことがあるので、長めにする
        "square" => thread::sleep(Duration::from_micros((data.len() / 2).pow(2) as u64 * 4)),
        "linear" => thread::sleep(Duration::from_micros(data.len() as u64 / 2 * 200)),
        // slow より速いが、4096 バイトのときだけ間違える
        "cheats" if data.len() == 4096 => answer.push('!'),
        "cheats" => {}
        "hangs" => thread::sleep(Duration::from_secs(20)),
        "hangs-if-100" if data.len() == 100 => thread::sleep(Duration::from_secs(20)),
        "hangs-if-100" => {}
        "hangs-wrong" => {
            thread::sleep(Duration::from_secs(20));
            answer.push('!');
        }
        "big" => {
            hint::black_box(vec![1u8; 96 << 20]);
        }
        // 4096 バイトちょうどのときだけ、最後のバイトを数え忘れる
        "broken" if data.len() == 4096 => answer = count(&data[..4095]),
        "broken" => {}
        // 間違えるうえに、slow と同じだけ待つ
        "broken-slow" => {
            thread::sleep(Duration::from_millis(60));
            if data.len() == 4096 {
                answer.push('!');
            }
        }
        // 合計を変えずに、隣の数へ 1 つだけ移す。参照実装とはバイトが違う
        "shifts" if !data.is_empty() => {
            let mut all: Vec<i64> = answer.lines().map(|l| l.parse().unwrap()).collect();
            let from = all.iter().position(|&n| n > 0).unwrap();
            all[from] -= 1;
            all[(from + 1) % 256] += 1;
            answer = all.iter().map(|n| format!("{n}\n")).collect();
        }
        "shifts" => {}
        "nan" => answer = "NaN\n".into(),
        "exits" | "exits-too" if data.is_empty() => process::exit(3),
        "exits" | "exits-too" => {}
        // 出力先を受け取ったのに、作らない 2 つと、空のファイルを作るもの
        "nothing" => return,
        "empty" => answer.clear(),
        "stdout" | "promises" => return print!("{answer}"),
        "spreads" | "drops" => answer = spread(&data, args[3].parse().unwrap(), kind == "spreads"),
        // 走るたびに、入力の隣のファイルに 1 文字足す。7 回目と 5 回目だけ、答えを間違える
        "wavers" | "wavers-soon" => {
            let count = input.with_extension(kind);
            let times = fs::read(&count).map_or(0, |old| old.len()) + 1;
            fs::write(count, "x".repeat(times)).unwrap();
            if times == if kind == "wavers" { 7 } else { 5 } {
                answer.push('!');
            }
        }
        // 前の答えを使い回す 3 つ。trusts-time は入力の中身を、trusts-file は保存した答えを、確かめない
        "keeps" | "trusts-time" | "trusts-file" => {
            let about = fs::metadata(input).unwrap();
            let changed = about.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let key = if kind == "trusts-time" { format!("{}-{changed}", about.len()) } else { sum(&data) };
            let kept = Path::new(&args[3]).join(key);
            let old = fs::read(&kept).ok().and_then(|old| {
                let (mark, old) = old.split_at_checked(16)?;
                (kind == "trusts-file" || mark == sum(old).as_bytes()).then(|| old.to_vec())
            });
            if let Some(old) = old {
                return fs::write(out, old).unwrap();
            }
            fs::write(kept, sum(answer.as_bytes()) + &answer).unwrap();
        }
        _ => panic!("知らない種類です: {kind}"),
    }
    fs::write(out, answer).unwrap();
}
