//! Reads the reach on the first line and one point "x y" (whole numbers) per line after it. Prints how many pairs of
//! points are at most that far apart, and for each point (in order) the number of its neighbours.
//!
//! Rules the answer must keep (the original brute-force program is the reference):
//! - The test is `sqrt(d2 as f64) <= reach as f64`, where d2 is the squared distance computed in i64 with wrapping.
//!   A wrapped negative d2 gives NaN, so it never counts.
//! - Empty input, a point with fewer than two numbers (when there are at least two points), and bad numbers all end
//!   the program with a panic and no output file.
//!
//! How this version keeps those rules:
//! - Because sqrt and the conversion to f64 never decrease, the test is true for d2 in 0..=limit and false above.
//!   `largest_d2` finds that limit once, using the very same float test, so each pair needs only an integer compare.
//! - When every coordinate is small enough that d2 cannot wrap, points are put in square cells longer than any distance
//!   that can count. Only neighbouring cells are compared.
//! - Otherwise every pair is checked with the same wrapping arithmetic as the original.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let mut lines = text.lines();
    let reach: i64 = lines.next().map_or(0, |line| line.trim().parse().unwrap());
    let mut points: Vec<(i64, i64)> = Vec::new();
    let mut short = false;
    for line in lines {
        let mut nums = line.split_whitespace().map(|n| n.parse::<i64>().unwrap());
        let first = nums.next();
        let second = nums.next();
        // The rest of the numbers are still parsed, so a bad one panics as before.
        for _ in nums {}
        match (first, second) {
            (Some(x), Some(y)) => points.push((x, y)),
            _ => {
                short = true;
                points.push((0, 0));
            }
        }
    }
    let n = points.len();
    if n >= 2 && short {
        panic!("a point has fewer than two coordinates");
    }
    let mut neighbours = vec![0u32; n];
    let mut pairs = 0u64;
    let limit = largest_d2(reach);
    if n >= 2 && limit >= 0 {
        const SAFE: i64 = 1 << 30;
        let all_safe = points.iter().all(|&(x, y)| x > -SAFE && x < SAFE && y > -SAFE && y < SAFE);
        if all_safe {
            // No wrapping is possible, so d2 is exact. Two points that count lie in neighbouring cells.
            let side = (limit as f64).sqrt() as i64 + 2;
            let min_x = points.iter().map(|p| p.0).min().unwrap();
            let min_y = points.iter().map(|p| p.1).min().unwrap();
            let mut cells: Vec<(i64, i64, usize)> = points
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| ((x - min_x) / side, (y - min_y) / side, i))
                .collect();
            cells.sort_unstable();
            // (cell x, cell y, first index in `cells`, end index in `cells`)
            let mut ranges: Vec<(i64, i64, usize, usize)> = Vec::new();
            let mut start = 0;
            for i in 1..=n {
                if i == n || (cells[i].0, cells[i].1) != (cells[start].0, cells[start].1) {
                    ranges.push((cells[start].0, cells[start].1, start, i));
                    start = i;
                }
            }
            let count = |a: usize, b: usize, pairs: &mut u64, neighbours: &mut Vec<u32>| {
                let dx = points[a].0 - points[b].0;
                let dy = points[a].1 - points[b].1;
                if dx * dx + dy * dy <= limit {
                    neighbours[a] += 1;
                    neighbours[b] += 1;
                    *pairs += 1;
                }
            };
            for &(cx, cy, start, end) in &ranges {
                for i in start..end {
                    for j in i + 1..end {
                        count(cells[i].2, cells[j].2, &mut pairs, &mut neighbours);
                    }
                }
                for (dx, dy) in [(1, -1), (1, 0), (1, 1), (0, 1)] {
                    let target = (cx + dx, cy + dy);
                    if let Ok(k) = ranges.binary_search_by(|r| (r.0, r.1).cmp(&target)) {
                        let (_, _, other_start, other_end) = ranges[k];
                        for i in start..end {
                            for j in other_start..other_end {
                                count(cells[i].2, cells[j].2, &mut pairs, &mut neighbours);
                            }
                        }
                    }
                }
            }
        } else {
            // Wrapping arithmetic, as in the original. Each unordered pair gives one neighbour to each side.
            for a in 0..n {
                for b in a + 1..n {
                    let dx = points[a].0.wrapping_sub(points[b].0);
                    let dy = points[a].1.wrapping_sub(points[b].1);
                    let d2 = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
                    if d2 >= 0 && d2 <= limit {
                        neighbours[a] += 1;
                        neighbours[b] += 1;
                        pairs += 1;
                    }
                }
            }
        }
    }
    use std::fmt::Write as _;
    let mut out = String::with_capacity(16 * (n + 1));
    writeln!(out, "{}", pairs).unwrap();
    for n in &neighbours {
        writeln!(out, "{}", n).unwrap();
    }
    std::fs::write(&args[2], out).unwrap();
}

/// The largest whole number d2 >= 0 for which the original test `sqrt(d2) <= reach` is true, or -1 if none is.
fn largest_d2(reach: i64) -> i64 {
    let near_enough = |d2: i64| (d2 as f64).sqrt() <= reach as f64;
    if !near_enough(0) {
        return -1;
    }
    if near_enough(i64::MAX) {
        return i64::MAX;
    }
    let (mut yes, mut no) = (0i64, i64::MAX);
    while no - yes > 1 {
        let mid = yes + (no - yes) / 2;
        if near_enough(mid) {
            yes = mid;
        } else {
            no = mid;
        }
    }
    yes
}
