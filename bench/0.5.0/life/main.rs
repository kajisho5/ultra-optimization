//! Reads a grid ('#' is a living cell, anything else a dead one), plays 100 steps of the game of life on it, and writes
//! it with '#' and '.'. The edges are connected: left of the first column is the last one, above the first row the last.
//! The first line sets the width. Longer lines are cut, and missing cells are dead.
const STEPS: usize = 100;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let lines: Vec<Vec<char>> = text.lines().map(|line| line.chars().collect()).collect();
    let height = lines.len();
    let width = if height == 0 { 0 } else { lines[0].len() };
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
    std::fs::write(&args[2], out).unwrap();
}
