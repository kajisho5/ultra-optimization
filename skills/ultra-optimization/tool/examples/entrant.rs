//! 試験で競わせる小さな候補。どれも「入力に、0〜255 のバイトがそれぞれ何回出るか」を書き出す
//!
//! 使い方: entrant 種類 入力 出力 [キャッシュのフォルダ]

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
use std::{env, fs, hint, process, thread};

fn count(data: &[u8]) -> String {
    let mut all = [0u64; 256];
    data.iter().for_each(|&b| all[usize::from(b)] += 1);
    all.map(|n| format!("{n}\n")).concat()
}
fn sum(data: &[u8]) -> String {
    format!("{:016x}", data.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (kind, input, out) = (args[0].as_str(), Path::new(&args[1]), &args[2]);
    let data = fs::read(input).unwrap();
    let mut answer = count(&data);
    match kind {
        "right" => {}
        "slow" => thread::sleep(Duration::from_millis(60)),
        "hangs" => thread::sleep(Duration::from_secs(20)),
        "big" => {
            hint::black_box(vec![1u8; 96 << 20]);
        }
        // 4096 バイトちょうどのときだけ、最後のバイトを数え忘れる
        "broken" if data.len() == 4096 => answer = count(&data[..4095]),
        "broken" => {}
        "exits" if data.is_empty() => process::exit(3),
        "exits" => {}
        "stdout" => return print!("{answer}"),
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
