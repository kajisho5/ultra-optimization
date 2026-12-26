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
