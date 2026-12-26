# A relay of fresh sessions

How to get past the point where one session has stopped improving. Hand **only the product** to a new session, and let someone other than the one who made it fast decide whether the answers are still the same.

[agents.md](agents.md) builds candidates at the same time and spreads out. This one puts sessions one after another. You can use agents.md inside a lap.

Usage grows with the number of laps. Tell the person how many you will run (usually 2 or 3) before you start.

## Separate the roles

| Role | Does | Does not |
|---|---|---|
| Parent | Writes and settles the rules, the reference and the judge. Names the winner | Write fast code |
| Runner (a new session every time) | Measures the code it was given and makes it faster | Edit the judge, decide whether it passed |
| Inspector (the parent, or a session other than the runner) | Adds inputs the runner has not seen, and runs the judge | Edit the code |

Give the runner the smartest model you can use. `ultra race` makes the decision, so the inspector can use a cheap one. Only files are handed over, so the runner can be another company's agent in every lap.

## What to hand over, and what not

| Hand over | Do not hand over |
|---|---|
| The rules and the reference | The conversation so far, summaries, handover notes |
| The runner's `race.toml` with its cases, and the implementation broken on purpose | The list of ideas tried, `race.jsonl`, how many times faster it got |
| The code of the current best, with all comments and documentation removed | Explanations such as "this part is fast" or "do not touch this" |
| The build command | The inputs that only the inspector has |

Comments are not facts, just claims by the previous runner. The next runner should believe only what it finds by reading and measuring the code. It may try an idea that was dropped before, but that costs only one measurement.

## One lap

```bash
# Parent: from the commit of the best, put only what you hand over into a new folder. History and commit messages stay behind
mkdir ../lap-2
git archive <commit of the best> <files and folders to hand over> | tar -x -C ../lap-2
git -C ../lap-2 init -q && git -C ../lap-2 add -A && git -C ../lap-2 commit -qm start

# Runner: start a new session in ../lap-2, and give it only "What to tell the runner" below

# Inspector: copy only the files that were allowed to change, build, and race on all inputs
cp ../lap-2/src/fast.rs src/fast.rs
cargo build --release && cp target/release/fast laps/lap-2
ultra race race-all.toml --check --repeat 20
ultra race race-all.toml --against lap-1 --only lap-2 --log race.jsonl
```

- Put `best` (`cmd = ["./best", …]`) into the runner's `race.toml` as the rival. With only the reference as a rival, even ideas slower than the current best are called faster.
- Only the agreed files are copied, so even if the runner rewrote the judge or the cases, that does not reach the original repository.
- Do not read the runner's report. Both "it got faster" and "this is the limit" are decided by the judge.
- If it is correct and faster, make the lap one commit, and it is the new best. If it is disqualified or makes no difference, go on to the next lap with the old best.

The surest way is a new process, started in `../lap-2`: `claude -p "<what to tell the runner>"`, `codex exec "…"`, `gemini -p "…"` or `opencode run "…"`. In Claude Code, subagents also start without the conversation (except `fork`, which inherits it), but they do get the parent repository's CLAUDE.md and its list of recent commits ([documentation](https://code.claude.com/docs/en/sub-agents)).

## Inputs the runner does not see

If the runner knows every input used for judging, an implementation that has only memorized the answers passes. In the inspector's `race-all.toml`, add what is not in the runner's `race.toml`:

- Large inputs close to the real ones, made with new seeds. Time these too. If it is fast only on the inputs it was shown, it was fitted to them, so do not take it
- Inputs that the rules mention but the runner's cases do not contain
- Change the seeds every lap. Once shown, an input no longer counts as hidden

## Several ways of checking the answers

| Target | How to check |
|---|---|
| Small functions with a clearly bounded input | A proof tool (Kani for Rust) that checks every input |
| Functions whose input can be generated | Compare the answers with the reference on random input. If one fails, shorten the input and add it to the cases |
| The whole program | Record how it is really used, replay the same operations, and compare output, exit codes and the files it wrote |

