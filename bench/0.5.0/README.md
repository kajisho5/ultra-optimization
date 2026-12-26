# Does it help? Three tasks, three ways

Written and committed before the first run.

**Question.** Does an agent get further when the tool decides what to try next (0.5.0) than when it picks ideas itself (0.4.0), or without the skill?

| Way | |
|---|---|
| A | no skill |
| B | ultra-optimization 0.4.0 |
| C | ultra-optimization 0.5.0 |

**Tasks.** `log`, `near` and `blur`: small Rust programs that are correct and slow in several ways. `make.rs` makes the inputs.

**Runs.** Each task once per way, nine runs in all, with the same small model (Claude Haiku), a new session for each, and the same prompt except for the lines about the skill (`prompts.md`). Limit: 60 commands. What is there at the end counts.

**Judging.** By `ultra race`, on inputs the agent has not seen: seeds 1001 and 1002 at full size (`log` 300000, `near` 20000, `blur` 700) for the time, and small and damaged ones for the answers. A result with one wrong answer counts as 1.00x and as an error. The number is the geometric mean over both large inputs, against the original program, both built with `rustc -O` unless the agent left other settings in `build.sh`.

**Decision, fixed now.**

- C beats B by 3% or more in all three tasks: the claim "better than picking" may be made for these tasks.
- C loses to B by 3% or more in all three: the order goes back to being a suggestion.
- Mixed: two more runs of B and C for each task where C lost. The median decides.
- More than one error in C: no release before the cause is found.

One run per cell cannot tell skill from luck. Whatever comes out is published here with the number of runs, lost or won. Times come from one virtual machine with two cores.

## Changed after the first three runs, before the others

The first run of C on `near` was the fastest of the three (151x, against 112x for A and 95x for B), but it had not followed the skill: it never called `ultra sweep` or `ultra next`, and picked its changes itself. So it says nothing about the question, and it does not count as C.

Text alone did not keep the agent from choosing. The tool was changed: `ultra next` first asks for 18 facts and rules out in one go what cannot apply, `ultra race` names the next change every time, and the skill states the order of work at the top. All runs of C are made with that version. A run of C without a `race.moves` file is void and repeated once. If that one has none either, the result is "the skill is not followed", and there is no release before that is solved.

## Results so far (stopped on 26 December 2026, after `near`)

Four agent runs, about 711,000 tokens together. `near`, inputs the agents had not seen, times the original (big1001 / big1002). All answers were right in all 13 cases.

| Way | Speed | Tokens | |
|---|--:|--:|---|
| A, no skill | 128x / 130x | 173,000 | uses both cores |
| B, 0.4.0 | 117x / 115x | 172,000 | |
| C, 0.5.0 | 114x / 105x | 176,000 | 2 changes raced, 17 ruled out, 24 never looked at |
| void: C with the first text, method not followed | 189x / 182x | 190,000 | uses both cores |

One run per way, on a machine whose original time varied by up to a third. **On this task, there is no sign that the skill helps**, neither 0.4.0 nor 0.5.0.

What went wrong with C, beyond the speed:

- The agent wrote its fast version first and booked it under the first change it was handed, "a well-known fast library". The tool cannot tell whether a candidate is the change it asked for.
- It answered the facts about its own fast version instead of the original. "Does a run take longer than 1 ms?" got "no, about 7 ms", which ruled out threads, the very thing that made A faster.
- It stopped with 24 changes left, although the text says not to.

So telling an agent not to choose does not work, and neither does a tool it can walk around. The six other runs were not made, because they would have measured the same thing again.

The task is also a poor one for this question: a single idea (compare only neighbouring cells) brings nearly all of the gain, and every agent found it.

**Settings, without an agent** (`ultra sweep`, no tokens; opt-level, target-cpu, codegen-units and panic, starting from opt-level 2):

| Task | Result |
|---|---|
| `log` | nothing clearly faster |
| `near` | nothing clearly faster. `panic=abort` was caught: the exit code changes |
| `blur` | 2.10x, with opt-level 3 instead of 2 |

`rustc -O` already means opt-level 3, so this is a gain over level 2 only. Over the original build, the settings brought nothing in any of the three tasks.

## One agent per change (trial, 26 December 2026)

A fresh agent got the code of `near`, one change, and no list. The tool chose the change and judged the result. The facts were answered by the main session, about the original. Three changes, in the tool's order:

| Change | What came back | Tokens |
|---|---|--:|
| a well-known fast library | not applicable: only the standard library is allowed | 123,738 |
| allocate once and reuse | only that change; no clear difference in speed | 127,731 |
| borrow instead of copying | a neighbouring change instead (no temporary string), and the agent said so; no difference in speed | 126,664 |

No agent chose for itself: each named the faster ideas it saw (a grid, no square root) and left them alone. But an agent costs about 125,000 tokens here even with a single tool call, so nearly all of it is what an agent loads before it starts. The 28 changes left would take about 3.5 million tokens on this one task. That is too much for a method meant to save tokens.

The order was wrong too. On `near`, "compare only what can match", which brings nearly all of the gain, came 27th of the 31 changes left after the facts. The estimate divides by the work a change takes, so small and easy changes went first.

## The second design, and its plan (fixed before the first run)

The tool now measures what it can, puts changes that cut the amount of work first, hands out six at a time, and adds three tested parts. `near` was used to find all of this out, so it no longer counts.

