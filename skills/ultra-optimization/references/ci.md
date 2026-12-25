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

`check.yml` として置く。別の名前にするなら、`same` の中のファイル名も直す。

```yaml
on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read
  actions: read   # 前の合格を読む

defaults:
  run:
    shell: bash

jobs:
  same:   # PR で合格した中身が、そのまま main に入っただけなら、走らせ直さない
    if: github.event_name == 'push' && github.run_attempt == 1
    runs-on: ubuntu-latest
    outputs:
      passed: ${{ steps.look.outputs.passed }}
    steps:
      - id: look
        env:
          GH_TOKEN: ${{ github.token }}
          TREE: ${{ github.event.head_commit.tree_id }}
          BEFORE: ${{ github.event.before }}
        run: |
          at="repos/$GITHUB_REPOSITORY"
          head=$(gh api "$at/actions/workflows/check.yml/runs?event=pull_request&status=success&per_page=100" --jq "
            [.workflow_runs[] | select(.head_commit.tree_id == \"$TREE\" and .head_repository.full_name == \"$GITHUB_REPOSITORY\")][0].head_sha // empty") || true
          # 直前の main が PR に全部入っていれば、PR の検査が見た中身と同じ
          behind=$([ -z "$head" ] || gh api "$at/compare/$BEFORE...$head" --jq .behind_by) || true
          [ "$behind" != 0 ] || echo passed=true >> "$GITHUB_OUTPUT"

  check:
    needs: same
    if: ${{ !cancelled() && needs.same.outputs.passed != 'true' }}
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - uses: actions/cache@v6
        id: ultra
        with:
          path: ~/.cargo/bin/ultra*
          key: ultra-0.2.0-${{ runner.os }}-${{ runner.arch }}
      - if: steps.ultra.outputs.cache-hit != 'true'
        run: cargo install --locked --git https://github.com/kajisho5/ultra-optimization --rev <コミット> ultra

      - env:
          GH_TOKEN: ${{ github.token }}
        run: |
          run=$(gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=passed-${{ matrix.os }}&per_page=100" --jq '
            [.artifacts[] | select((.expired | not) and .workflow_run.head_repository_id == .workflow_run.repository_id)][0].workflow_run.id // empty') || true
          [ -z "$run" ] || gh run download "$run" --name "passed-${{ matrix.os }}" --dir .ultra || rm -rf .ultra
      - run: ultra ci ci.toml ${{ github.event_name == 'push' && github.run_attempt == 1 && '--all' || '' }}
      - uses: actions/upload-artifact@v7
        if: always()   # 落ちたときも、通ったところまでを残す
        with:
          name: passed-${{ matrix.os }}
          path: .ultra
          include-hidden-files: true
          overwrite: true
```

- **PR では**、変わった検査と、前に通らなかった検査だけを走らせる。
- **main では**、PR で合格した中身と1バイトも違わなければ、何も走らせない。違うとき（直接 push した、ほかの PR が先に入った）は、`--all` で全部走らせる。
- 中身が同じかどうかは、git のツリー（全部のファイルから作ったハッシュ）で見る。ワークフローと `ci.toml` も入っているので、検査の決め方を変えたときも走る。GitHub が答えないときは、全部走らせる。
- 検査の後に続く仕事（リリース、公開）は、`needs: [same, check]` と `if: ${{ !cancelled() && (needs.same.outputs.passed == 'true' || needs.check.result == 'success') }}` で始める。
- 記録は `actions/cache` ではなく artifact に置く。キャッシュだと、PR が書いたものは、ほかの PR からも main からも読めない（[GitHub の決まり](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)）。中身で作ったキーなので、どのブランチの合格を使っても間違えない。
- フォークからの PR が作った記録と合格は使わない。知らない人が、合格を偽れないようにするため。
- 記録は90日で消える。消えても、走らせ直すだけで困らない。
- `--all` を走らせる機会は減る。機械の更新などで通らなくなるのも見張りたいなら、週に1回、`--all` で走らせる。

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

## 実測（2026-12-26、ultra-optimization のリポ）

手元（2スレッドの仮想マシン）で、検査4つを全部走らせると 16.0 秒、何も変えずにもう一度走らせると 0.3 秒。絵のファイルを1バイト変えると、絵の検査2つだけが走って1つが落ち、元に戻すと4つとも前回の合格を使った。

GitHub Actions での1回の時間（仕事の始まりから終わりまで）：

| | 前（いつも全部） | 説明だけを直した PR | ツールのコードを直した PR |
|---|---|---|---|
| Ubuntu | 26 秒 | **12 秒** | 30 秒 |
| macOS | 37〜51 秒 | **11 秒** | 46 秒 |
| Windows | 51〜55 秒 | **18 秒** | 51 秒 |

**機械の順番待ちは、検査を飛ばしても消えない。** 同じ日の PR で、Mac の機械が空くまで18分待ち、検査は56秒で終わった。main でもう一度始めると、同じ待ちがまた起きる。同じ中身なら仕事ごと始めないほうがよい。

検査の大半に関わるファイルを直したときは速くならない。ultra を初めて用意する回は、さらに 16〜34 秒かかる。効くのは、直した所に関わらない検査が多いリポと、落ちた後の走らせ直し。試験が1つ落ちたときは、次の回にその試験が最初に走り、通っていた絵の検査は飛んだ。

別のリポでの確認：41個の Rust ツールが入ったリポで1つだけを直してビルドし直すと、中身が変わった実行ファイルはその1個だけだった。実行ファイルの中身をキーにすれば、残り40個の検査は飛ばせる。共通部品を直した場合はもっと増える（未計測）。
