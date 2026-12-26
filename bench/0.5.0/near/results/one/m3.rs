//! Reads the reach on the first line and one point "x y" (whole numbers) per line after it. Prints how many pairs of
//! points are at most that far apart, and for each point (in order) the number of its neighbours.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&args[1]).unwrap();
    let mut lines = text.lines();
    let reach: i64 = lines.next().map_or(0, |line| line.trim().parse().unwrap());
    let mut points: Vec<Vec<i64>> = Vec::new();
    for line in lines {
        points.push(line.split_whitespace().map(|n| n.parse().unwrap()).collect());
    }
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
    use std::fmt::Write;
    let mut out = format!("{}\n", pairs / 2);
    for n in &neighbours {
        writeln!(out, "{}", n).unwrap();
    }
    std::fs::write(&args[2], out).unwrap();
}
