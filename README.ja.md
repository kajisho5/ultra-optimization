<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/word-dark.svg">
    <img src="brand/word-light.svg" height="48" alt="ultra-optimization">
  </picture>
</p>

<p align="center"><b>答えを1つも変えずに、プログラムを限界まで速くする。</b><br>
Claude Code、Codex、Gemini CLI、Cursor などのコーディングエージェントで使う Agent Skill です。速くしたコードは全部、遅くても正しいコードと競わせ、残すかどうかは判定ツールが決めます。</p>

<p align="center"><a href="README.md">English</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/race-dark.svg">
    <img src="docs/images/race-light.svg" width="600" alt="1回の競走の図。参照実装は 99 ミリ秒。v1、v2、v3 は変更を1つずつ足して速くなり、68 ミリ秒でC言語の zlib に並ぶ。v4 は差がなく捨てる。わざと入れた間違いは見つかった。">
  </picture>
</p>

くわしい説明と実測の条件は、[英語の README](README.md) にあります。ここでは使い方だけを書きます。

## なぜ要るか

AI に「速くして」と頼むと、速いコードはすぐ出てきます。分からないのは、答えがまだ正しいかどうかです。このスキルでは、エージェントがコードを直す前に判定を用意します。

- **遅い参照実装が正解を決めます。** 候補は全部、同じ答えを返さなければ失格です。
- **判定そのものも試します。** わざと間違えたコードを混ぜ、見逃したら判定を先に直します。
- **変更は1つずつ。** 測って差が出ない変更は捨てます。
- **試すものを AI に選ばせません。** 設定の総当たりも、次に試す変更の順番も、ツールが決めます。飛ばすには証拠が要ります。
- **決めるのはエージェントではなくプログラムです。** 正しさ、速さ、軽さの順に見ます。

## 入れ方

```sh
npx skills add kajisho5/ultra-optimization
```

使っているエージェントを選ぶと、それぞれの決まった場所に入ります。Codex CLI・Gemini CLI・opencode では、スキルとして認識されることまで確かめました。Google の Antigravity と Meta の Muse Code も、同じ場所（`~/.agents/skills`）を読むとされていますが、試していません。Muse Code は一覧にないので、`-g -a universal` を付けて入れます。実際の高速化に使ったのは、まだ Claude だけです。Codex は標準で通信を止めているので、判定ツールを落とす前に許可を聞かれます。

Claude のアプリでは、[最新のリリース](https://github.com/kajisho5/ultra-optimization/releases/latest)の `ultra-optimization.skill` を、スキルの管理画面から追加します。

Rust は要りません。初めて使うときに、エージェントが付属の判定ツール（約1.5MB）をリリースから落とし、SHA-256 を確かめて `~/.local/share/ultra-optimization` に置きます。管理者の権限は使いません。落とせないときだけ、Rust でソースから作ります。

## 使い方

日本語でそのまま頼めます。返事も日本語です。

> この書き出しに40秒かかる。速くして。

> CI が20分かかる。原因を調べて直して。

> この重いループだけ Rust に移して。

> AI が書いたこの速いコード、信用していい？

## 付属のコマンド

| コマンド | すること |
|---|---|
| `ultra race race.toml` | 全部の候補の答えを比べてから、速さとメモリを測る |
| `ultra race race.toml --card` | 速いのに答えが違う候補が出たら、レッドカードの絵を1枚書く |
| `ultra count -- cargo test` | ビルドや試験の間に、同じコンパイルが何回走ったかを数える |
| `ultra sweep race.toml` | ビルドや実行の設定を、ツールだけで総当たりする。AI は使わない |
| `ultra next race.toml` | 次に試す変更を6つずつ出す。AI が全部書き、競わせて決める。44の変更を、効きそうな順に並べてある |
| `ultra ci ci.toml` | 前に通った検査を飛ばし、変わったものと落ちたものだけを走らせる |
| `ultra lookup 語 語` | 古典と現代の資料664項目から、使える型を探す。日本語でも引ける |

コマンドの表示と、資料の題・1行の説明は英語です。資料の本文（`ultra lookup --full 番号`）は日本語です。

<p align="center">
  <img src="docs/images/red-card.png" width="480" alt="レッドカード。AI が 4.1 倍速くしたが、答えが違い、8 件の検査のうち 2 件で失敗した。">
</p>

レッドカードは手元に画像として書かれるだけで、どこにも送られません。ファイルの名前もデータも載りません。

## 知っておいてほしいこと

- 判定は、用意した入力で答えを比べるものです。すべての入力で正しいという証明ではありません。
- 出力が時刻・乱数・通信で変わるプログラムは、先にそれを固定する必要があります。
- 混んだ機械や仮想マシンでは、小さな差は「差なし」と出ます。

## ライセンス

[MIT](LICENSE)
