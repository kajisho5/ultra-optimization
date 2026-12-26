// Reads "time user action milliseconds" lines and prints, for every user (name lowercased), the number of lines,
// the total (wrapping), the largest time and the 95th percentile, sorted by total (largest first), then by name.
// Damaged lines (not exactly 4 fields, or a time that str::parse::<u64> refuses) are counted and printed last.
// The text is cut after a LF into two halves, scanned on two threads and merged. Same output as the reference.
use std::collections::HashMap;

struct Part {
    names: Vec<String>,
    times: Vec<Vec<u64>>,
    index: HashMap<String, usize>,
    damaged: usize,
}

fn scan(text: &str) -> Part {
    let mut part = Part { names: Vec::new(), times: Vec::new(), index: HashMap::new(), damaged: 0 };
    let mut key = String::new();
    for line in text.lines() {
        let mut parts = [""; 4];
        let mut n = 0;
        for piece in line.split(' ') {
            if n == 4 {
                n = 5;
                break;
            }
            parts[n] = piece;
            n += 1;
        }
        if n != 4 {
            part.damaged += 1;
            continue;
        }
        let time: u64 = match parts[3].parse() {
            Ok(time) => time,
            Err(_) => {
                part.damaged += 1;
                continue;
            }
        };
        let name = parts[1];
        key.clear();
        if name.is_ascii() {
            for c in name.chars() {
                key.push(c.to_ascii_lowercase());
            }
        } else {
            key.push_str(&name.to_lowercase());
        }
        let slot = match part.index.get(key.as_str()) {
            Some(&slot) => slot,
            None => {
                let slot = part.names.len();
                part.index.insert(key.clone(), slot);
                part.names.push(key.clone());
                part.times.push(Vec::new());
                slot
            }
        };
        part.times[slot].push(time);
    }
    part
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let bytes = text.as_bytes();
    let mid = bytes.len() / 2;
    let cut = match bytes[mid..].iter().position(|&b| b == b'\n') {
        Some(pos) => mid + pos + 1,
        None => bytes.len(),
    };
    let (first, second) = text.split_at(cut);
    let (mut all, rest) = std::thread::scope(|s| {
        let handle = s.spawn(|| scan(second));
        let first = scan(first);
        (first, handle.join().unwrap())
    });
    all.damaged += rest.damaged;
    for (name, ts) in rest.names.into_iter().zip(rest.times) {
        match all.index.get(name.as_str()) {
            Some(&slot) => all.times[slot].extend(ts),
            None => {
                let slot = all.names.len();
                all.index.insert(name.clone(), slot);
                all.names.push(name);
                all.times.push(ts);
            }
        }
    }
    let mut rows: Vec<(String, usize, u64, u64, u64)> = Vec::with_capacity(all.names.len());
    for (name, mut sorted) in all.names.into_iter().zip(all.times) {
        let count = sorted.len();
        let total = sorted.iter().fold(0u64, |acc, &t| acc.wrapping_add(t));
        let max = *sorted.iter().max().unwrap();
        let at = (count * 95).div_ceil(100) - 1;
        let (_, p95, _) = sorted.select_nth_unstable(at);
        rows.push((name, count, total, max, *p95));
    }
    rows.sort_unstable_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    let mut out = String::new();
    for row in &rows {
        out.push_str(&format!("{} {} {} {} {}\n", row.0, row.1, row.2, row.3, row.4));
    }
    out.push_str(&format!("damaged {}\n", all.damaged));
    std::fs::write(&args[2], out).unwrap();
}
