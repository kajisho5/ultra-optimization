# Rust で行うとき

## Python や Node の重い計算だけを移す

- 先に、今の言語のままアルゴリズムを直した候補を作る。それで足りるなら移さない
- 移すのは、入力がバイト列や数値の並びで、答えもバイト列や数値で返せる部分だけにする。1件ずつ細かく呼ぶと、受け渡しの時間が勝つ
- 元の Python・Node のコードを参照実装にし、Rust の実行ファイルを候補として競わせる。文字の扱い（大文字小文字、改行、壊れた UTF-8）、整数のあふれ、実数の丸め、並べ替えの同点の順をケースに入れる。言語で答えがずれやすい
- 起動の時間も数字に入る。短い仕事を何度も呼ぶ使い方なら、その呼び方のまま測る

## 1往復を短くする

直してから判定が出るまでの時間で、試せる案の数が決まる。始める前に1往復を測り、一番長い所を縮める。

- 型の間違いは、先に `cargo check` で見つける
- 正しさだけを見る間は、変わった所だけを作り直す設定でビルドする。速さを測るときと、採用を決める `--check` は、必ず本番の設定で作り直す

```bash
CARGO_TARGET_DIR=target/try cargo build --release \
  --config profile.release.incremental=true --config profile.release.codegen-units=256
```

