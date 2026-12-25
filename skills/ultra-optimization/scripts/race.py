#!/usr/bin/env python3
"""同じ仕事をする実行ファイルを競わせ、正しさ → 速さ → メモリの順に判定する。

使い方:
  python3 race.py race.toml                 正しさを調べ、全候補を交互に走らせて判定する
  python3 race.py race.toml --check         正しさだけ調べる（速さは測らない）
  python3 race.py race.toml --against v2    v2 を相手に勝ち負けを決める（省略時は先頭の候補）
  python3 race.py race.toml --against v2 --only v3   v2 と v3 だけを競わせる（途中の確認はこれで足りる）
  python3 race.py race.toml --log race.jsonl  結果を1行ずつ書き足す

race.toml:
  rounds = 11            # 往復の回数（省略時 11）
  min_gain = 1.03        # これ未満の差は「差なし」（省略時 1.03）

  [[entry]]              # 先頭が参照実装。遅くてよいので、仕様どおりの素直な実装を置く
  name = "reference"
  cmd = ["./reference", "{in}", "{out}"]

  [[entry]]
  name = "v2"
  cmd = ["./v2", "{in}", "{out}"]

  [[entry]]              # わざと壊した実装。見逃したら、判定が甘い
  name = "broken"
  cmd = ["./broken", "{in}", "{out}"]
  broken = true

  [[case]]
  name = "空のファイル"
  in = "cases/empty.bin"
  time = false           # 正しさだけに使う（省略時 true）
  want = "cases/empty.want"   # 任意。参照実装とは出どころの違う正解

キャッシュを使う候補は、cmd に {cache} を書く。空のフォルダを渡し、次の5つで正しく答えるか調べる。
  1回目 / 同じ入力の2回目 / 大きさと更新時刻を変えずに中身だけ変えた入力 /
  保存データが途中で切れていたとき / 保存データの中身が壊れていたとき
速さは「初回」と「2回目」に分けて出す。

{out} を使わない候補は、標準出力を答えとして比べる。終了コードも答えの一部とみなす。
パスは race.toml のあるフォルダから見た位置。Python 3.11 以上。外部ライブラリは使わない。

終了コード: 0 全部正しい / 1 間違えた候補がある、または判定が甘い / 2 設定の誤り
"""
import argparse
import datetime
import hashlib
import json
import os
import pathlib
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
import tomllib


def stop(message):
    print(f"設定の誤り: {message}", file=sys.stderr)
    sys.exit(2)


def load(path):
    try:
        conf = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as e:
        stop(f"{path} を読めません（{e}）")
    entries, cases = conf.get("entry", []), conf.get("case", [])
    fair = [e for e in entries if not e.get("broken")]
    if not entries or entries[0].get("broken"):
        stop("先頭の [[entry]] は参照実装にしてください")
    if not cases:
        stop("[[case]] がありません")
    for kind, items in (("entry", entries), ("case", cases)):
        names = [i.get("name") for i in items]
        if None in names or len(set(names)) != len(names):
            stop(f"[[{kind}]] の name が抜けているか、重なっています")
    for e in entries:
        if not isinstance(e.get("cmd"), list) or not e["cmd"]:
            stop(f"{e['name']} の cmd は配列で書いてください")
    for c in cases:
        for key in ("in", "want"):
            if key in c and not (path.parent / c[key]).is_file():
                stop(f"{c['name']} の {key} が見つかりません: {c[key]}")
    return conf, entries, fair, cases


def digest(path):
    """ファイルのハッシュ。全部を読み込むとメモリの測定が狂うので、少しずつ読む。"""
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def flip(path, at):
    """at バイト目を1ビットだけ変える。もう一度呼ぶと元に戻る。"""
    with open(path, "r+b") as f:
        f.seek(at)
        byte = f.read(1)[0]
        f.seek(at)
        f.write(bytes([byte ^ 1]))


def reuses(entry):
    return any("{cache}" in a for a in entry["cmd"])


def empty(folder):
    """キャッシュ用のフォルダを空で作り直す。消すのは、このスクリプトが作った一時フォルダの中だけ。"""
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    return folder


