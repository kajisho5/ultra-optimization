#!/usr/bin/env python3
"""ロゴと、README の図を描く。画像も書体も、外部ライブラリも使わず、式で引いた線の太さだけで形を作る。

  python3 brand/draw.py            SVG を書き出す
  python3 brand/draw.py --check    置いてある SVG が、このコードの結果と同じか確かめる（違えば終了コード 1）

mark-*.svg  README の冒頭に置く、動く印（動きを減らす設定の端末では止まる）
icon-*.svg  止まった、正方形の印
word-*.svg  文字
race-*.svg  README の図（docs/images/）
"""
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
INK = {"light": "#111317", "dark": "#eceef1"}
LEAN = .36  # 線の傾き。高さ 1 あたり、上がどれだけ右へ寄るか


def f(v):
    return f"{v:.1f}".rstrip("0").rstrip(".") if abs(v) >= .05 else "0"


def smooth(a, b, x):
    t = min(1, max(0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def slat(x, y, wide, high):
    """傾いた線 1 本。x は真ん中、y は上の端"""
    k = high * LEAN / 2
    points = (x - wide / 2 + k, y), (x + wide / 2 + k, y), (x + wide / 2 - k, y + high), (x - wide / 2 - k, y + high)
    return "M" + "L".join(f"{f(a)} {f(b)}" for a, b in points) + "Z"


def page(body, box, size, title, mode, css="", more=""):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}" width="{f(size[0])}" height="{f(size[1])}" fill="{INK[mode]}"{more} role="img">\n'
            f"<title>{title}</title>\n" + (f"<style>{css}</style>\n" if css else "") + body + "</svg>\n")


# ---- 印。等号の上が元の時間、下が速くなった時間。答えは同じで、線が細くなって消えた分だけ短い

COUNT, HIGH, GAP = 24, 62, 30


def mark(mode, move):
    pitch = (226 - 30) / (COUNT - 1)
    full = pitch * .8
    top, low = "", ""
    for i in range(COUNT):
        u, x = i / (COUNT - 1), 30 + pitch * i
        rest = 1 - smooth(.12, .96, u)
        top += slat(x, 128 - GAP / 2 - HIGH, full, HIGH)
        if move:
            low += f'<path style="--w:{rest:.3f};animation-delay:{(1 - u) * 1.3 - 4.2:.2f}s" d="{slat(x, 128 + GAP / 2, full, HIGH)}"/>\n'
        elif full * rest > .25:
            low += slat(x, 128 + GAP / 2, full * rest, HIGH)
    if not move:
        return page(f'<path d="{top}{low}"/>\n', "0 0 256 256", (256, 256), "ultra-optimization", mode)
    # 傾きをまっすぐに戻してから細くし、また傾ける。こうすると、細くなっても傾きが変わらない。
    # 開始を 4.2 秒ずらすのは、動かない所で最初の 1 コマだけ見えても、完成した形になるように
    turn = f"{math.degrees(math.atan(LEAN)):.2f}deg"

    def thin(w):
        return f"transform:skewX(-{turn}) scaleX({w}) skewX({turn})"

    css = (f"@keyframes cut{{0%,8%{{{thin(1)}}}38%,88%{{{thin('var(--w)')}}}100%{{{thin(1)}}}}}"
           ".low path{transform-box:fill-box;transform-origin:center;animation:cut 7s cubic-bezier(.6,0,.2,1) infinite both}"
           f"@media(prefers-reduced-motion:reduce){{.low path{{animation:none;{thin('var(--w)')}}}}}")
    return page(f'<path d="{top}"/>\n<g class="low">\n{low}</g>\n', "8 44 240 168", (240, 168), "ultra-optimization", mode, css)


# ---- 文字。まっすぐな線と円弧だけ。小文字の高さを 100、線の太さを W とする

W = 17.0


def letters():
    """文字: (幅, 形)"""
    h, n = W / 2, 28.0  # n は、u・n・m・r の曲がりの半径
    r, top, low = 50 - h, -100 + h + n, -h - n

    def ring(x):
        return f"M{f(x - r)} -50A{f(r)} {f(r)} 0 1 1 {f(x + r)} -50A{f(r)} {f(r)} 0 1 1 {f(x - r)} -50"

    def bend(x, end):
        return f"M{f(x)} {f(top)}A{f(n)} {f(n)} 0 0 1 {end}"

    arch = f"M{f(h)} 0V-100" + bend(h, f"{f(h + 2 * n)} {f(top)}V0")
    return {
        "u": (2 * n + W, f"M{f(h)} -100V{f(low)}A{f(n)} {f(n)} 0 0 0 {f(h + 2 * n)} {f(low)}M{f(h + 2 * n)} -100V0"),
        "l": (W, f"M{f(h)} -142V0"),
        "t": (47, f"M{f(h + 6)} -132V{f(-h - 20)}A20 20 0 0 0 {f(h + 26)} {f(-h)}H47M-6 {f(-100 + h)}H47"),
        "r": (46, f"M{f(h)} 0V-100" + bend(h, f"{f(h + n)} {f(-100 + h)}H46")),
        "a": (100, ring(50) + f"M{f(100 - h)} -100V0"),
        "o": (100, ring(50)),
        "p": (100, ring(50) + f"M{f(h)} -100V42"),
        "i": (W, f"M{f(h)} -100V0M{f(h)} -142V-122"),
        "m": (4 * n + W, arch + bend(h + 2 * n, f"{f(h + 4 * n)} {f(top)}V0")),
        "z": (70, f"M2 {f(-100 + h)}H62L8 {f(-h)}H70"),
        "n": (2 * n + W, arch),
    }


