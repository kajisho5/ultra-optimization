#!/usr/bin/env python3
"""古典と現代の一次資料（references/classics.md と modern.md、合計635項目）から、使える型を引く。

  python3 lookup.py --step 1 2 3 4           手順の番号ごとに、効く型と使い方を並べる
  python3 lookup.py キャッシュ 無効化        語を含む項目を、合いそうな順に題と教えで並べる
  python3 lookup.py --full classics/63       番号の項目を全文で出す（modern は 章/番号。例 modern/4/26）
  python3 lookup.py --list                   章の一覧。--list classics/18 でその章の題を並べる

全部の語を含む項目がなければ、どれかを含む項目を並べる（--any で最初からそうする）。Python 3.9 以上。
終了コード: 0 見つかった / 1 見つからない
"""
import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "references"
LESSON = re.compile(r"^- (?:\*\*)?(?:ソフトウェアへの教え|教え)(?:\*\*)?[:：]\s*(.*)$", re.M)
# 資料の中で言い方が分かれている語。どれで探しても同じ項目が見つかるようにする
SAME = [g.split() for g in ("計測 測定 ベンチマーク", "索引 インデックス", "待ち行列 待ち時間 キュー", "ロック 排他 競合",
                            "再計算 再利用 メモ化", "先読み 投機", "遅い レイテンシ 応答時間", "近似 誤差", "事前計算 前処理 表引き")]
CARE = "使う前に：その型が成り立つ前提を、今の問題と比べる。合わなければ使わない。数値や製品の現状を外に出すときは、出典か公式の資料で確かめ直す。"


def chapters(book):
    """(章の番号, 見出し, 本文) を順に返す。"""
    text = (ROOT / f"{book}.md").read_text(encoding="utf-8")
    for part in re.split(r"^(?=## \d+\. )", text, flags=re.M)[1:]:
        head, body = part.split("\n", 1)
        number, title = re.match(r"## (\d+)\. (.*)", head).groups()
        yield int(number), title.strip(), re.split(r"^## ", body, maxsplit=1, flags=re.M)[0]


def items():
    """(引くときの番号, 題, 教え, 全文, 章) を資料の順に返す。"""
    for book in ("modern", "classics"):
        for chapter, _, body in chapters(book):
            for block in re.split(r"^(?=### )", body, flags=re.M)[1:]:
                block = re.split(r"^---", block, maxsplit=1, flags=re.M)[0].strip()
                m, lesson = re.match(r"### ([0-9]+(?:-[0-9]+|[a-z])?)\. (.*)", block), LESSON.search(block)
                if m and lesson:
                    name = f"modern/{chapter}/{m[1]}" if book == "modern" else f"classics/{m[1]}"
                    yield name, m[2].strip(), lesson[1].strip(), block, f"{book}/{chapter}"


def steps(numbers):
    """patterns.md から、頼まれた手順の行だけを出す。"""
    found = 0
    for part in re.split(r"^(?=## )", (ROOT / "patterns.md").read_text(encoding="utf-8"), flags=re.M)[1:]:
        if re.match(r"## (\d+)", part)[1] in numbers:
            print(part.strip() + "\n")
            found += 1
    print(CARE if found else "手順の番号は 1〜8 です")
    return 0 if found else 1


def listing(where):
    """章の一覧か、1つの章（または1冊）の題を出す。"""
    if where == "all":
        for book in ("modern", "classics"):
            for number, title, body in chapters(book):
                print(f"{book}/{number}  {title}（{len(re.findall(r'^### ', body, re.M))}）")
        return 0
    rows = [(name, title) for name, title, _, _, chapter in items() if where in (chapter, chapter.split("/")[0])]
    for name, title in rows:
        print(name, title)
    if not rows:
        print("その章はありません。--list で一覧を見てください")
    return 0 if rows else 1


def search(words, either, limit):
    """題に当たった項目、教えに当たった項目、本文に何度も出る項目の順に並べる。"""
    words, hits, everything = [next((g for g in SAME if w in g), [w.lower()]) for w in words], [], list(items())
    for test in (any,) if either else (all, any):
        for order, (name, title, lesson, block, _) in enumerate(everything):
            found = [[t for t in same if t in block.lower()] for same in words]
            if test(found):
                score = sum(6 * (t in title.lower()) + 3 * (t in lesson.lower()) + min(block.lower().count(t), 5) for f in found for t in f)
                hits.append((-sum(map(bool, found)), -score, order, name, title, lesson))
        if hits:
            break
        if test is all and len(words) > 1:
            print("全部の語を含む項目はないので、どれかを含む項目を並べます")
    for *_, name, title, lesson in sorted(hits)[:limit]:
        print(f"{name}  {title}\n    {lesson}")
    if len(hits) > limit:
        print(f"（ほか {len(hits) - limit} 件。語を足すか --max を増やす）")
    if not hits:
        print("見つかりません。別の言い方で探してください")
    return 0 if hits else 1


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("words", nargs="*", help="探す語、または番号")
    p.add_argument("--step", action="store_true", help="words を手順の番号とみなす")
    p.add_argument("--full", action="store_true", help="words を項目の番号とみなし、全文を出す")
    p.add_argument("--list", nargs="?", const="all", metavar="章", help="章の一覧、または章の題")
    p.add_argument("--any", action="store_true", help="どれかの語を含めばよい")
    p.add_argument("--max", type=int, default=10, help="並べる数の上限（既定 10）")
    a = p.parse_args()
    if a.list:
        return listing(a.list)
    if not a.words:
        p.error("探す語か番号を書いてください")
    if a.step:
        return steps(a.words)
    if a.full:
        found = [block for name, _, _, block, _ in items() if name in a.words]
        print("\n\n".join(found + [CARE]) if found else "その番号の項目はありません")
        return 0 if found else 1
    return search(a.words, a.any, a.max)


if __name__ == "__main__":
    sys.exit(main())