def run(entry, case, base, scratch, timeout, warm=False, source=None):
    """1回走らせて (答えのハッシュ, 秒, 最大メモリMB または None, エラーの頭) を返す。

    warm が偽なら、キャッシュ用のフォルダを空にしてから走らせる。
    """
    out, cache = pathlib.Path(scratch) / "out", pathlib.Path(scratch) / "cache"
    out.unlink(missing_ok=True)
    if reuses(entry) and not warm:
        empty(cache)
    source = str(source or (base / case["in"]).resolve()) if "in" in case else ""
    cmd = [a.replace("{in}", source).replace("{out}", str(out)).replace("{cache}", str(cache)) for a in entry["cmd"]]
    if os.sep in cmd[0] or "/" in cmd[0]:
        cmd[0] = str((base / cmd[0]).resolve())
    with tempfile.TemporaryFile() as so, tempfile.TemporaryFile() as se:
        start = time.perf_counter()
        try:
            p = subprocess.Popen(cmd, stdout=so, stderr=se, stdin=subprocess.DEVNULL, cwd=base)
        except OSError as e:
            stop(f"{entry['name']} を起動できません（{e}）")
        memory = None
        try:
            if hasattr(os, "wait4") and timeout is None:
                _, status, usage = os.wait4(p.pid, 0)
                p.returncode = os.waitstatus_to_exitcode(status)
                memory = usage.ru_maxrss / (1024 * 1024 if sys.platform == "darwin" else 1024)
            else:
                p.wait(timeout)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
            return "時間切れ", time.perf_counter() - start, None, f"{timeout} 秒で打ち切り"
        seconds = time.perf_counter() - start
        so.seek(0)
        se.seek(0)
        body = digest(out) if out.is_file() else hashlib.file_digest(so, "sha256").hexdigest()
        error = se.read(300).decode(errors="replace").strip()
    return f"{p.returncode}:{body}", seconds, memory, error


