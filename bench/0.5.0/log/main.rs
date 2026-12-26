//! Reads a log of "time user action milliseconds" lines and prints, for every user, the number of lines, the total and
//! the largest time, and the 95th percentile, sorted by total (largest first), then by name. Damaged lines are counted.
use std::io::Read;

struct User {
    name: String,
    times: Vec<u64>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut text = String::new();
    std::fs::File::open(&args[1]).unwrap().read_to_string(&mut text).unwrap();
    let mut users: Vec<User> = Vec::new();
    let mut damaged = 0;
    for line in text.lines() {
        let parts: Vec<String> = line.split(' ').map(|part| part.to_string()).collect();
        if parts.len() != 4 {
            damaged += 1;
            continue;
        }
        let time: u64 = match parts[3].parse() {
            Ok(time) => time,
            Err(_) => {
                damaged += 1;
                continue;
            }
        };
        let name = parts[1].to_lowercase();
        let mut found = false;
        for user in users.iter_mut() {
            if user.name == name {
                user.times.push(time);
                found = true;
            }
        }
        if !found {
            users.push(User { name: name.clone(), times: vec![time] });
        }
    }
    let mut rows: Vec<(String, usize, u64, u64, u64)> = Vec::new();
    for user in &users {
        let mut sorted = user.times.clone();
        sorted.sort();
        let total: u64 = sorted.iter().sum();
        let at = (sorted.len() * 95).div_ceil(100) - 1;
        rows.push((user.name.clone(), sorted.len(), total, sorted[sorted.len() - 1], sorted[at]));
    }
    rows.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    let mut out = String::new();
    for row in &rows {
        out = out + &format!("{} {} {} {} {}\n", row.0, row.1, row.2, row.3, row.4);
    }
    out = out + &format!("damaged {damaged}\n");
    std::fs::write(&args[2], out).unwrap();
}
