//! ページを送っても、線が文字からずれないこと。
//!
//! iPhone の Safari は、指を離した後の送りの間、ページの場所を 4〜7 コマに 1 回しか JavaScript に知らせてこない。その間も画面は動いているので、
//! 知らせを見てから線を動かすのでは、線だけが取り残されて、まとめて飛ぶ（はじめのページで、最大 90px）。
//! ここでは Chrome で、描き直しを止めたままページを送る。線を描いた 1 枚が、線の乗っている四角と同じだけ動けば、取り残されない。
//!
//! 要るもの：make が使うもの全部と、Chrome（google-chrome。別の場所にあるときは、環境変数 CHROME に書く）

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// ページの頭に足すコード。場面ごとに止めて、送って、測って、結果を 1 行ずつ返す
const PROBE: &str = r#"<script>
const frame = requestAnimationFrame.bind(window), parked = [];
let stop = false;
requestAnimationFrame = f => frame(t => stop ? parked.push(f) : f(t));
const wait = n => new Promise(ok => { const next = () => n-- ? frame(next) : ok(); next(); });
onload = async () => {
  const out = [], canvas = document.getElementById('c'), top = e => e.getBoundingClientRect().top, down = e => top(e) + scrollY;
  const spot = n => document.querySelector('[data-spot="' + n + '"]'), scenes = [...document.querySelectorAll('.s')];
  while (!document.body.className && canvas.width == 300) await wait(5);
  if (document.body.className) out.push('絵が出ていません（WebGL が使えない Chrome かもしれません）');
  // [場面、送る先、線の乗っている四角]
  for (const [name, to, n] of [
    ['競走', 60, 1],
    ['図が止まる手前', down(scenes[0]) - 40, 2],
    ['止まった図', down(scenes[1]) - innerHeight * .2, 2],
    ['実績', down(scenes[4]) - innerHeight * .12, 4],
    ['止まった棚', down(scenes[5]) + 100, 6],
    ['最後のロゴ', down(scenes[6]) - innerHeight * .25, 7],
  ]) for (const by of [90, -90]) {
    scrollTo(0, to);
    await wait(12);
    stop = true;
    await wait(3);
    const was = [top(canvas), top(spot(n))];
    scrollBy(0, by);
    const paper = top(canvas) - was[0], box = top(spot(n)) - was[1], r = canvas.getBoundingClientRect();
    if (Math.abs(paper - box) > 1) out.push(name + ' を ' + by + 'px 送ると、四角は ' + box.toFixed(1) + 'px、線は ' + paper.toFixed(1) + 'px 動く');
    // iPhone では、画面のいちばん上にある帯（105px）の下にもページが透けて見える
    if (r.top > -105 || r.bottom < innerHeight) out.push(name + ' を ' + by + 'px 送ると、線の 1 枚が画面に足りない（' + r.top.toFixed() + '〜' + r.bottom.toFixed() + '）');
    stop = false;
    parked.splice(0).forEach(f => requestAnimationFrame(f));
  }
  const high = document.documentElement.scrollHeight, end = Math.round(document.querySelector('footer').getBoundingClientRect().bottom + scrollY);
  if (Math.abs(high - end) > 1) out.push('線の 1 枚が、ページを ' + (high - end) + 'px 伸ばしている');
  fetch('/result', {method: 'POST', body: out.join('\n')});
};
</script>"#;

/// Chrome でページを開いて、PROBE が返した行を受け取る。何も書いていなければ、合格
fn problems(page: &str, size: &str) -> String {
    let server = TcpListener::bind("127.0.0.1:0").expect("待ち受けられません");
    server.set_nonblocking(true).expect("待ち受けを切り替えられません");
    let home = std::env::temp_dir().join(format!("ultra-scroll-{}-{size}", std::process::id()));
    let chrome = std::env::var("CHROME").unwrap_or_else(|_| "google-chrome".into());
    let mut browser = Command::new(&chrome)
        .args(["--headless=new", "--no-sandbox", "--no-first-run", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"])
        .arg(format!("--window-size={size}"))
        .arg(format!("--user-data-dir={}", home.display()))
        .arg(format!("http://{}/", server.local_addr().expect("番地がありません")))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap_or_else(|e| panic!("Chrome（{chrome}）を始められません（{e}）"));
    let until = Instant::now() + Duration::from_secs(90);
    let answer = loop {
        if Instant::now() > until {
            break None;
        }
        let Ok((mut line, _)) = server.accept() else {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        };
        line.set_nonblocking(false).and_then(|()| line.set_read_timeout(Some(Duration::from_secs(2)))).expect("通信を切り替えられません");
        let (mut got, mut part) = (Vec::new(), [0; 4096]);
        // 頭の部分と、そこに書いてある長さの本文がそろうまで読む。Chrome が先回りしてつないだだけの線は、読めずに終わる
        let body = loop {
            let text = String::from_utf8_lossy(&got).into_owned();
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let long = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                if body.len() >= long {
                    break Some((head.to_string(), body.to_string()));
                }
            }
            match line.read(&mut part) {
                Ok(n) if n > 0 => got.extend(&part[..n]),
                _ => break None,
            }
        };
        let Some((head, body)) = body else { continue };
        let send = if head.starts_with("GET / ") { page } else { "" };
        _ = write!(line, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{send}", send.len());
        if head.starts_with("POST /result") {
            break Some(body);
        }
    };
    _ = browser.kill();
    _ = browser.wait();
    _ = std::fs::remove_dir_all(home);
    answer.expect("90 秒待っても、Chrome から結果が返ってきません")
}

#[test]
fn lines_ride_with_the_words() {
    let made = Command::new(env!("CARGO_BIN_EXE_make")).status().expect("make を始められません");
    assert!(made.success(), "ホームページを作れません");
    let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/site/index.html");
    let page = std::fs::read_to_string(page).expect("index.html を読めません").replacen("<head>", &format!("<head>{PROBE}"), 1);
    for size in ["500,800", "1280,800"] {
        assert_eq!(problems(&page, size), "", "幅と高さ {size}");
    }
}