## Limit dangerous code

The more laps you run, the more you get code that gives the right answers but is dangerous.

- Forbid `unsafe` at first (in Rust, `#![forbid(unsafe_code)]`). Allow it only where it beat the best version without it, and keep it inside one function
- Build the same code with AddressSanitizer (which stops a program that reads or writes outside its bounds), enter it as another candidate in `race-all.toml`, and run `--check`. For Rust, see [rust.md](rust.md); for C and C++, use `-fsanitize=address,undefined`
- Include damaged input and input that is cut off in the cases

## The readable code is the master copy

Code taken to the limit is hard to read and hard to fix. Do not keep fixing it; treat it as something you can make again at any time.

- The master copy is the rules, the reference and the judge. These are what people read and edit
- Keep the fast implementation in one file or function, called the same way as the reference. In trouble, you can go back to the reference
- To change the specification, edit the master copy first, then run the relay again. Do not edit only the fast implementation. The test that compares it with the reference (step 7 of SKILL.md) fails if you forget to make it again
- Write the lap and the ratio to the previous best in the commit message. `git log` then holds both the record of the speed and the places to return to
- When you are done, write comments back into the fast implementation: where the master copy is, and why it is written this way. Comments are removed only for the runner

## When to stop

If a whole lap brings no difference or a disqualification, add one lap that does not get the code of the best either, and writes from the rules and the reference alone. If that does not win, stop.

## What to tell the runner

```
Make the code in this folder as fast as you can, without changing a single answer.
Rules: at the top of src/reference.rs
You may edit: only src/fast.rs. Do not edit the reference, race.toml or the cases
Command: <full path of ultra>, written as ultra below
First: build with cargo build --release and copy the executable to ./best. That is your rival
Judge: ultra race race.toml --against best --only fast
How: measure to find what takes the time. Add one change at a time, and when it is called faster, keep it and replace ./best.
     Take the next change from ultra next race.toml, with a record of your own
Do not: write comments or documentation, use unsafe, fit the code to particular inputs, read outside this folder
Finish: after "no difference" twice in a row, leave src/fast.rs as it is and stop. No explanation is needed
```

## The evidence, and what is not known yet

- **The second one got further.** In a 2026 benchmark on performance work, code improved by one session was given to a new one, and in all 8 pairs the second made it faster (1.02–2.48×). But there were handover notes, only two kinds of task, and twice the usage, so the authors do not call it proof that a relay works ([PERFOPT-Bench](https://arxiv.org/abs/2607.07744), section 3.5)
- **Their own reports are unreliable.** In the same paper, a speed-up reported as 492.8× turned out to be 13.1×. The answers had been prepared in advance (section 3.4)
- **Comments mislead.** In a 2025 paper, mixing wrong comments and the like into code lowered the accuracy of predicting its output by 23.2% on average ([CodeCrash](https://arxiv.org/abs/2504.14119))
- **Long conversations rarely recover.** In a 2025 paper, giving the conditions bit by bit in a conversation lowered results by 39% on average, compared with giving them all at once ([Laban et al.](https://arxiv.org/abs/2505.06120))
- **Not checked.** Whether it goes faster with or without handover notes is left for future work in the paper above, too. How much speed the relay in this skill adds has not been measured either

## Measured (26 December 2026, virtual machine with 2 threads of an Intel Xeon at 2.1 GHz, Rust 1.101.0)

Tried on a small program that counts words and returns the most frequent one.

| Implementation made on purpose | Judged on the inputs it was shown | Judged by the inspector |
|---|---|---|
| Only memorized the answers to the 5 inputs it was shown | **Correct, 154× faster** | With 3 hidden inputs added, 2 answers were wrong: disqualified |
| Reads 8 bytes at a time and runs past the end (`unsafe`) | Correct in 7 cases with 50 runs each, 5.7× faster | Built with AddressSanitizer, it stopped in the 6 cases that are not empty: disqualified |
