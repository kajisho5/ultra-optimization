# Changelog

## 0.6.0

The judge can weigh.

- **Packing.** An entry with `pack` makes `{packed}`, and its `cmd` has to rebuild the answer from that file alone, without seeing the input. The size is compared, and packing and unpacking are timed separately.
- **Apps and builds.** `weigh` names files and folders whose size counts. For packed data, name the unpacker there, if it has to come along.
- **`goal = "size"`** makes the smallest correct entry the best one. `ultra sweep` then looks for the build settings that give the smallest result, and shows what each one does to the speed.

`race.toml` files from before work unchanged, unless a knob is called `packed`, which now has a meaning of its own. Lines written by `--log` have `sizes` when something was weighed.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.5.1

Three holes in the judge are closed. Each let a candidate pass that had not shown the right answer.

- **A reference that runs out of time.** With `--timeout`, a reference and a candidate that were both stopped counted as the same answer. Now the reference fails with "no answer from the reference", and candidates that made no mistake elsewhere are "not judged".
- **A file that was never written.** If `cmd` contains `{out}` and the run ends with 0, it has to write that file. An empty file is still an answer. Before, `ultra` quietly read standard output instead.
- **`--repeat 0`.** It skipped the check with different numbers of threads. It is now an error.

`race.toml` files work unchanged, with one exception: if a command names `{out}` but writes its answer to standard output, take `{out}` out of its `cmd`.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.5.0

- **Just paste this.** The README starts with two prompts that work without installing anything: one to make a program faster, one to make files, apps and data smaller.
- **Smaller.** The skill now also covers compression and size: leave out, arrange, pack, know the limit. The judge does not measure file sizes yet.
- **One page of ideas.** `references/ideas.md` holds 45 changes for speed, drawn from the library, and lists for size, for cheaper arithmetic and for shorter code. The agent writes its own best version first and reads the list afterwards.
- **A much shorter skill.** `SKILL.md` went from 16 to 7 KB. The steps in full are in `references/steps.md`.
- **Settings without an agent.** `ultra sweep` builds and races every value of every `[[knob]]` in `race.toml` by itself, and keeps what wins.
- **Three tested parts.** Finding close points, spreading work over all cores, and reading and writing numbers come as Rust files to connect, without `unsafe` or dependencies.
- **For when it is stuck.** `ultra next` measures the reference and hands out all 45 changes in rounds of six. The agent writes each, and the race decides.
- **A comparison that the skill did not win.** On four small programs, agents with the skill were 0.84 to 1.20 times as fast as agents without it, and used 2 to 42% more tokens. One run that did not follow the method is left out. See `bench/0.5.0`.
- **Four entries moved.** The ideas from zerolang, Koka, Halide and Futhark stood under "when to stop" in 0.4.0.

`race.toml` and `ci.toml` files from before work unchanged.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.4.0

- **The same work, twice.** `ultra count -- cargo test` lists the compilations that ran more than once, and what the repeats cost. It changes nothing in the project.
- **More than one right answer.** For images, approximations or a GPU version, `[[law]]` in `race.toml` says what every answer has to obey, such as "the error is at most 0.01". With `compare = false`, the laws decide instead of the bytes, and an entry that is broken on purpose is required.
- **Fewer stages first.** Before the agent makes a stage faster, it asks whether the stage can go, move or merge, and measures how much an improvement could bring at best.
- **Speedups that stay.** The agent leaves behind what the next one needs, with or without this skill: a test that fails when the speedup is lost, a comment, one line in the project's instructions for agents, and a pull request that also lists what was tried and dropped.
- **Other agents.** Codex CLI, Gemini CLI and opencode find the skill after `npx skills add`. The instructions now cover sandboxes without network and how each agent starts a fresh session.
- **The red card is stricter.** It needs a gain of at least 10 ms that is larger than the wobble of the reference, so luck no longer draws one.
- **29 new sources.** Twelve from Japanese mathematics, crafts and trade, such as the numbered tags of temple carpenters, and 17 on new languages and their tools, among them Goose, Bend 2, Una, Chelis, Vow, Truss, zerolang, Koka, Halide, Futhark and Unison.
- **Faster hashing.** The tool uses the SHA-256 instructions of the CPU where there are any, on x64 and ARM. On x64, hashing took between a quarter and a fifth of the time.

`race.toml` and `ci.toml` files from before work unchanged.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.3.0

- **No Rust needed.** The tool now comes ready-made for Linux, macOS and Windows, on x64 and ARM. `install.sh` downloads the right file, checks its SHA-256, and builds from source only if that does not work. GitHub signs where the files come from.
- **In English.** The skill, its guides, the messages of the tool, and the title and lesson of all 635 sources. The full texts of the sources are still in Japanese. `ultra lookup` finds words in both languages, and the agent answers you in yours.
- **The red card.** `ultra race race.toml --card` draws a picture when code is faster but wrong. It names no files and is not sent anywhere.
- **CI.** The workflow to copy downloads the tool instead of building it.

If a script of yours reads the messages of the tool, note that they have changed. The settings in `race.toml` and `ci.toml` and the exit codes have not.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.2.0

- **A relay, for when a session runs out of ideas.** A new session gets the code, the rules and the judge, and nothing else: no conversation, no notes, no comments. Somebody else checks its work, with inputs it has never seen.
- **Hidden inputs.** Before a winner is picked, the agent makes new inputs and checks again. Until now, a program that had memorized the answers to the inputs it knew could pass.
- **`unsafe` code.** How to build a candidate with AddressSanitizer and enter it in the same race.
- **Shorter waits in Rust.** Settings for trying things out that cut a rebuild from 24 seconds to 2, in a project with 70,000 lines.
- **CI.** The workflow to copy no longer repeats on main what already passed in the pull request. Pull requests can now use each other's passes, except those from forks.

To update, run `npx skills add kajisho5/ultra-optimization` again, or download `ultra-optimization.skill` below.

## 0.1.0

First release. An Agent Skill that makes code faster or lighter without changing a single answer.

- **The skill:** eight steps, from finding the slow part to the report. The agent keeps a slow, correct version, plants a mistake to test the check, and adds one change at a time.
- **`ultra race`:** the judge. It compares every answer byte for byte, then times the candidates in turns. It also catches caches that return old answers and threads that change the result.
- **`ultra ci`:** skips the checks that passed before, as long as nothing they read has changed.
- **`ultra lookup`:** searches 635 ideas from incident reports, papers, RFCs, puzzles and old laws of software.
- **Guides:** Rust, caches, threads, CI, and agents that build candidates in parallel.

### Install

```sh
npx skills add kajisho5/ultra-optimization
```

Or download `ultra-optimization.skill` below and add it where you manage your skills in Claude.

The tool is built on first use and needs Rust 1.89 or later. It has no dependencies. The skill, its library and the messages of its tool are in Japanese.
