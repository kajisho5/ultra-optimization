//! Reads a log of "time user action milliseconds" lines and prints, for every user, the number of lines, the total and
//! the largest time, and the 95th percentile, sorted by total (largest first), then by name. Damaged lines are counted.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Read;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut text = String::new();
    std::fs::File::open(&args[1]).unwrap().read_to_string(&mut text).unwrap();

    // Lowercased names, and the times of each user (same index).
    let mut names: Vec<String> = Vec::new();
    let mut times: Vec<Vec<u64>> = Vec::new();
    // Maps a raw name as it appears in the text to its user, so that a name seen before is not lowercased again.
    let mut by_raw: HashMap<&str, usize> = HashMap::new();
    // Maps a lowercased name to its user.
    let mut by_lower: HashMap<String, usize> = HashMap::new();
    let mut damaged: u64 = 0;
    for line in text.lines() {
        let mut parts = line.split(' ');
        let (Some(_), Some(raw), Some(_), Some(time_text), None) =
            (parts.next(), parts.next(), parts.next(), parts.next(), parts.next())
        else {
            damaged += 1;
            continue;
        };
        let Ok(time) = time_text.parse::<u64>() else {
            damaged += 1;
            continue;
        };
        let user = match by_raw.get(raw) {
            Some(&user) => user,
            None => {
                let lower = raw.to_lowercase();
                let user = match by_lower.get(&lower) {
                    Some(&user) => user,
                    None => {
                        let user = names.len();
                        names.push(lower.clone());
                        times.push(Vec::new());
                        by_lower.insert(lower, user);
                        user
                    }
                };
                by_raw.insert(raw, user);
                user
            }
        };
        times[user].push(time);
    }

    // The total, the largest and the 95th percentile do not depend on the order of the times.
    // The total wraps on overflow, as the sum did in the release build.
    let mut rows: Vec<(u64, &str, usize, u64, u64)> = Vec::with_capacity(names.len());
    for (name, user_times) in names.iter().zip(times.iter_mut()) {
        let count = user_times.len();
        let total = user_times.iter().fold(0u64, |sum, &time| sum.wrapping_add(time));
        let largest = user_times.iter().copied().max().unwrap();
        let at = (count * 95).div_ceil(100) - 1;
        let (_, percentile, _) = user_times.select_nth_unstable(at);
        rows.push((total, name.as_str(), count, largest, *percentile));
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let mut out = String::new();
    for row in &rows {
        writeln!(out, "{} {} {} {} {}", row.1, row.2, row.0, row.3, row.4).unwrap();
    }
    writeln!(out, "damaged {damaged}").unwrap();
    std::fs::write(&args[2], out).unwrap();
}