def spoil(folder, how):
    """保存データを全部壊す。壊した数を返す。"""
    n = 0
    for f in folder.rglob("*"):
        if f.is_file() and not f.is_symlink() and f.stat().st_size:
            f.chmod(0o600)
            if how == "切れた":
                os.truncate(f, f.stat().st_size // 2)
            else:
                flip(f, f.stat().st_size // 2)
            n += 1
    return n


def honest(entry, twin, case, base, scratch, timeout):
    """キャッシュを使う候補が、古い結果や壊れた結果を答えないか調べる。

    (おかしな点, 入力を変えたとき参照実装の答えも変わったか) を返す。参照実装の答えが変わらないケースでは、
    古い結果を答えても見分けがつかない。
    """
    source = pathlib.Path(scratch) / ("in" + pathlib.Path(case["in"]).suffix)
    shutil.copyfile(base / case["in"], source)
    cache, bad, answers = pathlib.Path(scratch) / "cache", [], set()

    def same(what, warm=True):
        want, *_ = run(twin, case, base, scratch, timeout, warm=True, source=source)
        got, _, _, error = run(entry, case, base, scratch, timeout, warm=warm, source=source)
        answers.add(want)
        if got != want:
            bad.append(f"{case['name']}: {what}{'  ' + error.splitlines()[0] if error else ''}")

    same("1回目の答えが違う", warm=False)
    same("2回目の答えが違う")
    for how in ("切れた", "壊れた"):
        if spoil(cache, how):
            same(f"保存データが{how}のに、そのまま使った")
        run(entry, case, base, scratch, timeout, source=source)
    before = source.stat()
    for at in sorted({0, before.st_size // 2, before.st_size - 1}) if before.st_size else ():
        for test in (True, False):  # 変えて調べ、元に戻す
            flip(source, at)
            os.utime(source, ns=(before.st_atime_ns, before.st_mtime_ns))
            if test:
                same(f"{at} バイト目を変えたのに、古い結果を使った")
    return bad, len(answers) > 1


def check(entries, cases, base, scratch, timeout):
    """全候補に全部のケースを解かせる。

    (間違えた候補の {名前: [理由]}, 速さを測らない小さなケースでかかった最短の秒 {名前: 秒}) を返す。
    後ろの値は、起動などの固定の時間の目安に使う。
    """
    wrong, fixed = {e["name"]: [] for e in entries}, {}
    told = {e["name"]: False for e in entries if reuses(e)}
    for c in cases:
        twin, seconds, *_ = run(entries[0], c, base, scratch, timeout)
        if not c.get("time", True):
            fixed[entries[0]["name"]] = min(seconds, fixed.get(entries[0]["name"], seconds))
        if "want" in c:
            want = "0:" + digest(base / c["want"])
            if twin != want:
                wrong[entries[0]["name"]].append(f"{c['name']}: 別の出どころの正解と違う")
        for e in entries[1:]:
            got, seconds, _, error = run(e, c, base, scratch, timeout)
            if not c.get("time", True):
                fixed[e["name"]] = min(seconds, fixed.get(e["name"], seconds))
            if got != twin:
                why = "答えが違う" if got.split(":")[0] == twin.split(":")[0] else f"終わり方が違う（{got.split(':')[0]}）"
                wrong[e["name"]].append(f"{c['name']}: {why}{'  ' + error.splitlines()[0] if error else ''}")
            elif reuses(e) and "in" in c:
                bad, differs = honest(e, entries[0], c, base, scratch, timeout)
                wrong[e["name"]] += bad
                told[e["name"]] |= differs
    for name, seen in told.items():
        if not seen and not wrong[name]:
            wrong[name].append("入力を変えると参照実装の答えも変わるケースがなく、古い結果かどうか見分けられない")
    return wrong, fixed


def memory_floor():
    """これ以下のメモリは測れない。子プロセスの最大値には、起動した側（このスクリプト）の分が含まれる。"""
    try:
        import resource
    except ImportError:
        return 0
    return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (1024 * 1024 if sys.platform == "darwin" else 1024)


def judge(ratios, min_gain):
    """相手の時間 ÷ 自分の時間 を往復ごとに並べたものから、勝ち負けを決める。

    中央値だけで決めると、たまたま速かった1回に引っぱられる。4分の3の往復で
    差が出ていて、中央値も min_gain を超えたときだけ勝ち負けを認める。
    """
    low, middle, high = statistics.quantiles(ratios, n=4)
    if low > 1 and middle >= min_gain:
        return middle, "速い"
    if high < 1 and middle <= 1 / min_gain:
        return middle, "遅い"
    return middle, "差なし"


def commit(base):
    r = subprocess.run(["git", "-C", str(base), "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("conf", type=pathlib.Path)
    p.add_argument("--check", action="store_true", help="正しさだけ調べる")
    p.add_argument("--against", help="勝ち負けの相手（省略時は先頭の候補）")
    p.add_argument("--only", metavar="v3,v4", help="走らせる候補をしぼる（参照実装・相手・わざと壊した実装は自動で入る）")
    p.add_argument("--rounds", type=int, help="往復の回数")
    p.add_argument("--timeout", type=float, help="正しさを調べるときの、1回の上限（秒）")
    p.add_argument("--log", type=pathlib.Path, help="結果を書き足す JSONL")
    a = p.parse_args()
    conf, entries, fair, cases = load(a.conf)
    base = a.conf.resolve().parent
    rounds = a.rounds or conf.get("rounds", 11)
    if rounds < 4:
        stop("rounds は 4 以上にしてください（少ないと、ばらつきを見分けられません）")
    against = a.against or entries[0]["name"]
    if against not in [e["name"] for e in fair]:
        stop(f"--against {against} という候補はありません")
    only = {n.strip() for n in a.only.split(",")} | {against} if a.only else {e["name"] for e in entries}
    if only - {e["name"] for e in entries}:
        stop(f"--only {a.only} に、ない候補が入っています")
    entries = [e for i, e in enumerate(entries) if i == 0 or e["name"] in only or e.get("broken")]

    with tempfile.TemporaryDirectory(dir="/dev/shm" if os.path.isdir("/dev/shm") else None) as scratch:
        wrong, fixed = check(entries, cases, base, scratch, a.timeout)
        failed = False
        print(f"正しさ（{len(cases)} ケース）")
        for e in entries:
            bad = wrong[e["name"]]
            if e.get("broken"):
                failed |= not bad
                print(f"  {e['name']}: " + (f"わざと壊した実装を見つけた（{bad[0]}）" if bad else
                                             "見逃した。ケースが足りないので、先に足す"))
            else:
                failed |= bool(bad)
                print(f"  {e['name']}: " + ("正しい" if not bad else f"失格 {len(bad)} ケース  例 {bad[0]}"))
        if not any(e.get("broken") for e in entries):
            print("  注意: わざと壊した実装（broken = true）がないので、判定が厳しいかどうかは分からない")
        if a.check or wrong[entries[0]["name"]]:
            sys.exit(1 if failed else 0)

        racers = [e for e in fair if e["name"] in only and not wrong[e["name"]]]
        if against not in [e["name"] for e in racers]:
            stop(f"--against {against} は失格なので、相手にできません")
        cpu = platform.processor() or platform.machine()
        if os.path.exists("/proc/cpuinfo"):
            with open("/proc/cpuinfo", encoding="utf-8", errors="replace") as f:
                cpu = next((l.split(":", 1)[1].strip() for l in f if l.startswith("model name")), cpu)
        print(f"\n速さ（{rounds} 往復の中央値、相手は {against}、{cpu}、{os.cpu_count()} スレッド）")
        rows, floor = [], memory_floor() * 1.05
        for c in cases:
            if not c.get("time", True):
                continue
            lanes = [n for e in racers for n in ([e["name"]] + ([e["name"] + "（2回目）"] if reuses(e) else []))]
            t, m = {n: [] for n in lanes}, {n: 0 for n in lanes}
            for e in racers:  # 1回目は捨てる（ファイルの読み込みなどで遅い）
                run(e, c, base, scratch, None)
            for i in range(rounds):
                for e in racers if i % 2 == 0 else racers[::-1]:
                    for warm in (False, True) if reuses(e) else (False,):
                        _, s, memory, _ = run(e, c, base, scratch, None, warm=warm)
                        n = e["name"] + ("（2回目）" if warm else "")
                        t[n].append(s)
                        m[n] = max(m[n], memory or 0)
            print(f"  {c['name']}")
            for n in lanes:
                gain, verdict = judge([x / y for x, y in zip(t[against], t[n])], conf.get("min_gain", 1.03))
                verdict = "（相手）" if n == against else f"{gain:5.2f} 倍 {verdict}"
                small = 0 < m[n] <= floor
                size = "メモリ未計測" if not m[n] else f"{'≤' if small else ' '}{max(m[n], floor):4.0f} MB"
                print(f"    {n:<16} {statistics.median(t[n]) * 1000:9.1f} ms"
                      f"  （{min(t[n]) * 1000:.1f}〜{max(t[n]) * 1000:.1f}）  {size}  {verdict}")
                rows.append({"case": c["name"], "entry": n, "ms": round(statistics.median(t[n]) * 1000, 2),
                             "mb": round(m[n], 1) if m[n] and not small else None, "gain": round(gain, 3), "verdict": verdict.strip()})
            share = fixed.get(against, 0) / statistics.median(t[against])
            if share > 0.2:
                print(f"    注意: 起動などの固定の時間が約 {min(share, 1):.0%} ある。差が薄まって見えるので、入力を大きくして測り直す")
    if a.log:
        head = {"at": datetime.datetime.now().astimezone().isoformat(timespec="seconds"), "commit": commit(base),
                "cpu": cpu, "threads": os.cpu_count(), "against": against, "rounds": rounds}
        with a.log.open("a", encoding="utf-8") as f:
            f.write(json.dumps(head | {"disqualified": [n for n, b in wrong.items() if b], "results": rows},
                               ensure_ascii=False) + "\n")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
