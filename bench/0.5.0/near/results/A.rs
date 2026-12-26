//! Reads the reach on the first line and one point "x y" (whole numbers) per line after it. Prints how many pairs of
//! points are at most that far apart, and for each point (in order) the number of its neighbours.
//!
//! Points are sorted into square cells whose side is the reach plus 2, so only points in the same or in a neighbouring
//! cell are compared. Every candidate pair is still judged by the same floating point test as before. Input outside the
//! checked range (coordinates above LIMIT, rows with fewer than two numbers, one point or none) keeps the original
//! all-pairs loop, so its answer and its failures do not change.
use std::fmt::Write;

/// Coordinates within this size take the cell path. Then no product or sum in the test can overflow an i64.
const LIMIT: i64 = 1_000_000_000;
/// Reaches above this are capped for the cell size. On the cell path every coordinate difference is below 2^40.
const CELL_CAP: i64 = 1 << 40;

/// A cell: its x and y key, then the first and the end index of its points in the sorted order.
type Cell = (i64, i64, usize, usize);

/// What the counting threads read. Points are in sorted order, so each cell is a run of indices.
struct Grid<'a> {
    cells: &'a [Cell],
    xs: &'a [i64],
    ys: &'a [i64],
    /// `d2 <= lo` is within reach and `d2 >= hi` is not. Both are proved to agree with the float test.
    lo: i64,
    hi: i64,
    reach: f64,
}

/// Counts, for each point in the cells `mine`, its neighbours among the points of the 3 x 3 block of cells around
/// its own cell. `cnt[i - base]` is the count of the point at sorted index `i`.
fn count(grid: &Grid, mine: &[Cell], base: usize, cnt: &mut [u32]) {
    for dx_cell in -1..=1 {
        for dy_cell in -1..=1 {
            // Both the cells and their shifted keys are sorted, so one moving pointer finds every neighbour cell.
            let mut j = 0;
            for &(cx, cy, s0, s1) in mine {
                let key = (cx + dx_cell, cy + dy_cell);
                while j < grid.cells.len() && (grid.cells[j].0, grid.cells[j].1) < key {
                    j += 1;
                }
                if j == grid.cells.len() || (grid.cells[j].0, grid.cells[j].1) != key {
                    continue;
                }
                let (_, _, t0, t1) = grid.cells[j];
                for i in s0..s1 {
                    let (xi, yi) = (grid.xs[i], grid.ys[i]);
                    let mut found = 0u32;
                    for k in t0..t1 {
                        if k != i {
                            let dx = xi - grid.xs[k];
                            let dy = yi - grid.ys[k];
                            let d2 = dx * dx + dy * dy;
                            let within = if d2 <= grid.lo {
                                true
                            } else if d2 >= grid.hi {
                                false
                            } else {
                                (d2 as f64).sqrt() <= grid.reach
                            };
                            found += within as u32;
                        }
                    }
                    cnt[i - base] += found;
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let mut lines = text.lines();
    let reach: i64 = lines.next().map_or(0, |line| line.trim().parse().unwrap());

    // Every number of every point line, row after row. Row `a` is `flat[off[a]..off[a + 1]]`.
    let mut flat: Vec<i64> = Vec::new();
    let mut off: Vec<usize> = vec![0];
    for line in lines {
        for token in line.split_whitespace() {
            flat.push(token.parse::<i64>().unwrap());
        }
        off.push(flat.len());
    }
    let n = off.len() - 1;

    let mut neighbours = vec![0u32; n];
    let mut pairs = 0u64;
    let fast = n >= 2
        && (0..n).all(|a| {
            let row = &flat[off[a]..off[a + 1]];
            row.len() >= 2 && (-LIMIT..=LIMIT).contains(&row[0]) && (-LIMIT..=LIMIT).contains(&row[1])
        });

    if fast {
        // A reach below zero is never met: distances are at least zero, and the test is `far <= reach`.
        if reach >= 0 {
            let xs: Vec<i64> = (0..n).map(|a| flat[off[a]]).collect();
            let ys: Vec<i64> = (0..n).map(|a| flat[off[a] + 1]).collect();
            let side = reach.min(CELL_CAP) + 2;
            let mut keyed: Vec<(i64, i64, u32)> = (0..n)
                .map(|a| (xs[a].div_euclid(side), ys[a].div_euclid(side), a as u32))
                .collect();
            keyed.sort_unstable();
            let mut cells: Vec<Cell> = Vec::new();
            for (i, &(cx, cy, _)) in keyed.iter().enumerate() {
                match cells.last_mut() {
                    Some(cell) if cell.0 == cx && cell.1 == cy => cell.3 = i + 1,
                    _ => cells.push((cx, cy, i, i + 1)),
                }
            }
            let sxs: Vec<i64> = keyed.iter().map(|k| xs[k.2 as usize]).collect();
            let sys: Vec<i64> = keyed.iter().map(|k| ys[k.2 as usize]).collect();
            let (lo, hi) = if reach <= 2_000_000_000 {
                let lo = if reach >= 1 { (reach - 1) * (reach - 1) } else { -1 };
                (lo, (reach + 2) * (reach + 2))
            } else {
                (-1, i64::MAX)
            };
            let grid = Grid { cells: &cells, xs: &sxs, ys: &sys, lo, hi, reach: reach as f64 };

            // Two threads, one per core. Each owns the counts of its own cells, so the counts are split in two.
            let mut cnt = vec![0u32; n];
            let c_mid = cells.partition_point(|c| c.2 < n / 2);
            let p_mid = if c_mid < cells.len() { cells[c_mid].2 } else { n };
            let (cnt_a, cnt_b) = cnt.split_at_mut(p_mid);
            let (cells_a, cells_b) = cells.split_at(c_mid);
            let g = &grid;
            std::thread::scope(|s| {
                s.spawn(move || count(g, cells_a, 0, cnt_a));
                count(g, cells_b, p_mid, cnt_b);
            });
            for (i, k) in keyed.iter().enumerate() {
                neighbours[k.2 as usize] = cnt[i];
            }
            pairs = neighbours.iter().map(|&c| c as u64).sum();
        }
    } else {
        for a in 0..n {
            for b in 0..n {
                if a != b {
                    let pa = &flat[off[a]..off[a + 1]];
                    let pb = &flat[off[b]..off[b + 1]];
                    let dx = pa[0] - pb[0];
                    let dy = pa[1] - pb[1];
                    let far = ((dx * dx + dy * dy) as f64).sqrt();
                    if far <= reach as f64 {
                        neighbours[a] += 1;
                        pairs += 1;
                    }
                }
            }
        }
    }

    let mut out = format!("{}\n", pairs / 2);
    for n in &neighbours {
        writeln!(out, "{}", n).unwrap();
    }
    std::fs::write(&args[2], out).unwrap();
}
