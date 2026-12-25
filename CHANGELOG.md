# Changelog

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
