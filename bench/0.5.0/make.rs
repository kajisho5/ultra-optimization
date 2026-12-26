//! Makes the inputs. `make <task> <seed> <size> <file>`. The agents see seed 1. Seeds 1001 and 1002 are for the judging only
use std::fmt::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (seed, size): (u64, u64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut any = move |below: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) % below
    };
    let mut text = String::new();
    let bytes = match args[1].as_str() {
        "log" => {
            let names = 20 + size / 100;
            for i in 0..size {
                let name = any(names).min(any(names));
                let case = if any(5) == 0 { "User" } else { "user" };
                match any(50) {
                    0 => writeln!(text, "{i} {case}{name} open"),
                    1 => writeln!(text, "{i} {case}{name} open 12x"),
                    2 => writeln!(text),
                    _ => writeln!(text, "{i} {case}{name} open {}", any(9000)),
                }
                .unwrap();
            }
            text.into_bytes()
        }
        "near" => {
            writeln!(text, "{}", 100 + any(100)).unwrap();
            for _ in 0..size {
                let around = any(4) as i64 * 5000;
                writeln!(text, "{} {}", any(20_000) as i64 - 10_000, any(4000) as i64 + around - 10_000).unwrap();
            }
            text.into_bytes()
        }
        "blur" => {
            let (width, height) = (size, size * 2 / 3 + 1);
            let mut out = [(width as u32).to_le_bytes(), (height as u32).to_le_bytes()].concat();
            out.extend((0..width * height).map(|i| ((i % width) / 3 + any(64)) as u8));
            out
        }
        _ => panic!("no such task"),
    };
    std::fs::write(&args[4], bytes).unwrap();
}
