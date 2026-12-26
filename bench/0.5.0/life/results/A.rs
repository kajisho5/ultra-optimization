//! Reads a grid ('#' is a living cell, anything else a dead one), plays 100 steps of the game of life on it, and writes
//! it with '#' and '.'. The edges are connected: left of the first column is the last one, above the first row the last.
//! The first line sets the width. Longer lines are cut, and missing cells are dead.
//!
//! Grids of at least 3 by 3 cells use one bit per cell, 64 cells per word. Smaller grids keep the plain loop, because
//! there the eight neighbours are not all different cells (the wrap-around then counts a cell twice).
const STEPS: usize = 100;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let height = lines.len();
    let width = if height == 0 { 0 } else { lines[0].chars().count() };
    let words = width.div_ceil(64);
    let mut cur = vec![0u64; height * words];
    for (y, line) in lines.iter().enumerate() {
        for (x, c) in line.chars().take(width).enumerate() {
            if c == '#' {
                cur[y * words + x / 64] |= 1u64 << (x % 64);
            }
        }
    }
    let mut out: Vec<u8> = Vec::with_capacity(height * (width + 1));
    if height < 3 || width < 3 {
        let mut grid = vec![vec![false; width]; height];
        for y in 0..height {
            for x in 0..width {
                grid[y][x] = (cur[y * words + x / 64] >> (x % 64)) & 1 == 1;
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
        for row in &grid {
            for &alive in row {
                out.push(if alive { b'#' } else { b'.' });
            }
            out.push(b'\n');
        }
    } else {
        let (h, w) = (height, width);
        // Bits past the width are always 0. The last word keeps only the valid bits.
        let last_mask: u64 = if w % 64 == 0 { !0 } else { (1u64 << (w % 64)) - 1 };
        let top_word = (w - 1) / 64;
        let top_bit = (w - 1) % 64;
        let mut left = vec![0u64; h * words];
        let mut right = vec![0u64; h * words];
        let mut next = vec![0u64; h * words];
        for _ in 0..STEPS {
            // left[x] is the cell at x - 1, right[x] the cell at x + 1, both with wrap-around.
            for y in 0..h {
                let row = &cur[y * words..(y + 1) * words];
                let l = &mut left[y * words..(y + 1) * words];
                let r = &mut right[y * words..(y + 1) * words];
                for i in 0..words {
                    let hi = if i + 1 < words { row[i + 1] << 63 } else { 0 };
                    r[i] = (row[i] >> 1) | hi;
                    let lo = if i > 0 { row[i - 1] >> 63 } else { 0 };
                    l[i] = (row[i] << 1) | lo;
                }
                r[top_word] |= (row[0] & 1) << top_bit;
                l[top_word] &= last_mask;
                l[0] |= (row[top_word] >> top_bit) & 1;
            }
            for y in 0..h {
                let up = (y + h - 1) % h;
                let down = (y + 1) % h;
                let (ru, rm, rd) = (up * words, y * words, down * words);
                for i in 0..words {
                    let alive = cur[rm + i];
                    let neighbours = [
                        cur[ru + i],
                        cur[rd + i],
                        left[ru + i],
                        right[ru + i],
                        left[rd + i],
                        right[rd + i],
                        left[rm + i],
                        right[rm + i],
                    ];
                    // Count the eight neighbours bit by bit, modulo 8 (a count of 8 is never 2 or 3).
                    let (mut c0, mut c1, mut c2) = (0u64, 0u64, 0u64);
                    for x in neighbours {
                        let k0 = c0 & x;
                        c0 ^= x;
                        let k1 = c1 & k0;
                        c1 ^= k0;
                        c2 ^= k1;
                    }
                    // Count 3 lives, or count 2 and already alive.
                    next[rm + i] = c1 & !c2 & (c0 | alive);
                }
                next[rm + words - 1] &= last_mask;
            }
            std::mem::swap(&mut cur, &mut next);
        }
        for y in 0..h {
            for x in 0..w {
                let alive = (cur[y * words + x / 64] >> (x % 64)) & 1 == 1;
                out.push(if alive { b'#' } else { b'.' });
            }
            out.push(b'\n');
        }
    }
    std::fs::write(&args[2], out).unwrap();
}
