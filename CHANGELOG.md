# Changelog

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
