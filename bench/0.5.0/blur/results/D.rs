use std::cmp::min;

const REACH: usize = 8;

fn line_sums(a: &[u32], sums: &mut [u32]) {
    let n = a.len();
    let mut s: u32 = a[..n.min(REACH + 1)].iter().sum();
    for i in 0..n {
        if i > 0 {
            if i + REACH < n {
                s += a[i + REACH];
            }
            if i > REACH {
                s -= a[i - REACH - 1];
            }
        }
        sums[i] = s;
    }
}

fn line_count(n: usize, i: usize) -> u32 {
    let lo = i.saturating_sub(REACH);
    let hi = (i + REACH).min(n - 1);
    (hi - lo + 1) as u32
}

/// One blur pass over a picture stored row by row (index y * width + x).
fn blur(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut across = vec![0u32; width * height];
    let mut row_in = vec![0u32; width];
    let mut row_out = vec![0u32; width];
    for y in 0..height {
        for x in 0..width {
            row_in[x] = src[y * width + x] as u32;
        }
        line_sums(&row_in, &mut row_out);
        across[y * width..(y + 1) * width].copy_from_slice(&row_out);
    }
    let mut to = vec![0u8; width * height];
    let mut acc = vec![0u32; width];
    for y in 0..min(height, REACH + 1) {
        for x in 0..width {
            acc[x] += across[y * width + x];
        }
    }
    for y in 0..height {
        if y > 0 {
            if y + REACH < height {
                for x in 0..width {
                    acc[x] += across[(y + REACH) * width + x];
                }
            }
            if y > REACH {
                for x in 0..width {
                    acc[x] -= across[(y - REACH - 1) * width + x];
                }
            }
        }
        let cy = line_count(height, y);
        for x in 0..width {
            to[y * width + x] = (acc[x] / (line_count(width, x) * cy)) as u8;
        }
    }
    to
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let number = |at: usize| u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    let (width, height) = (number(0), number(4));
    let pixels = &data[8..8 + width * height];
    let picture = blur(pixels, width, height);
    let picture = blur(&picture, width, height);
    let mut out = data[..8].to_vec();
    out.extend_from_slice(&picture);
    std::fs::write(&args[2], out).unwrap();
}
