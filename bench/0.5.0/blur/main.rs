//! Reads a grey picture (8 bytes: width and height as u32 little endian, then one byte per pixel) and writes it blurred
//! twice with a square of 17 x 17 pixels. Pixels outside the picture do not count. Averages are rounded down.
const REACH: i64 = 8;

fn blur(from: &[Vec<u8>], width: usize, height: usize) -> Vec<Vec<u8>> {
    let mut to = vec![vec![0u8; height]; width];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u64;
            let mut count = 0u64;
            for dx in -REACH..=REACH {
                for dy in -REACH..=REACH {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx >= 0 && ny >= 0 && nx < width as i64 && ny < height as i64 {
                        sum += from[nx as usize][ny as usize] as u64;
                        count += 1;
                    }
                }
            }
            to[x][y] = (sum / count) as u8;
        }
    }
    to
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let number = |at: usize| u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    let (width, height) = (number(0), number(4));
    let mut picture = vec![vec![0u8; height]; width];
    for y in 0..height {
        for x in 0..width {
            picture[x][y] = data[8 + y * width + x];
        }
    }
    let picture = blur(&picture, width, height);
    let picture = blur(&picture, width, height);
    let mut out = data[..8].to_vec();
    for y in 0..height {
        for x in 0..width {
            out.push(picture[x][y]);
        }
    }
    std::fs::write(&args[2], out).unwrap();
}
