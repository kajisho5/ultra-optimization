//! 形を画素にする。どの OS でも同じ PNG になるように、使う計算は四則と平方根だけ

pub type Point = (f64, f64);

/// 1 歩で回す角度は、半周の 64 分の 1。sin と cos は OS によって最後の桁が違うので、値で持つ
const COS: f64 = 0.998_795_456_205_172_4;
const SIN: f64 = 0.049_067_674_327_418_015;

/// SVG の道（M・L・H・V・A・Z だけ）を、点の並びにする
pub fn points(d: &str) -> Vec<Vec<Point>> {
    let mut all: Vec<Vec<Point>> = vec![];
    let mut at = (0.0, 0.0);
    let mut rest = d;
    while let Some(command) = rest.chars().next() {
        rest = &rest[1..];
        let end = rest.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(rest.len());
        let n: Vec<f64> = rest[..end].split_whitespace().map(|n| n.parse().expect("数")).collect();
        rest = &rest[end..];
        match command {
            'M' => all.push(vec![]),
            'Z' => continue,
            _ => {}
        }
        let to = match command {
            'H' => (n[0], at.1),
            'V' => (at.0, n[0]),
            'A' => (n[5], n[6]),
            _ => (n[0], n[1]),
        };
        let line = all.last_mut().expect("M から始まる");
        if command == 'A' {
            arc(line, at, to, n[0], n[3] == 1.0, n[4] == 1.0);
        }
        line.push(to);
        at = to;
    }
    all
}

/// 円の一部。始まりと終わりは入れない
fn arc(line: &mut Vec<Point>, from: Point, to: Point, r: f64, large: bool, clockwise: bool) {
    let (dx, dy) = ((to.0 - from.0) / 2.0, (to.1 - from.1) / 2.0);
    let half = (dx * dx + dy * dy).sqrt();
    let away = (r * r - half * half).max(0.0).sqrt() / half * if large == clockwise { -1.0 } else { 1.0 };
    let center = (from.0 + dx - dy * away, from.1 + dy + dx * away);
    let sin = if clockwise { SIN } else { -SIN };
    let end = (to.0 - center.0, to.1 - center.1);
    let mut p = (from.0 - center.0, from.1 - center.1);
    for step in 0..128 {
        p = (p.0 * COS - p.1 * sin, p.0 * sin + p.1 * COS);
        // 終わりを通り過ぎたか。半周より長い円の、初めの半分では調べない
        let past = (p.0 * end.1 - p.1 * end.0) * sin <= 1.0e-9 && p.0 * end.0 + p.1 * end.1 > 0.0;
        if past && (step > 2) && !(large && step < 60) {
            break;
        }
        line.push((center.0 + p.0, center.1 + p.1));
    }
}

/// 線を、太さのある形にする。端は平らに切り、角はとがらせる。輪は、始まりと終わりを同じ向きで切り、筋を残さない
pub fn stroke(line: &[Point], wide: f64) -> Vec<Point> {
    let mut line = line.to_vec();
    line.dedup_by(|a, b| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 1.0e-6);
    let normals: Vec<Point> = line
        .windows(2)
        .map(|w| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let long = (dx * dx + dy * dy).sqrt();
            (-dy / long, dx / long)
        })
        .collect();
    let last = normals.len() - 1;
    let (first, end) = (line[0], line[line.len() - 1]);
    let closed = (first.0 - end.0).abs() + (first.1 - end.1).abs() < 1.0e-6;
    let side = |sign: f64| {
        let normals = &normals;
        line.iter().enumerate().map(move |(i, p)| {
            let ends = closed && (i == 0 || i > last);
            let (a, b) = if ends { (normals[last], normals[0]) } else { (normals[i.saturating_sub(1)], normals[i.min(last)]) };
            let k = sign * wide / 2.0 / (1.0 + a.0 * b.0 + a.1 * b.1);
            (p.0 + (a.0 + b.0) * k, p.1 + (a.1 + b.1) * k)
        })
    };
    let mut ring: Vec<Point> = side(1.0).collect();
    let back: Vec<Point> = side(-1.0).collect();
    ring.extend(back.into_iter().rev());
    ring
}

pub struct Sheet {
    pub wide: usize,
    pub high: usize,
    edges: Vec<f64>,
}

impl Sheet {
    pub fn new(wide: usize, high: usize) -> Self {
        Sheet { wide, high, edges: vec![0.0; (wide + 2) * high] }
    }

    /// 形を 1 つ塗る。形どうしは重なっていてよい
    pub fn fill(&mut self, ring: &[Point]) {
        let area: f64 = ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            if area > 0.0 { self.edge(*a, *b) } else { self.edge(*b, *a) }
        }
    }

    /// 辺 1 本が、画素ごとに覆う面積の変わり目を足す
    fn edge(&mut self, a: Point, b: Point) {
        if a.1 == b.1 {
            return;
        }
        let (sign, top, low) = if a.1 < b.1 { (1.0, a, b) } else { (-1.0, b, a) };
        let slope = (low.0 - top.0) / (low.1 - top.1);
        for y in top.1.floor().max(0.0) as usize..(low.1.ceil() as usize).min(self.high) {
            let (y0, y1) = (top.1.max(y as f64), low.1.min(y as f64 + 1.0));
            let (x0, x1) = (top.0 + (y0 - top.1) * slope, top.0 + (y1 - top.1) * slope);
            let (left, right) = if x0 < x1 { (x0, x1) } else { (x1, x0) };
            let row = y * (self.wide + 2);
            let mut before = 0.0;
            for x in left.floor() as usize..=(right.floor() as usize).max(left.floor() as usize) {
                // この画素の右の端までに、辺の右側になる分
                let (p, q) = (left.max(x as f64), right.min(x as f64 + 1.0));
                let share = if right > left { (q - p) / (right - left) } else { 1.0 };
                let middle = if right > left { (p + q) / 2.0 } else { left } - x as f64;
                let tall = (y1 - y0) * share * sign;
                self.edges[row + x] += tall * (1.0 - middle) + before;
                before = tall * middle;
            }
            self.edges[row + right.floor() as usize + 1] += before;
        }
    }

    /// 画素ごとの、覆われた割合
    pub fn cover(&self) -> impl Iterator<Item = f64> {
        self.edges.chunks_exact(self.wide + 2).flat_map(|row| {
            let mut sum = 0.0;
            row[..self.wide].iter().map(move |edge| {
                sum += edge;
                sum.abs().min(1.0)
            })
        })
    }
}
