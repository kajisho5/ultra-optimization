---
name: ultra-optimization
description: Make a program faster, or files, apps and data smaller, without changing a single answer. A slow, correct reference races every candidate, and a bundled judge (ultra) decides what stays. Also covers safe caches, CI that skips what already passed, threads, SIMD, PGO, compression, tested parts to connect, and a list of changes drawn from 664 classic and modern sources. Use when asked to speed up, optimize, cut memory or shrink, when code, CI, builds or tests are slow, to add a cache, to port a hot loop to Rust, when tuning has hit a plateau, or to check whether fast code written by an AI can be trusted. Any language. 「速くして」「重い」「最適化して」「メモリを減らして」「小さくして」「圧縮したい」「容量を減らして」「キャッシュを入れたい」「CIやビルドやテストが遅い」「Rustに移植して速くしたい」「並列化して」「頭打ちになった」「古典から型を引いて」. Not for ordinary features or refactoring, nor for SEO, ads, prose or skills.
license: MIT
compatibility: Needs a shell (sh). The bundled tool is downloaded from GitHub, or built with Rust 1.89 or later where that is not possible. No libraries.
metadata:
  version: "0.6.0"
---

# ultra-optimization

Make it as fast, or as small, as it can get, without changing a single answer. Talk and report to people in the language they use with you.

## Make it faster

1. **Keep the current code as the reference.** It defines the right answer: the bytes, the exit code, and how it ends on damaged input. Never speed it up. If more than one answer is right (images, approximations), read [references/laws.md](references/laws.md) first.
2. **Measure where the time goes.** If the program mostly waits (network, disk, locks), faster code will not help: wait for several things at once, batch, or avoid the work. If builds, tests or CI are slow, `ultra count -- <the usual command>` finds work that is done twice, and [references/ci.md](references/ci.md) shows how to skip checks that already passed.
3. **Write the fastest version you can think of.** Your own idea first, the lists later.
4. **Prepare the judge.** Write `race.toml` (`ultra race --help` shows the format) with the reference, your version, and a copy that is **broken on purpose** by a likely mistake (`broken = true`). Cases: empty, one item, both sides of every internal boundary, all equal, random with a fixed seed, damaged, and two large ones, the only ones that are timed. If the broken copy slips through, add cases before anything else.
5. **Race.** `ultra race race.toml`. Wrong: fix it or drop it, however fast it is. No clear difference: drop it.
6. **Fill the gaps.** List the build settings as `[[knob]]` and run `ultra sweep race.toml`; it tries them all without costing you tokens. Then read [references/ideas.md](references/ideas.md), pick the three that fit the code best and that you have not tried (all cores is often one of them), and race each by itself on top of the best. Go on while they win. Tested Rust parts for close points, threads and numbers are in `parts/`.
7. **Make new inputs** with seeds you have not used, and check the winner once more with `--check`. Then take out every change that brings nothing.
8. **Leave it safe.** Keep the reference in the project's tests, with a test that compares the answers. On GitHub, read [references/keep.md](references/keep.md), so that the next agent does not tidy the speed away.
9. **Report**: how much faster and on which machine, on one thread and on all cores; what was dropped; what was checked and what was not. "Tried on these inputs" is not "proven".

If you want to loosen a rule so that a candidate passes, ask the person first. Before you build a cache, read [references/cache.md](references/cache.md): done wrong, it returns old answers.

## Make it smaller

For files, apps, downloads and stored data. What comes out has to stay exactly the same; losing quality in pictures, sound or video only counts if the person asked for it.

1. Write down today's size and which size it is: the download, on disk, or in memory. List what takes the space, largest first.
2. Read "Smaller" in [references/ideas.md](references/ideas.md), and try what fits, one change at a time, leaving out before packing.
3. After every change, unpack or run it and compare with the original, byte for byte, also for empty, tiny, random and already packed inputs.
4. Let the judge weigh. Put `goal = "size"` at the top of `race.toml`. For packing, an entry has `pack` (`{in}` to `{packed}`) and `cmd` (`{packed}` to `{out}`), and the reference is a plain copy. For an app or a build, `weigh` names the files and folders that count; an unpacker that has to come along counts too. `ultra race --help` shows the format. For build settings, `ultra sweep race.toml` then looks for the smallest by itself.
5. Put size, time to pack, time to unpack and memory in one table, next to an established tool (zstd, xz or brotli, at a fast and at its strongest setting), on data that you did not tune with. Smaller but much slower is a trade, not a win: say so, and let the person decide.
6. Random, encrypted and already packed data does not shrink. No method shrinks every file. If someone claims it, the check is wrong.

## The tool

```bash
sh <this skill's folder>/install.sh
```

It prints one line: the command to use wherever this text says `ultra`. Shells may forget variables between calls, so write out the full path. It takes the right version if it is there, else downloads it from the GitHub release and checks its SHA-256, else builds it with cargo. No admin rights.

If a sandbox without network or without write access to the home folder is why it fails, ask for permission to run this one command outside. If only the home folder is closed, put `XDG_DATA_HOME=<a folder you may write to, not under version control>` in front. If it still fails, compare the answers and the ratio of the times with a script of your own, and say in the report that the bundled judge was not used.

## Read only when needed

- Whole projects, long work, or a step that is unclear: [references/steps.md](references/steps.md)
- Stuck, and the target is far away: `ultra next --help` (the tool hands out every change in rounds, which costs many tokens), then a relay of fresh sessions, [references/relay.md](references/relay.md)
- Threads you write yourself: [references/parallel.md](references/parallel.md). Several agents at once: [references/agents.md](references/agents.md)
- Rust, or moving to it: [references/rust.md](references/rust.md)
- Rattle, Blood, Trust, whizzler, and where this method comes from: [references/languages.md](references/languages.md)
- Patterns on other subjects (design, incidents, ways of working): `ultra lookup word word`, in English or Japanese
- A fast candidate was wrong: `ultra race race.toml --card` draws `red-card.png`, without names or data, for people who like to show it
