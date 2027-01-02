<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/mark-dark.svg">
    <img src="brand/mark-light.svg" width="180" alt="The ultra-optimization mark: an equals sign made of slanted strokes. In the lower bar, the strokes get thinner toward the right and vanish.">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/word-dark.svg">
    <img src="brand/word-light.svg" height="48" alt="ultra-optimization">
  </picture>
</p>

<p align="center"><b>Make code as fast as it can get, without changing a single answer.</b><br>
A prompt to paste, and an Agent Skill with a judge for when it has to be strict. For Claude Code, Codex, Gemini CLI, Cursor and other coding agents.</p>

<p align="center">
  <a href="https://kajisho5.github.io/ultra-optimization/"><b>Website</b></a> ·
  <a href="#just-paste-this"><b>Just paste this</b></a> ·
  <a href="#install"><b>Install</b></a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#the-judge">The judge</a> ·
  <a href="#the-red-card">Red card</a> ·
  <a href="#ci-that-skips-what-passed">CI</a> ·
  <a href="#results">Results</a> ·
  <a href="#limits">Limits</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-111317.svg"></a>
  <a href="https://github.com/kajisho5/ultra-optimization/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/kajisho5/ultra-optimization?color=111317"></a>
  <img alt="Written in Rust, no dependencies" src="https://img.shields.io/badge/written_in-Rust%2C_no_dependencies-111317.svg">
</p>

## Just paste this

Nothing to install. It works with any AI that can run commands.

**Faster:**

```text
Make this program as fast as you can, without changing a single answer.
1. Keep the current code as the reference. It defines the right answer, exit code included.
2. Measure where the time goes. Then write the fastest version you can think of.
3. Compare it with the reference, byte for byte, on empty, single, damaged and random inputs and on
   sizes around every boundary. Break a copy on purpose: if your comparison misses that, add inputs.
4. Read https://raw.githubusercontent.com/kajisho5/ultra-optimization/main/skills/ultra-optimization/references/ideas.md
   Pick three changes that fit this code and that you have not tried. Try each by itself.
5. Try all cores and the build settings too.
6. Run the old and the new version in turns, 7 times or more. Drop what is not clearly faster.
7. Tell me how much faster it is, what you checked, and what you did not check.
```

**Smaller**, for files, apps and data:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/small-dark.svg">
    <img src="docs/images/small-light.svg" width="600" alt="Strokes of three widths stand in mixed order. They are arranged by width, packed close together, and unpacked into exactly the order they had at first.">
  </picture>
</p>

```text
Make this as small as you can: <a file, an app, a data format>. What comes out must stay exactly the same.
1. Write down the size now, and list what takes the space, largest first.
2. Read "Smaller" in https://raw.githubusercontent.com/kajisho5/ultra-optimization/main/skills/ultra-optimization/references/ideas.md
   Try what fits, one change at a time: leave out first, then arrange, then pack.
3. After each change, unpack or run it and compare with the original, byte for byte. Also try empty,
   tiny, random, already packed, damaged and cut-off inputs.
4. Put size, packing time and unpacking time in one table, next to zstd, xz or brotli, on data
   that you did not tune with. Drop what brings nothing.
5. Tell me what it costs in time, what you checked, and what you did not check.
```

