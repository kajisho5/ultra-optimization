//! Reads a grid ('#' is a living cell, anything else a dead one), plays 100 steps of the game of life on it, and writes
//! it with '#' and '.'. The edges are connected: left of the first column is the last one, above the first row the last.
//! The first line sets the width. Longer lines are cut, and missing cells are dead.
const STEPS: usize = 100;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let height = lines.len();
    let width = if height == 0 { 0 } else { lines[0].chars().count() };
    let out = if width < 3 || height < 3 {
        let chars: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
        play_plain(&chars, width, height)
    } else {
        play_bits(&lines, width, height)
    };
    std::fs::write(&args[2], out).unwrap();
}

/// For grids smaller than 3 in some direction, the 8 neighbours are not 8 different cells
/// (a row or column is counted twice, and a cell can count itself). This keeps the plain rule.
fn play_plain(lines: &[Vec<char>], width: usize, height: usize) -> Vec<u8> {
    let mut grid = vec![vec![false; width]; height];
    for y in 0..height {
        for x in 0..width {
            grid[y][x] = x < lines[y].len() && lines[y][x] == '#';
        }
    }
    for _ in 0..STEPS {
        let mut next = vec![vec![false; width]; height];
        for y in 0..height {
            for x in 0..width {
                let mut around = 0;
                for dy in [height - 1, 0, 1] {
                    for dx in [width - 1, 0, 1] {
                        if (dy != 0 || dx != 0) && grid[(y + dy) % height][(x + dx) % width] {
                            around += 1;
                        }
                    }
                }
                next[y][x] = around == 3 || (grid[y][x] && around == 2);
            }
        }
        grid = next;
    }
    let mut out = String::new();
    for row in &grid {
        for &alive in row {
            out.push(if alive { '#' } else { '.' });
        }
        out.push('\n');
    }
    out.into_bytes()
}

/// Width and height are at least 3, so the 8 neighbours are 8 different cells.
/// Each row is kept as bits (cell x is bit x % 64 of word x / 64). The 3-cell sums of
/// every row are added up bit by bit, 64 cells at a time.
fn play_bits(lines: &[&str], width: usize, height: usize) -> Vec<u8> {
    let w = width;
    let h = height;
    let nw = w.div_ceil(64);
    let last_bit = (w - 1) % 64;
    let last_mask: u64 = if last_bit == 63 { !0 } else { (1u64 << (last_bit + 1)) - 1 };

    let mut grid = vec![0u64; h * nw];
    for (y, line) in lines.iter().enumerate() {
        for (x, ch) in line.chars().take(w).enumerate() {
            if ch == '#' {
                grid[y * nw + x / 64] |= 1u64 << (x % 64);
            }
        }
    }

    let mut next = vec![0u64; h * nw];
    let mut lo = vec![0u64; h * nw];
    let mut hi = vec![0u64; h * nw];
    for _ in 0..STEPS {
        // For every row: the sum of the cell to the left, the cell and the cell to the right,
        // as two bit planes (lo = bit 0, hi = bit 1).
        for y in 0..h {
            let row = &grid[y * nw..(y + 1) * nw];
            let wrap_left = (row[nw - 1] >> last_bit) & 1;
            let wrap_right = row[0] & 1;
            for i in 0..nw {
                let c = row[i];
                let l = ((c << 1) | if i == 0 { wrap_left } else { row[i - 1] >> 63 }) & if i + 1 == nw { last_mask } else { !0 };
                let r = (c >> 1) | if i + 1 == nw { wrap_right << last_bit } else { row[i + 1] << 63 };
                let s_lo = l ^ c ^ r;
                let s_hi = (l & c) | (r & (l ^ c));
                lo[y * nw + i] = s_lo;
                hi[y * nw + i] = s_hi;
            }
        }

        for y in 0..h {
            let up = (y + h - 1) % h;
            let dn = (y + 1) % h;
            for i in 0..nw {
                let (ul, uh) = (lo[up * nw + i], hi[up * nw + i]);
                let (cl, ch) = (lo[y * nw + i], hi[y * nw + i]);
                let (dl, dh) = (lo[dn * nw + i], hi[dn * nw + i]);
                // Add the three 2-bit sums: the total t (0 to 9) is in t0..t3.
                let s0 = ul ^ cl;
                let k0 = ul & cl;
                let s1 = uh ^ ch ^ k0;
                let s2 = (uh & ch) | (k0 & (uh ^ ch));
                let t0 = s0 ^ dl;
                let k1 = s0 & dl;
                let t1 = s1 ^ dh ^ k1;
                let k2 = (s1 & dh) | (k1 & (s1 ^ dh));
                let t2 = s2 ^ k2;
                let t3 = s2 & k2;
                // total 3 (dead or alive) or 4 (alive with 3 neighbours)
                let cur = grid[y * nw + i];
                next[y * nw + i] = !t3 & ((t0 & t1 & !t2) | (cur & !t0 & !t1 & t2));
            }
        }
        std::mem::swap(&mut grid, &mut next);
    }

    let mut out = Vec::with_capacity(h * (w + 1));
    for y in 0..h {
        for x in 0..w {
            let alive = (grid[y * nw + x / 64] >> (x % 64)) & 1;
            out.push(if alive == 1 { b'#' } else { b'.' });
        }
        out.push(b'\n');
    }
    out
}
