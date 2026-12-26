//! Reads a grey picture (8 bytes: width and height as u32 little endian, then one byte per pixel) and writes it blurred
//! twice with a square of 17 x 17 pixels. Pixels outside the picture do not count. Averages are rounded down.
//!
//! The square is done as a row pass followed by a column pass, with running sums, so the work per pixel does not grow
//! with the reach. On large pictures the rows (and then the columns) are shared between two threads.
use std::thread;

const REACH: usize = 8;
const MOST_PIXELS: usize = (2 * REACH + 1) * (2 * REACH + 1);

/// For each position `i` in `0..n`, the number of picture positions in the window around `i`.
fn spans(n: usize) -> Vec<u32> {
    (0..n)
        .map(|i| {
            let lo = i.saturating_sub(REACH);
            let hi = (i + REACH).min(n - 1);
            (hi - lo + 1) as u32
        })
        .collect()
}

/// `reciprocals()[c]` is ceil(2^32 / c). For a sum `s` below 2^32 / c, `(s * reciprocal) >> 32` equals `s / c`.
/// Here `s` is below 74000 and `c` at most 289, so the rule holds for every value this program uses.
fn reciprocals() -> Vec<u64> {
    (0..=MOST_PIXELS as u64)
        .map(|c| if c == 0 { 0 } else { ((1u64 << 32) + c - 1) / c })
        .collect()
}

/// Row pass: `out[x]` is the sum of the values of `row` within `REACH` of `x`.
fn across(row: &[u8], out: &mut [u16]) {
    let width = row.len();
    let mut sum: u32 = row[..(REACH + 1).min(width)].iter().map(|&v| v as u32).sum();
    for x in 0..width {
        if x > 0 {
            if x + REACH < width {
                sum += row[x + REACH] as u32;
            }
            if x > REACH {
                sum -= row[x - REACH - 1] as u32;
            }
        }
        out[x] = sum as u16;
    }
}

/// Column pass for the rows that start at `first` (`band` holds them). Each value is the sum of the row sums in the
/// window, divided by the number of pixels in the window.
#[allow(clippy::too_many_arguments)]
fn down(
    sums: &[u16],
    width: usize,
    height: usize,
    across_counts: &[u32],
    down_counts: &[u32],
    first: usize,
    band: &mut [u8],
    reciprocal: &[u64],
) {
    let row = |y: usize| &sums[y * width..(y + 1) * width];
    let mut acc = vec![0u32; width];
    for y in first.saturating_sub(REACH)..=(first + REACH).min(height - 1) {
        for (a, &s) in acc.iter_mut().zip(row(y)) {
            *a += s as u32;
        }
    }
    for (k, out_row) in band.chunks_mut(width).enumerate() {
        let y = first + k;
        if k > 0 {
            if y + REACH < height {
                for (a, &s) in acc.iter_mut().zip(row(y + REACH)) {
                    *a += s as u32;
                }
            }
            if y > REACH {
                for (a, &s) in acc.iter_mut().zip(row(y - REACH - 1)) {
                    *a -= s as u32;
                }
            }
        }
        let cy = down_counts[y] as usize;
        for ((o, &a), &cx) in out_row.iter_mut().zip(&acc).zip(across_counts) {
            *o = ((a as u64 * reciprocal[cx as usize * cy]) >> 32) as u8;
        }
    }
}

/// Splits `data` (whole rows of `width` items) into bands, one per thread, and runs `work(first_row, band)` on each.
fn for_bands<T: Send, F: Fn(usize, &mut [T]) + Sync>(data: &mut [T], width: usize, threads: usize, work: F) {
    let rows = data.len() / width;
    if threads <= 1 || rows < 2 {
        work(0, data);
        return;
    }
    let per_band = rows.div_ceil(threads);
    let work = &work;
    thread::scope(|scope| {
        for (i, band) in data.chunks_mut(per_band * width).enumerate() {
            scope.spawn(move || work(i * per_band, band));
        }
    });
}

/// One blur of a `width` x `height` picture given row by row in `src`. The result is written to `out`.
fn pass(src: &[u8], width: usize, height: usize, out: &mut [u8], threads: usize) {
    let across_counts = spans(width);
    let down_counts = spans(height);
    let reciprocal = reciprocals();
    let mut sums = vec![0u16; width * height];
    for_bands(&mut sums, width, threads, |first, band| {
        for (k, sum_row) in band.chunks_mut(width).enumerate() {
            let y = first + k;
            across(&src[y * width..(y + 1) * width], sum_row);
        }
    });
    for_bands(out, width, threads, |first, band| {
        down(&sums, width, height, &across_counts, &down_counts, first, band, &reciprocal);
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let number = |at: usize| u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    let (width, height) = (number(0), number(4));
    let mut out = data[..8].to_vec();
    let pixels = width.checked_mul(height).expect("picture too large");
    if pixels > 0 {
        assert!(data.len() >= 8 + pixels, "picture is cut short");
        let threads = if pixels < 1 << 16 {
            1
        } else {
            thread::available_parallelism().map_or(1, |n| n.get()).min(2)
        };
        let mut middle = vec![0u8; pixels];
        pass(&data[8..8 + pixels], width, height, &mut middle, threads);
        out.resize(8 + pixels, 0);
        pass(&middle, width, height, &mut out[8..], threads);
    }
    std::fs::write(&args[2], out).unwrap();
}