# 並べたときに空いて見える所だけ、間を詰める。ほかは 20
CLOSE = {"rt": 4, "ra": 6, "tr": 14, "ti": 14, "iz": 14, "za": 10, "at": 14, "op": 12, "pt": 12, "io": 15, "lt": 18, "a-": 14}


def word(mode, text="ultra-optimization"):
    shapes, x, body = letters(), 0.0, ""
    for i, c in enumerate(text):
        if c == "-":  # 印と同じ、右へ行くほど細くなる線
            dash = "".join(slat(x + 8 + 11.5 * j, -62, 9.4 * (1 - j / 5.4), 24) for j in range(5))
            body += f'<path fill="{INK[mode]}" stroke="none" d="{dash}"/>\n'
            x += 8 + 11.5 * 4 + 22
            continue
        wide, shape = shapes[c]
        body += f'<path transform="translate({f(x)} 0)" d="{shape}"/>\n'
        x += wide + (CLOSE.get(text[i:i + 2], 20) if i + 1 < len(text) else 0)
    more = f' stroke="{INK[mode]}" stroke-width="{f(W)}"'
    return page(body, f"-8 -150 {f(x + 16)} 200", ((x + 16) * .24, 48), text, mode, more=more).replace(f'fill="{INK[mode]}"', 'fill="none"', 1)


# ---- README の図。2026-12-25 に race.py で測った値（ms、11 往復の中央値）。線 1 本が 2 ms

RACE = [("reference", "slow, plain, correct", "", 98.67), ("v1", "compares 8 bytes at a time", "kept", 77.64), ("v2", "smaller tables", "kept", 75.42),
        ("v3", "fewer bounds checks", "kept", 67.82), ("v4", "writes 4 bytes at a time", "dropped: no gain", 67.74), ("broken", "one planted mistake", "caught", None)]
TARGET, EACH = 68.16, 2.0


def race(mode):
    wide, edge, tall = 600, 14, 62
    scale = 500 / RACE[0][3]
    pitch, high = EACH * scale, 18
    lean = high * LEAN / 2
    font = "font-family=\"-apple-system,BlinkMacSystemFont,'Segoe UI',Helvetica,Arial,sans-serif\""
    goal = edge + lean + TARGET * scale
    body = f'<text x="{f(goal)}" y="20" text-anchor="middle" {font} font-size="17">target: C zlib, {TARGET:.0f} ms</text>\n'
    body += f'<path fill="none" stroke="{INK[mode]}" stroke-width="1.2" opacity=".5" d="M{f(goal)} 28V{44 + tall * 5 - 14}"/>\n'
    for i, (name, change, verdict, ms) in enumerate(RACE):
        y = 44 + tall * i
        body += f'<text x="{edge}" y="{y + 15}" {font} font-size="18"><tspan font-weight="700">{name}</tspan><tspan dx="10" opacity=".65">{change}</tspan></text>\n'
        if verdict:
            body += f'<text x="{wide - edge}" y="{y + 15}" text-anchor="end" font-weight="700" {font} font-size="18">{verdict}</text>\n'
        if ms is None:
            body += f'<text x="{edge}" y="{y + 40}" opacity=".65" {font} font-size="18">wrong answer, so its time does not count</text>\n'
            continue
        solid, gone, at = "", "", 0.0
        while at < RACE[0][3] - .01:
            x, step = edge + lean + (at + EACH / 2) * scale, min(EACH, RACE[0][3] - at)
            part = min(1, max(0, (ms - at) / EACH))  # この 2 ms のうち、まだかかっている割合
            if part > .12:
                solid += slat(x - pitch * .4 * (1 - part), y + 24, pitch * .8 * part, high)
            elif step > EACH / 2:
                gone += slat(x, y + 24, .9, high)
            at += EACH
        body += f'<path{" opacity=\".4\"" if verdict.startswith("dropped") else ""} d="{solid}"/>\n' + (f'<path opacity=".55" d="{gone}"/>\n' if gone else "")
        body += f'<text x="{wide - edge}" y="{y + 39}" text-anchor="end" {font} font-size="17">{ms:.0f} ms</text>\n'
    return page(body, f"0 0 {wide} {44 + tall * len(RACE) + 4}", (wide, 44 + tall * len(RACE) + 4), "One race: the time to compress a screen image, in milliseconds", mode)


def files():
    for mode in INK:
        yield f"brand/mark-{mode}.svg", mark(mode, True)
        yield f"brand/icon-{mode}.svg", mark(mode, False)
        yield f"brand/word-{mode}.svg", word(mode)
        yield f"docs/images/race-{mode}.svg", race(mode)


def main():
    if sys.argv[1:] == ["--check"]:
        old = [name for name, text in files() if not (ROOT / name).is_file() or (ROOT / name).read_text(encoding="utf-8") != text]
        print("\n".join(f"コードの結果と違う: {name}" for name in old) or "全部同じ")
        return 1 if old else 0
    for name, text in files():
        (ROOT / name).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / name).write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