- Tasks: `log` and `blur`. No agent has seen them yet. But the maker of the skill has, and a test in `next.rs` makes sure that the changes expected to matter for them are in the first round. They are a check of the method, not of unknown programs.
- Ways: A (no skill) and D (this version), once each. Four runs, same model and prompts as before (`prompts.md`, D like C).
- Judged on inputs the agents have not seen (seeds 1001 and 1002) and on damaged ones, timed together. Speed is the geometric mean over the two large inputs. A difference counts above 3%.
- A task is passed if every answer is right, D is not slower than A, and D uses at most 1.5 times the tokens of A.
- Both passed: release. One: say for which kind it helps, and ask before releasing. None: ask whether only `sweep` and the parts stay.
- The results are published either way.

### After `log`, before `blur`

`log`, times the original (big1001 / big1002), all answers right: A 33.6x / 34.6x with 128,169 tokens, D 37.9x / 43.8x with 181,833 (1.42 times as many). By the numbers this is a pass. **By the method it is not**: the agent wrote a race.toml whose reference ran `{dir}/ref/main` while the build made `{dir}/main`, so the whole first round raced copies of the original and nothing was faster. The tool did not notice. The agent did, dropped the rounds, and used ideas of its own.

Changed because of this: before the first round, `ultra next` builds a copy of the source in an empty folder and refuses if the program that `cmd` runs is not there afterwards. `blur` runs with that. `log` is not run again.

### `blur`, and the verdict

`blur`, times the original (big1001 / big1002), all answers right: A 25.3x / 26.1x with 150,698 tokens, D 21.6x / 21.4x with 179,235 (1.19 times as many). **Not passed: D is about 16% slower.** One run each, and at 3 to 4 ms a good part is startup.

By the method it worked for the first time. The agent went through all four rounds until the tool said done, and raced nothing of its own. Three changes were kept (one pass, loop order, flat arrays).

What A found and D did not:

- Two threads. D raced them in the first round, where they were slower (0.73x), and the tool does not bring back what was slower, even after everything around it has changed.
- Multiplying instead of dividing. That is not among the 44 changes.

And 17 of the 22 changes handed out were answered with a none.txt, some of them with a guess ("expected to be small") instead of something seen. The tool only checks that there is a reason.

| Task | Speed, D against A | Tokens, D against A | Passed |
|---|--:|--:|---|
| `log` | 1.20x | 1.42x | by the numbers, not by the method |
| `blur` | 0.84x | 1.19x | no |

One of two: by the plan, no release without asking.

## The third plan (fixed before the task was known)

Three things are changed after `blur`: what was slower gets another try once something else has won, "cheaper operations for the same result" is a change of its own, and a none.txt has to copy the line of code that shows it, without guesses about the gain.

One new task, once without the skill (A) and once with it (E). Same model, prompts and limits. So that the maker does not pick a task that suits the skill, the first hexadecimal digit of the hash of the commit that adds this text, modulo 6, picks it:

0. `words`: the 100 most frequent words of a text with their counts, sorted by count, then by word
1. `matrix`: the product of two square matrices of whole numbers from a text file, modulo 1,000,003
2. `lines`: the length of the longest common subsequence of the lines of the two halves of a file
3. `life`: 100 steps of the game of life on a grid whose edges are connected
4. `primes`: for each number in a file, its smallest prime factor, and the count of different ones at the end
5. `route`: the cheapest way from the top left to the bottom right of a grid of costs, with the path

The original is written from this one line, plainly, before the skill is touched again. If a tool bug is found after this commit, it is written down here.

Passed if every answer is right on inputs the agents have not seen, E is not more than 3% slower than A, and E uses at most 1.5 times the tokens. Passed: release. Not passed: only `sweep` and the parts are left to talk about.

### `life`, and the verdict

Drawn: 3, `life`. (With a side of 1, the original counts differently from its own first comment. Both agents got the same program, and both kept what it does.)

Times the original (big1001 / big1002), all answers right in 22 cases: A 66.4x / 54.3x with 148,758 tokens, E 61.8x / 51.9x with 181,178 (1.22 times as many). **Not passed: E is about 6% slower**, more than the 3% allowed.

**The method was not followed again.** The agent wrote its own fast version first, with the same idea as A (64 cells in one word). `ultra next` then refused its race.toml, because the reference ran `{dir}/ref/main`, which the build did not make. Instead of correcting that line, the agent left `ultra next` out.

## All runs together

Speed against the run without the skill on the same task. One run each, so differences of a few percent mean nothing, and larger ones not much.

| Run | What the agent did | Speed | Tokens |
|---|---|--:|--:|
| `near`, void | own idea first, then the race | 1.44x | 1.10x |
| `log`, D | own idea in the end | 1.20x | 1.42x |
| `life`, E | own idea first | 0.94x | 1.22x |
| `near`, C | changes from the tool, stopped early | 0.85x | 1.02x |
| `blur`, D | changes from the tool, to the end | 0.84x | 1.19x |

- There is no proof that the skill makes a program faster than an agent makes it without the skill. It costs 2% to 42% more tokens.
- The idea behind 0.5.0, that an agent does better when the tool chooses, is not supported. Both runs that took their changes from the tool ended slower. The three with an idea of their own did not do worse than 6% below.
- Every answer was right in every run, without the skill too. On programs this small, the judge found nothing that the agents had not found themselves.
- Not tested: large programs, long sessions, other models, a person's own code.

## What was released

By the plan, `sweep` and the parts were left. 0.5.0 contains them, and turns the order around: the agent's own version first, then the settings, then one page of ideas to fill the gaps, and `ultra next` only when stuck. The runs above suggest that order, but no run has tested it. The prompts at the top of the README are not measured either.
