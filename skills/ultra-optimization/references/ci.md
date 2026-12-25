# 通ったものは走らせない CI

検査ごとに、結果を変えるもの全部（コマンド、関わるファイルの中身、道具のバージョン、環境変数、OS）からキーを作り、**合格したときだけ**記録する。次に同じキーが来たら、走らせずに「前回の合格を使用」と出す。

- 途中で落ちたら、通ったところまでは記録に残る。直して走らせ直すと、落ちたものとまだのものだけが走る
- 1行直しただけなら、その行に関わる検査だけが走る
- 元に戻せば、前の合格がそのまま使える

付属の `ultra ci` がこれをする。設定の書き方は `ultra ci --help`。

## 手順

1. CI の時間を、準備（依存の導入など）と検査に分けて測る。大きいものから `ci.toml` に移す
2. `files` に、その検査が読むファイルを全部書く。迷ったら書かない（省略すると、リポの全部になる）
3. `ultra ci ci.toml` を1回通してから、`ultra ci ci.toml --strict` を走らせる。`files` に書いたファイルだけを写したフォルダで試すので、**書き忘れがあると落ちる**。書き忘れたまま使うと、壊れているのに「前回の合格を使用」と出る
4. 判定が甘くないか確かめる。検査ごとに、`files` の中の1か所をわざと壊し、その検査が走って落ちるのを見る
5. ワークフローを下の形に替え、前と後の時間を同じ条件で比べる

時間がかかる準備は、ワークフローではなく `before` に書く。走らせる検査が残っていなければ、準備も飛ぶ。

## GitHub Actions

```yaml
steps:
  - uses: actions/checkout@v7
  - uses: actions/cache@v6
    id: ultra
    with:
      path: ~/.cargo/bin/ultra*
      key: ultra-1.2.0-${{ runner.os }}-${{ runner.arch }}
  - if: steps.ultra.outputs.cache-hit != 'true'
    run: cargo install --locked --git https://github.com/kajisho5/ultra-optimization --rev <コミット> ultra

  - uses: actions/cache/restore@v6
    with:
      path: .ultra
      key: passed-${{ runner.os }}-${{ github.run_id }}-${{ github.run_attempt }}
      restore-keys: passed-${{ runner.os }}-
  - run: ultra ci ci.toml ${{ github.event_name == 'push' && github.run_attempt == 1 && '--all' || '' }}
  - uses: actions/cache/save@v6
    if: always()   # 落ちたときも、通ったところまでを残す
    with:
      path: .ultra
      key: passed-${{ runner.os }}-${{ github.run_id }}-${{ github.run_attempt }}
```

- PR は、前回までの合格を使う。main に入ったとき（`push`）は `--all` で全部走らせ、記録を作り直す。`files` の書き忘れや、環境の変化は、ここで見つかる
- PR が書いた記録は、その PR からしか読めない。main の記録は、どの PR からも読める（[GitHub の決まり](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)）。知らない人の PR が、main の合格を作ることはできない
- 7日使われなかった記録は GitHub が消す。消えても、走らせ直すだけで困らない

手元やエージェントの作業中も、同じ `ultra ci ci.toml` を使う。速さの計測が走っている間は待つ。

## 順番

- **早く落ちるものを先に。** `ultra ci` は、前に落ちたもの → 初めてのもの → 前に早く終わったもの、の順に走らせる。直している間は `--stop` を付けると、1つ落ちた所で止まる
- **何台かで同時に走らせるなら、一番長い1つを分ける。** 全体の時間は、一番長い1つより短くならない。残りは長いものから、空いた機械に配る
- 必須の検査（ブランチの保護に使うもの）は1つにまとめる。飛ばした検査を必須にすると、終わりを待ったまま止まる

## 飛ばしてはいけない検査

結果が、リポの中身以外で変わるもの：通信先の応答、リンク切れ、依存ライブラリの脆弱性、日時、乱数。

毎日1回は走らせたい検査なら、日付をキーに入れる：`with = [["date", "+%F"]]`。

ビルドした実行ファイルを調べる検査は、ソースではなく実行ファイルの中身をキーに入れると、共通部品を直しても、できあがりが変わらなかった分は飛ばせる：`with = [["sha256sum", "target/release/app"]]`。先に、同じソースから同じ実行ファイルができることを確かめる。

## 出どころ

Blood の CI は、変わったファイルの一覧から走らせる仕事を選び、少しでも判断に迷えば全部走らせる。PR は保存した結果を読むだけで、書くのは本流だけ。whizzler は、中身で作ったキーで前の結果を使う。`ultra ci` は、この2つを合わせたもの。ファイルの一覧ではなく中身で決めるので、同じ PR の中の2回目以降や、落ちた後の走らせ直しでも効く。

## 実測