- 通った検査は `ultra ci` で飛ばす（[ci.md](ci.md)）
- 既にあるツールも試す：ビルドの結果を使い回す [sccache](https://github.com/mozilla/sccache)、テストを並べて走らせる [cargo-nextest](https://nexte.st)、リンクが速い [mold](https://github.com/rui314/mold)。入れる前と後を測り、短くならなければ外す

7万行の Rust で1か所を直したあとの実測（2026-12-26、2スレッドの仮想マシン、Rust 1.101.0、各3回）：本番の設定は 24〜25 秒、上の設定は 2.0〜2.1 秒、`cargo check` は 0.4〜0.5 秒。上の設定は、最初の1回だけ 48 秒が 77 秒に延びる。

## ビルド設定を、ファイルを変えずに試す

設定も1つの候補として扱う。出力先を分けると、並べて走らせられる。

```bash
CARGO_TARGET_DIR=target/base cargo build --release

CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
  CARGO_TARGET_DIR=target/lto cargo build --release
```

PGO（実際に走らせた記録を使う最適化）は、`rustup component add llvm-tools` のあと3段階で作る。

```bash
RUSTFLAGS="-Cprofile-generate=$PWD/prof" CARGO_TARGET_DIR=target/gen cargo build --release
target/gen/release/APP 学習用の入力          # 計測に使う入力とは別のものにする
"$(rustc --print sysroot)"/lib/rustlib/*/bin/llvm-profdata merge -o app.profdata prof
RUSTFLAGS="-Cprofile-use=$PWD/app.profdata" CARGO_TARGET_DIR=target/pgo cargo build --release
```

`-Ctarget-cpu=x86-64-v3` は手軽だが、AVX2 のないPCでは起動しなくなる。配布するものは、`is_x86_feature_detected!` で調べて `#[target_feature]` を付けた関数だけ切り替える。ARM（Apple Silicon）は `aarch64` 用を別に書く。

## 実測例（2026-12-25、Intel Xeon 2.1GHz・2スレッドの仮想マシン、Rust 1.100.1）

数字は目安。機械とコードで変わるので、必ず自分で測る。

**自作の動画・音声エンジン（約4.5万行、7往復の中央値、出力はすべて一致）**。今の設定を1.00とした速さ。

| 仕事 | LTO＋CGU1 | 左＋PGO | 左端＋AVX2向け |
|---|---|---|---|
| H.264 復号（1080p 20秒） | 0.99 | **0.94** | 1.06 |
| H.264 復号（キーフレーム1つ、10秒） | 1.02 | **0.88** | 1.09 |
| 途中の1枚を取り出す | 1.01 | **0.83** | 1.06 |
| AAC 復号（5分） | 1.00 | 1.05 | 1.10 |
| MP3 復号（5分） | 0.98 | 1.06 | 1.06 |
| 音量の測定（5分） | 1.08 | 1.07 | 1.13 |
| 無音の検出（5分） | 1.89 | 1.81 | 2.76 |

実行ファイルの合計は 16.8MB から 13.2MB。読み取れること：設定だけで速くなるのは単純なループが中心。PGO は学習用の入力が本番と違うと遅くなる。

**自作の zlib 圧縮（レベル9、合格条件は本家 zlib 1.3 と1バイトも違わないこと、23ケース）**

| 候補 | 加えた変更 | 画面の絵（6.2MB） | 文字データ（2.6MB） | 判定 |
|---|---|---|---|---|
| 参照実装 | 元のコード | 1.00 | 1.00 | |
| v1 | 一致の長さを8バイトずつ数える | 1.22 | 1.03 | 採用 |
| v2 | 表を `usize` から `u16` にして、触るメモリを4分の1に | 1.30 | 1.69 | 採用 |
| v3 | ふるいの比較を2バイトずつにし、表を固定長の配列にして範囲検査を減らす | 1.54 | 1.91 | 採用 |
| v4 | ビットを4バイトずつ書く | 差なし | 差なし | 捨てた |

v3 は `unsafe` なしで、C言語の本家との比が 1.01 と 0.94。

## よく効く書き方

- 添字のループは、先に `let w: &[u8; N] = slice.try_into().unwrap();` と長さを固定すると、範囲検査が消えやすい
- `u64::from_le_bytes` で8バイトずつ比べ、`trailing_zeros() / 8` で違う位置を出す
- 表は、メモリに並んでいる順に触る。同じ合計でも、4096×4096 の表を横の順に足すと 3〜8 ミリ秒、縦の順だと 108〜122 ミリ秒だった
- 重い処理の前に件数を減らす。100万件から1%を選んで並べる仕事は、選んでから並べると、並べてから選ぶより 27〜33倍速かった
- 並列化は `std::thread::scope`。境目の決め方と、答えが変わる不具合の見つけ方は [parallel.md](parallel.md)

## unsafe を使うとき

答えが全部合っていても、決められた場所の外を読み書きしていることがある。AddressSanitizer（外に触ったら止める仕組み）を付けて作った同じコードを、もう1つの候補として判定に並べる。

```bash
rustup toolchain install nightly
RUSTFLAGS=-Zsanitizer=address CARGO_TARGET_DIR=target/asan \
  cargo +nightly build --release --target "$(rustc -vV | sed -n 's/^host: //p')"
```

- できた `target/asan/<ターゲット>/release/` の実行ファイルを `[[entry]]` に足し、`--check` で走らせる。遅くなるので、速さは比べない
- `debug-assertions = true` だけでは、ポインタから直接はみ出して読む間違いは見つからなかった（[relay.md](relay.md) の実測）
- Linux、macOS、x64 の Windows で使える。スレッドの間違いは Miri で見る（[parallel.md](parallel.md)）

## 参照実装とテストの置き方

参照実装は `#[cfg(test)] mod reference;` に置く。外部クレートなしの乱数は、これで足りる。

```rust
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
```

失敗したら種と入力の長さを表示し、短くした入力を普通のテストとして残す。

## Kani（全部の入力を調べる証明ツール）

- 向く：長さの決まった小さな関数（数値の変換、境目の計算、ビットの読み書き）。あふれ・範囲外・panic がないことも同時に示せる
- 向かない：長い繰り返し、128ビットの割り算、実数の長い和、スレッド
- 証明を足したら、わざと間違えたコードで落ちるか確かめてから数に入れる
- `kani::assume` は「この範囲でだけ成り立つ」という制限なので、コメントに書く
