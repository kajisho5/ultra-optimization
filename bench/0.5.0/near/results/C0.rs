//! Reads the reach on the first line and one point "x y" (whole numbers) per line after it. Prints how many pairs of
//! points are at most that far apart, and for each point (in order) the number of its neighbours.
//!
//! Fast path: cells as wide as the reach, so each point only looks at the 9 cells around it. It is used when every
//! coordinate and the reach are within 2^25 in size, and the reach is at least 0. There, comparing the squared
//! whole-number distance with reach*reach gives the same answer as the original test with square roots in floating
//! point: the squares are exact, and rounding cannot move a square root across the reach for these sizes.
//! Every other input (short lines, big numbers, negative reach) goes through the original loop, kept as it was.
use std::collections::HashMap;
use std::fmt::Write as _;

const LIMIT: i64 = 1 << 25;

/// The original loop. Returns the printed pair count and the neighbour counts.
fn count_all(points: &[Vec<i64>], reach: i64) -> (u64, Vec<u32>) {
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
    (pairs / 2, neighbours)
}

/// Runs `count` for every point index, on two threads when there are many points. Each point gets its own slot,
/// so the order of the answers never depends on the timing.
fn per_point<F: Fn(usize) -> u32 + Sync>(n: usize, count: F) -> Vec<u32> {
    let mut out = vec![0u32; n];
    let threads = if n < 4096 {
        1
    } else {
        std::thread::available_parallelism().map_or(1, |t| t.get()).min(8)
    };
    let chunk = n.div_ceil(threads).max(1);
    let count = &count;
    std::thread::scope(|s| {
        for (k, part) in out.chunks_mut(chunk).enumerate() {
            s.spawn(move || {
                for (o, slot) in part.iter_mut().enumerate() {
                    *slot = count(k * chunk + o);
                }
            });
        }
    });
    out
}

/// Grid of cells in one flat array (used when the bounding box of the cells is not too big).
fn count_dense(xy: &[(i64, i64)], cell: i64, r2: i64) -> Option<Vec<u32>> {
    let n = xy.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let key = |x: i64, y: i64| (x.div_euclid(cell), y.div_euclid(cell));
    let (mut minx, mut maxx, mut miny, mut maxy) = (i64::MAX, i64::MIN, i64::MAX, i64::MIN);
    for &(x, y) in xy {
        let (cx, cy) = key(x, y);
        minx = minx.min(cx);
        maxx = maxx.max(cx);
        miny = miny.min(cy);
        maxy = maxy.max(cy);
    }
    // One empty cell of padding on every side, so the 3x3 block never leaves the array.
    let w = maxx - minx + 3;
    let h = maxy - miny + 3;
    if w * h > 16 * n as i64 + 65536 {
        return None;
    }
    let (w, h) = (w as usize, h as usize);
    let ids: Vec<usize> = xy
        .iter()
        .map(|&(x, y)| {
            let (cx, cy) = key(x, y);
            (cx - minx + 1) as usize * h + (cy - miny + 1) as usize
        })
        .collect();
    let mut start = vec![0u32; w * h + 1];
    for &c in &ids {
        start[c + 1] += 1;
    }
    for c in 0..w * h {
        start[c + 1] += start[c];
    }
    let mut fill = start.clone();
    let mut order = vec![0u32; n];
    for (i, &c) in ids.iter().enumerate() {
        order[fill[c] as usize] = i as u32;
        fill[c] += 1;
    }
    let hh = h as isize;
    Some(per_point(n, |i| {
        let (x, y) = xy[i];
        let base = ids[i] as isize;
        let mut c = 0u32;
        for di in [-hh, 0, hh] {
            for dj in -1isize..=1 {
                let cell_id = (base + di + dj) as usize;
                for &j in &order[start[cell_id] as usize..start[cell_id + 1] as usize] {
                    let j = j as usize;
                    if j != i {
                        let dx = x - xy[j].0;
                        let dy = y - xy[j].1;
                        if dx * dx + dy * dy <= r2 {
                            c += 1;
                        }
                    }
                }
            }
        }
        c
    }))
}

/// Grid version of the same count, for inputs inside the fast-path range.
fn count_grid(xy: &[(i64, i64)], reach: i64) -> (u64, Vec<u32>) {
    let cell = reach.max(1);
    let r2 = reach * reach;
    let neighbours = match count_dense(xy, cell, r2) {
        Some(found) => found,
        None => {
            let key = |x: i64, y: i64| (x.div_euclid(cell), y.div_euclid(cell));
            let mut grid: HashMap<(i64, i64), Vec<u32>> = HashMap::new();
            for (i, &(x, y)) in xy.iter().enumerate() {
                grid.entry(key(x, y)).or_default().push(i as u32);
            }
            per_point(xy.len(), |i| {
                let (x, y) = xy[i];
                let (cx, cy) = key(x, y);
                let mut c = 0u32;
                for gx in cx - 1..=cx + 1 {
                    for gy in cy - 1..=cy + 1 {
                        if let Some(list) = grid.get(&(gx, gy)) {
                            for &j in list {
                                let j = j as usize;
                                if j != i {
                                    let dx = x - xy[j].0;
                                    let dy = y - xy[j].1;
                                    if dx * dx + dy * dy <= r2 {
                                        c += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                c
            })
        }
    };
    let total: u64 = neighbours.iter().map(|&c| c as u64).sum();
    (total / 2, neighbours)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let mut lines = text.lines();
    let reach: i64 = lines.next().map_or(0, |line| line.trim().parse().unwrap());
    // The first two numbers of each line, and whether the line had at least two (the original stops on a short one).
    let mut xy: Vec<(i64, i64)> = Vec::new();
    let mut has_two: Vec<bool> = Vec::new();
    for line in lines {
        let mut vals = [0i64; 2];
        let mut count = 0usize;
        for token in line.split_whitespace() {
            let v: i64 = token.parse().unwrap();
            if count < 2 {
                vals[count] = v;
            }
            count += 1;
        }
        xy.push((vals[0], vals[1]));
        has_two.push(count >= 2);
    }
    let as_points = || -> Vec<Vec<i64>> {
        xy.iter()
            .zip(&has_two)
            .map(|(&(x, y), &ok)| if ok { vec![x, y] } else { Vec::new() })
            .collect()
    };
    let in_range = |v: i64| (-LIMIT..=LIMIT).contains(&v);
    let (pairs, neighbours) = if has_two.iter().any(|&ok| !ok) {
        count_all(&as_points(), reach)
    } else if reach < 0 {
        // Nothing is at a negative distance, so nothing is within a negative reach.
        (0, vec![0u32; xy.len()])
    } else if in_range(reach) && xy.iter().all(|&(x, y)| in_range(x) && in_range(y)) {
        count_grid(&xy, reach)
    } else {
        count_all(&as_points(), reach)
    };
    let mut out = String::with_capacity(16 + neighbours.len() * 6);
    writeln!(out, "{}", pairs).unwrap();
    for n in &neighbours {
        writeln!(out, "{}", n).unwrap();
    }
    std::fs::write(&args[2], out).unwrap();
}
