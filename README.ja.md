<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/word-dark.svg">
    <img src="brand/word-light.svg" height="48" alt="ultra-optimization">
  </picture>
</p>

<p align="center"><b>答えを1つも変えずに、プログラムを限界まで速くする。</b><br>
貼るだけのプロンプトと、判定ツールつきの Agent Skill です。Claude Code、Codex、Gemini CLI、Cursor などのコーディングエージェントで使えます。</p>

<p align="center"><a href="README.md">English</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/race-ja-dark.svg">
    <img src="docs/images/race-ja-light.svg" width="600" alt="1回の競走の図。参照実装は 99 ミリ秒。v1、v2、v3 は変更を1つずつ足して速くなり、68 ミリ秒でC言語の zlib に並ぶ。v4 は差がなく捨てる。わざと入れた間違いは見つかった。">
  </picture>
</p>

6.2MB の画面の画像を圧縮した、実際の競走です。線は、測った速さの比のまま、26倍ゆっくり走ります。

くわしい説明と実測の条件は、[英語の README](README.md) にあります。ここでは使い方だけを書きます。

## 貼るだけで使う

何も入れなくて大丈夫です。コマンドを実行できる AI なら、どれでも使えます。

**速くする**

```text
このプログラムを、答えを1つも変えずに、できるだけ速くして。
1. 今のコードを正解役として残す。終了コードも答えの一部とみなす。
2. 時間がかかっている所を測り、一番速いと思う書き方を自分で考えて書く。
3. 空・1件・壊れた入力・乱数・境目の前後の大きさで、正解役と1バイトも違わないか比べる。
   わざと壊した写しも混ぜ、見逃したら入力を足す。
4. https://raw.githubusercontent.com/kajisho5/ultra-optimization/main/skills/ultra-optimization/references/ideas.md を読む。
   まだ試していない変更のうち、このコードに合いそうな3つを選び、1つずつ試す。
5. 複数のコアを使うことと、ビルド設定も試す。
6. 元のものと交互に7回以上走らせ、はっきり速くならない変更は捨てる。
7. 何倍速くなったか、確かめたこと、確かめていないことを報告する。
```

**小さくする**（ファイル、アプリ、データ）

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/small-ja-dark.svg">
    <img src="docs/images/small-ja-light.svg" width="600" alt="太さの違う線がばらばらに並んでいる。太さの順に並べ、すき間なく詰め、最後に最初とまったく同じ並びに戻す。">
  </picture>
</p>

```text
これをできるだけ小さくして：（ファイル、アプリ、データ形式）。取り出した中身は、1バイトも変えないこと。
1. 今のサイズを書き、場所を取っているものを大きい順に並べる。
2. https://raw.githubusercontent.com/kajisho5/ultra-optimization/main/skills/ultra-optimization/references/ideas.md の「Smaller」を読む。
   合うものを1つずつ試す。まず要らないものを外し、次に並べ方を変え、最後に圧縮する。
3. 変えるたびに、元に戻すか動かして、元と1バイトも違わないか比べる。
   空・ごく小さい・乱数・圧縮済み・壊れた・途中で切れた入力でも試す。
4. サイズ、圧縮の時間、展開の時間を、zstd・xz・brotli のどれかと並べて表にする。
   調整に使っていないデータで測り、効かない変更は捨てる。
5. 時間がどれだけ増えたか、確かめたこと、確かめていないことを報告する。
```

Web ページを開けない AI には、プロンプトの後に[一覧](skills/ultra-optimization/references/ideas.md)の中身も貼ってください。このプロンプトが「速くして」とだけ頼むより良い結果になるかは、まだ測っていません。

毎回同じ基準で厳しく判定したいとき、ビルド設定をトークンを使わずに総当たりしたいとき、CI を速くしたいときは、下のスキルを入れてください。

## なぜ要るか

AI に「速くして」と頼むと、速いコードはすぐ出てきます。分からないのは、答えがまだ正しいかどうかです。このスキルでは、エージェントがコードを直す前に判定を用意します。

- **遅い参照実装が正解を決めます。** 候補は全部、同じ答えを返さなければ失格です。
- **判定そのものも試します。** わざと間違えたコードを混ぜ、見逃したら判定を先に直します。
- **変更は1つずつ。** 測って差が出ない変更は捨てます。
- **AI の案が先、一覧は後です。** AI が思いつかなかったものを、設定の総当たりと、45の変更の一覧で補います。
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
| `ultra next race.toml` | 行き詰まったとき用。45の変更を6つずつ渡し、AI に全部試させる。トークンを多く使う |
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
- **小さなプログラムでは、スキルを使うと速くなるという証拠はまだありません。** 4つの課題で比べると、手順を守らず無効にした1回を除いて、スキルなしの0.84〜1.20倍の速さで、トークンは2〜42%多く使いました。答えは、どちらも全部正解でした。くわしい記録は [bench/0.5.0](bench/0.5.0/README.md)（英語）にあります。
- 判定ツールは、まだファイルのサイズを測りません。圧縮では、元に戻ることと時間の確認に使えます。
- 混んだ機械や仮想マシンでは、小さな差は「差なし」と出ます。

## ライセンス

[MIT](LICENSE)