If your AI cannot open web pages, paste the text of [the list of ideas](skills/ultra-optimization/references/ideas.md) after the prompt. These prompts are new: they have not been measured against simply asking for faster code. [What we did measure](#does-the-skill-help) is further down.

Install the skill as well if you want the same strict judge every time, build settings tried without spending tokens, CI that skips what passed, or if you do not want to paste anything.

## One real race

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/race-dark.svg">
    <img src="docs/images/race-light.svg" width="600" alt="Chart of one race. The reference takes 99 ms. v1, v2 and v3 each change one thing and get faster, down to 68 ms, level with C zlib. v4 brings no gain and is dropped. A planted mistake is caught.">
  </picture>
</p>

Compressing a 6.2 MB screen image with a zlib written in Rust. The output had to equal that of C zlib, byte for byte, in all 23 test cases. Each candidate adds one change to the winner before it. One stroke is 2 ms, and the thin strokes are the time that is gone. The bars run at the measured speeds, slowed down 26 times.

## Why

Ask a coding agent to make something faster, and it will hand you faster code. What you cannot see is whether the answers are still right. Fast code breaks at the edges: the empty file, the length one past the buffer, the cache that returns yesterday's result. The tests you already have may never look there.

With this skill, the agent builds the check before it touches the code:

- **A slow reference defines the right answer.** Every candidate has to give the same one.
- **The check is checked.** The agent plants a mistake on purpose. If the check misses it, the check is fixed first.
- **One change at a time.** A change without a measurable gain is dropped, however clever it is.
- **A program judges, not the agent.** Correct comes first, then fast, then small.

## Install

```sh
npx skills add kajisho5/ultra-optimization
```

It asks which agents you use and puts the skill where they look for it: Claude Code, Codex, Gemini CLI, Antigravity, Cursor, GitHub Copilot, opencode and others. Muse Code is not in its list, but reads the shared folder: add `-g -a universal`. To copy the folder yourself:

```sh
git clone https://github.com/kajisho5/ultra-optimization
mkdir -p ~/.agents/skills   # Claude Code: ~/.claude/skills
cp -r ultra-optimization/skills/ultra-optimization ~/.agents/skills/
```

An agent that cannot read skills, but can open web pages and run commands, gets this instead:

> Read https://github.com/kajisho5/ultra-optimization/blob/main/skills/ultra-optimization/SKILL.md, clone the repository, and follow that file to make this faster.

You do not need Rust. The first time, the agent runs [`install.sh`](skills/ultra-optimization/install.sh), which downloads one file of about 1.5 MB for your system from the [release](https://github.com/kajisho5/ultra-optimization/releases/latest), checks its SHA-256 and puts it in `~/.local/share/ultra-optimization`. No admin rights, no change to your `PATH`. If the download does not work, it builds the tool from source with `cargo`.

The files are built by [this repository's workflow](.github/workflows/check.yml), and GitHub signs where they come from. To check that yourself:

```sh
gh attestation verify ultra-linux-x64 --repo kajisho5/ultra-optimization
```

Then say what is slow:

> This export takes 40 seconds. Make it faster.

> Our CI needs 20 minutes. Find out why and fix it.

> Move the hot loop of this script to Rust.

> An agent wrote this fast parser. Can I trust it?

> This app is a 200 MB download. Make it smaller.

## How it works

| Step | What the agent does |
|---|---|
| 1. Measure | Finds the part that takes the time and sets a target in numbers. If the program is waiting for a disk or a network, faster code will not help, and the agent says so. |
| 2. Set the rules | Writes down what must stay the same, such as bytes, rounding and exit codes, and what may change. |
| 3. Keep a reference | Keeps a plain version that defines the right answer, and gets one more answer from an independent source, such as the original C library. |
| 4. Test the judge | Collects edge cases, random inputs with a fixed seed and damaged inputs, and plants a mistake that has to be caught. |
| 5. Skip work | Takes out stages that nothing needs. Where the same input keeps coming back, tries a cache before tuning anything. In CI, skips the checks that already passed. |
| 6. Race | Writes the fastest version it can think of and races it. Then lets the tool try every build setting by itself, and picks what it missed from the list of ideas. One change at a time. |
| 7. Lock it in | Leaves the reference in the test suite and limits the speed as a ratio, not in milliseconds. So that the next agent does not tidy the speed away, it also leaves a comment, a line in your instructions for agents, and a pull request that lists what lost. |
| 8. Report | Says what helped, what was dropped, on which machine, and what was not checked. |

Any programming language will do, because the judge compares what programs write, not how they are written.

If your agent can run other agents, they can build the candidates at the same time: one change, one folder and one branch each. The [guide for that](skills/ultra-optimization/references/agents.md) covers what they would otherwise trip over, and one agent does all the merging.

When a session runs out of ideas, the work goes on as a relay. A new session gets the code, the rules and the judge, and nothing else: no conversation, no notes, no numbers, not even the comments in the code. That way, it cannot inherit what the last one believed. It cannot approve its own work either. Somebody else does that, with inputs the runner has never seen. The [guide for the relay](skills/ultra-optimization/references/relay.md) also explains how to keep `unsafe` code in check, and why people should go on editing the slow version, not the fast one.

## The judge

[`ultra race`](skills/ultra-optimization/tool/src/race.rs) runs every candidate on every case. The agent describes the race in a small file:

```toml
[[entry]]        # first: the reference
name = "reference"
cmd = ["./reference", "{in}", "{out}"]

[[entry]]
name = "v1"
cmd = ["./v1", "{in}", "{out}"]

[[entry]]        # a planted mistake
name = "broken"
cmd = ["./broken", "{in}", "{out}"]
broken = true

[[case]]
name = "empty file"
in = "empty.bin"
time = false     # compare, do not time

[[case]]
name = "large file"
in = "large.bin"
```

```sh
# compare all answers, then race
ultra race race.toml

# compare the answers only
ultra race race.toml --check
```

- **Correct first.** One wrong byte or a different exit code puts a candidate out of the race.
- **Fair timing.** The candidates take turns, and the order is reversed every round. To count as faster, a candidate has to win in at least three of four rounds, by 3% or more in the median. Anything less is reported as no difference.
- **Caches are put to the test.** For a candidate with a cache, the judge changes one bit of the input and keeps its size and date. It also cuts the stored data in half and damages it. A candidate that then returns an old or broken answer is out.
- **Threads are put to the test.** A candidate that can use threads runs with 1, 2, 3, 7 and more of them, three times each. One answer that changes puts it out, and its time on one thread is always shown next to its time on all cores.
- **One measurement at a time.** Races that run on the same machine wait for each other before they time anything. `ultra busy -- cargo build` keeps a build out of the way too.
- **It fails loudly.** If a candidate is wrong, or if the planted mistake gets through, the exit code is 1.

- **Small instead of fast.** With `goal = "size"`, the judge weighs what a program packs, a build or an app, and the smallest correct one is best. Unpacking happens without the original in sight, and what the packer leaves beside its file is thrown away.

```text
Size (bytes, against copy)
  text
    copy                     744,972  (baseline)
    gzip -9                  276,279  62.9% smaller
    xz -9e                   207,016  72.2% smaller
```

- **More than one right answer.** For images or approximations, you write laws that every answer has to obey, such as "the error is at most 0.01". The planted mistake has to break one of them, or the judge refuses to start.

## The red card

<p align="center">
  <img src="docs/images/red-card.png" width="640" alt="A red card. The AI made it 4.1x faster. Wrong answer. Failed 2 of 8 checks.">
</p>

When code is faster but wrong, the judge can draw a card for it:

```sh
ultra race race.toml --card
```

This one is real: a program that had only memorized the answers it knew. The card is a picture on your own disk, `red-card.png`. It names no files and shows no data, and nothing is sent anywhere. If every fast candidate is right, there is no card.

## CI that skips what passed

`ultra ci` runs your checks and writes down the ones that pass. A check runs again only when something it depends on has changed: its command, its files, a tool or an environment variable. After a failure, everything that passed stays passed, and only the rest runs.

```toml
[[check]]
name = "unit tests"
cmd = ["cargo", "test", "--locked"]
files = ["src", "tests", "Cargo.toml", "Cargo.lock"]   # default: the whole repository
with = [["rustc", "--version"]]                        # its output counts too
```

```sh
# run what changed and what failed
ultra ci ci.toml

# find files you forgot to list
ultra ci ci.toml --strict

# run everything, for the main branch
ultra ci ci.toml --all
```

- **It looks at the content.** Dates and sizes do not count. Undo a change, and the old pass is good again.
- **A forgotten file is the one real danger**, because the check would be skipped although it could fail. `--strict` runs every check in a folder that holds only the files you listed.
- **The checks that failed last time run first**, then new ones, then the quick ones.
- **What passed in the pull request does not run again on main.** If every file is the same after the merge, the workflow starts nothing, and a release does not have to wait for a free Mac.

It works with any CI. For GitHub Actions, there is a [workflow to copy](skills/ultra-optimization/references/ci.md), and [this repository](.github/ci.toml) uses it as well.

## The same work, twice

A slow build is often a build that does the same thing again. Put `ultra count --` in front of the usual command, and it lists the compilations that ran more than once:

```sh
ultra count -- cargo test
```

```text
   18 runs   1586.1 s   rustc volund                 17 could be saved, 1450.7 s
```

That is from the tests of [VOLUND](https://github.com/kajisho5/volund), a framework for audio plugins. Each test built the same framework again in a folder of its own. After the tests shared that build, it ran 4 times, and 174 tests took 316 s instead of 638 s (2 cores, with other work on the machine).

It changes nothing in your project, and the output and the exit code of the command stay the same. It sees the compilers that are found through `PATH`, such as `rustc`, `cc`, `clang`, `swiftc` and `tsc`; `--tool` adds others. The time it adds was too small to see: the 174 tests took 268 s with it, and 248 s and 273 s without.

## What to try

**Your agent's own idea first.** Then two things that catch what it did not think of.

**Settings, without an agent.** [`ultra sweep`](skills/ultra-optimization/tool/src/sweep.rs) builds and races every value of every setting by itself, one setting at a time, and keeps what wins: compiler flags, buffer sizes, thresholds, the number of threads. It costs no tokens. With `goal = "size"`, it looks for the smallest build: a word counter of ten lines in Rust went from 466 KB, the normal release build, to 294 KB (37% smaller) at the same speed. Ten builds with four settings found that.

**A list of ideas.** [45 changes that make code faster, and lists for making things smaller, for cheaper arithmetic and for shorter code](skills/ultra-optimization/references/ideas.md), on one page. For three of them, there are [tested Rust files to connect](skills/ultra-optimization/parts), without `unsafe` or dependencies: finding close points, spreading work over all cores, and reading and writing numbers.

**When it is stuck.** [`ultra next`](skills/ultra-optimization/tool/src/next.rs) measures the program, asks for a few facts, and hands out all 45 changes in rounds of six. The agent has to write each one or copy the line of code that shows why it cannot be made. This is thorough and costs many tokens. It is not the default, for [a reason](#does-the-skill-help).

The 45 changes are drawn from 149 of the 664 entries in the library: incident reports, papers, RFCs, design patterns, new languages, and classics from algorithms, mathematics, puzzles and Japanese crafts. The other 515 cannot be tried as one change to the code, because they are about judging, failures, security or ways of working. [`ultra lookup`](skills/ultra-optimization/tool/src/lookup.rs) searches all of them, in English or Japanese. Titles and lessons are in English; the full texts are in Japanese.

## Results

All numbers were measured on 25 December 2026 with Rust 1.100, on a virtual machine with two cores of an Intel Xeon at 2.1 GHz.

**A zlib in Rust.** This is the race in the chart above, with a second input. The rule was the same bytes as C zlib 1.3 at level 9.

| | Image, 6.2 MB | JSON, 2.6 MB | |
|---|--:|--:|---|
| Reference | 99 ms | 752 ms | |
| v1 | 1.29× | no gain | kept |
| v2 | 1.32× | 1.69× | kept |
| v3 | **1.49×** | **1.85×** | kept |
| v4 | same as v3 | same as v3 | dropped |
| C zlib 1.3 | 1.44× | 1.98× | target |

The winner is level with C on the image and 6% behind it on the JSON file, without a line of `unsafe` code.

**A cache.** Searching a 20-second video in 1080p for black frames took 2,355 ms. With the cache, it takes 2,411 ms the first time and 62 ms after that.

**Compiler settings.** In a video and audio engine of 45,000 lines of Rust, link-time optimization with a single codegen unit made silence detection 1.89 times as fast and shrank the programs from 16.8 to 13.2 MB. Profile-guided optimization on top of that slowed H.264 decoding to between 0.83 and 0.94 times its original speed, so it was dropped.

**Two races at once.** This was measured on 26 December, with Rust 1.101. A candidate that uses both cores was 1.79 times as fast as the reference. When a second race ran at the same time without waiting, both races called it no faster at all. With waiting, both got 1.79 and 1.80.

**Two cheats.** These were planted on 26 December, with Rust 1.101. One program had memorized the answers to the five inputs in its race. It passed, and was called 154 times as fast as the reference. Three inputs it had not seen put it out. The other one read a few bytes past the end of its data. Every answer was right, in seven cases with 50 runs each, and it was 5.7 times as fast. Built with AddressSanitizer and entered in the same race, it stopped in six of the seven.

<a name="does-the-skill-help"></a>
**Does the skill help?** On small programs, we could not show that it does. On 26 December, agents with a small model made four short programs faster, once without the skill and once with a version of it:

| Program | Without the skill | With it | How the agent worked with it |
|---|--:|--:|---|
| Counting close points | 129× | 185× (void) | own idea first, but did not follow the method |
| | | 116× | version 0.4.0, chose from the library |
| | | 109× | took its changes from the tool |
| Summing up a log | 34× | 41× | own idea in the end |
| Game of life | 60× | 57× | own idea first |
| Blurring a picture | 26× | 22× | took its changes from the tool |

These are speeds against the original, one run each, so small differences mean nothing. Every answer was right, with and without the skill. With it, the agents used up to 42% more tokens. Letting the tool choose, which was the first plan for this version, ended slower both times, so it is now the last resort. The version that is described here, with the agent's own idea first and the list afterwards, has not been measured yet. Large programs, long sessions and larger models have not been tried either. [All runs, plans and mistakes](bench/0.5.0/README.md).

**This tool, on itself.** Hashing decides how long `ultra ci` takes to see that nothing has changed. With the CPU's own SHA-256 instructions, a 64 MB file takes 45 ms instead of 243 (5.4×), and 20 MB take 21 instead of 94 (4.4×). All 14 answers matched Python's `hashlib`, and a planted mistake was caught. Measured on 26 December with Rust 1.101, on a virtual machine with two cores of an Intel Xeon at 2.3 GHz that was busy with another job.

**This repository's CI.** A pull request that changes only the documentation used to run every check, which took 26 seconds on Linux and 51 or more on Windows. With `ultra ci`, it takes 12 and 18. A change to the tool itself still runs everything that depends on it, so it takes as long as before.

## Requirements

- A coding agent that can run commands. Real work has been done with Claude only. Codex CLI 0.180, Gemini CLI 0.74 and opencode 1.19 were checked to find the skill, but no task was run with them. Google Antigravity ([documentation](https://antigravity.google/docs/skills)) and Meta's Muse Code are said to read the same folder; that was not tried. Codex keeps commands off the network by default, so it asks you before it downloads the tool.
- Linux, macOS or Windows, on x64 or ARM. On Windows, the installer needs the `sh` that comes with Git.
- Anywhere else, Rust 1.89 or later, to build the tool. It is written in Rust, with no dependencies.

The tests run on x64 Linux, ARM macOS and x64 Windows. On the other three, the finished file is installed and started before a release. Memory is measured on Linux and macOS.

## Limits

- **Evidence, not proof.** The judge compares answers on the cases it is given. For small functions, the skill suggests a proof tool such as [Kani](https://github.com/model-checking/kani).
- **Repeatable programs only.** If the output depends on the clock, on chance or on the network, that has to be fixed first.
- **Sizes can still be faked on purpose.** The judge keeps only the packed file between packing and unpacking, and counts the unpacker if you name it. It does not search the disk for data that a packer has hidden elsewhere.
- **The relay is new.** Its steps have been tried out, but not how much speed a second or third session adds.
- **Timings vary.** A busy or virtual machine blurs small gains. The judge then reports no difference rather than a lucky win.

## Where the ideas come from

Four projects shaped the method. Only ideas were taken from them, no code.

| Project | Idea |
|---|---|
| [Rattle](https://github.com/anthropics/rattle) | A slow, short version is the specification. A planted bug tests the test. |
| [Blood](https://github.com/anomalyco/blood) | Measure before tuning, compare with a recorded baseline, and only ever tighten the limit. In CI, run what a change can affect, and everything when in doubt. |
| [Trust](https://github.com/alabsystems/trust) | Separate what was proven from what was only checked. |
| [whizzler](https://github.com/WhizzleWhizzle/whizzler) | Recognize earlier work by its content, and redo it at the slightest doubt. |

Smaller ideas came from [newer languages and projects](skills/ultra-optimization/references/languages.md#later-additions).

The relay goes back to a developer's post on X about rewriting programs in Rust and Blood: a new session every time, only the code handed over, and somebody else to check that it still does the same.

## License

[MIT](LICENSE)
