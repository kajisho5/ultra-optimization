//! Reads the reach on the first line and one point "x y" (whole numbers) per line after it. Prints how many pairs of
//! points are at most that far apart, and for each point (in order) the number of its neighbours.
use std::fmt::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let out = fast(&text).unwrap_or_else(|| slow(&text));
    std::fs::write(&args[2], out).unwrap();
}

/// Reads the whole numbers of one line into `out`. Any other byte, a sign in the wrong place or a number of more
/// than 18 digits gives None, and then the slow path runs and behaves as it always did.
fn numbers(line: &[u8], out: &mut Vec<i64>) -> Option<()> {
    let mut i = 0;
    while i < line.len() {
        if matches!(line[i], b' ' | b'\t' | b'\r') {
            i += 1;
            continue;
        }
        let neg = line[i] == b'-';
        if neg {
            i += 1;
        }
        let start = i;
        while i < line.len() && line[i].is_ascii_digit() {
            i += 1;
        }
        let digits = i - start;
        if digits == 0 || digits > 18 {
            return None;
        }
        if i < line.len() && !matches!(line[i], b' ' | b'\t' | b'\r') {
            return None;
        }
        let mut v: i64 = 0;
        for &d in &line[start..i] {
            v = v * 10 + (d - b'0') as i64;
        }
        out.push(if neg { -v } else { v });
    }
    Some(())
}

/// The fast path. Only for input that is well formed and has small coordinates, so that no sum overflows and the
/// grid can be trusted. Everything else returns None and goes to `slow`.
fn fast(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut lines: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    if bytes.is_empty() || bytes.last() == Some(&b'\n') {
        lines.pop();
    }
    if lines.is_empty() {
        return Some("0\n".to_string());
    }
    let mut tmp = Vec::new();
    numbers(lines[0], &mut tmp)?;
    if tmp.len() != 1 {
        return None;
    }
    let reach = tmp[0];
    if !(0..=(1i64 << 40)).contains(&reach) {
        return None;
    }
    let mut pts: Vec<(i64, i64)> = Vec::with_capacity(lines.len());
    for line in &lines[1..] {
        tmp.clear();
        numbers(line, &mut tmp)?;
        if tmp.len() < 2 {
            return None;
        }
        let (x, y) = (tmp[0], tmp[1]);
        if x.abs() >= 1 << 30 || y.abs() >= 1 << 30 {
            return None;
        }
        pts.push((x, y));
    }
    let n = pts.len();
    if n == 0 {
        return Some("0\n".to_string());
    }
    let minx = pts.iter().map(|p| p.0).min().unwrap();
    let miny = pts.iter().map(|p| p.1).min().unwrap();
    // Square cells of width reach + 1: two points within reach lie in the same or neighbouring cells.
    let c = reach + 1;
    let cell: Vec<(i64, i64)> = pts.iter().map(|&(x, y)| ((x - minx) / c, (y - miny) / c)).collect();
    let maxcy = cell.iter().map(|k| k.1).max().unwrap();
    // A cell (cx, cy) gets the key cx * h + cy + 1, so the three cells of one column sit in one run of keys.
    let h = maxcy + 3;
    let mut order: Vec<usize> = (0..n).collect();
    let key_of = |i: usize| cell[i].0 * h + cell[i].1 + 1;
    order.sort_unstable_by_key(|&i| key_of(i));
    let keys: Vec<i64> = order.iter().map(|&i| key_of(i)).collect();
    // The points in sorted order, so that the scan below reads memory in order.
    let sx: Vec<i64> = order.iter().map(|&i| pts[i].0).collect();
    let sy: Vec<i64> = order.iter().map(|&i| pts[i].1).collect();
    let limit = reach as f64;
    // Below 2^25 a squared test decides almost every pair with no square root. The square root is only needed
    // between reach^2 and (reach + 1)^2, which no whole-number squared distance can hit, so the answer is the same.
    let small = reach <= 1 << 25;
    let r2 = reach * reach;
    let r1 = (reach + 1) * (reach + 1);
    let mut nb = vec![0u32; n];
    let mut pairs = 0u64;
    for p in 0..n {
        let (ax, ay) = (sx[p], sy[p]);
        let (cx, cy) = (cell[order[p]].0, cell[order[p]].1);
        for gx in cx - 1..=cx + 1 {
            let lo = gx * h + cy;
            let s = keys.partition_point(|&k| k < lo);
            let e = s + keys[s..].partition_point(|&k| k <= lo + 2);
            for q in s.max(p + 1)..e {
                let dx = ax - sx[q];
                let dy = ay - sy[q];
                let d2 = dx * dx + dy * dy;
                let near = if small && d2 <= r2 {
                    true
                } else if small && d2 >= r1 {
                    false
                } else {
                    ((d2 as f64).sqrt()) <= limit
                };
                if near {
                    nb[p] += 1;
                    nb[q] += 1;
                    pairs += 1;
                }
            }
        }
    }
    // Back to the input order.
    let mut by_input = vec![0u32; n];
    for (p, &i) in order.iter().enumerate() {
        by_input[i] = nb[p];
    }
    let mut out = String::with_capacity(16 + 7 * n);
    writeln!(out, "{}", pairs).unwrap();
    for v in &by_input {
        writeln!(out, "{}", v).unwrap();
    }
    Some(out)
}

/// The original program, unchanged in what it computes. Used for every input the fast path does not accept.
fn slow(text: &str) -> String {
    let mut lines = text.lines();
    let reach: i64 = lines.next().map_or(0, |line| line.trim().parse().unwrap());
    let mut points: Vec<Vec<i64>> = Vec::new();
    for line in lines {
        points.push(line.split_whitespace().map(|n| n.parse().unwrap()).collect());
    }
    let mut neighbours = vec![0u32; points.len()];
    let mut pairs = 0u64;
    for a in 0..points.len() {
        for b in 0..points.len() {
            if a != b {
                let dx = points[a][0] - points[b][0];
                let dy = points[a][1] - points[b][1];
                let far = ((dx * dx + dy * dy) as f64).sqrt();
                if far <= reach as f64 {
                    neighbours[a] += 1;
                    pairs += 1;
                }
            }
        }
    }
    let mut out = format!("{}\n", pairs / 2);
    for n in &neighbours {
        out.push_str(&n.to_string());
        out.push('\n');
    }
    out
}
