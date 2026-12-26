# Keeping a speedup

The next agent has not seen this session. It sees code that looks odd, tidies it up, and the speed is gone; or it spends a day on an idea that already lost. So leave the knowledge where the next one, person or agent, will run into it, with this skill or without it.

## Four places, strongest first

| Place | What to leave | Works even if |
|---|---|---|
| 1. A test in the project | The reference and the comparison of answers. For the speed, a count (compilations, items visited, copies) or a ratio to the reference, never milliseconds | nobody reads anything |
| 2. A comment at the odd-looking line | One or two lines: why it is like this, and the test that guards it | only this file is opened |
| 3. The project's instructions for agents | One line per rule that a change elsewhere could break | the agent starts somewhere else |
| 4. The pull request, or the commit message | What changed, the numbers, what lost, what was not checked | someone asks "why?" a year later |

Start with 1. A sentence can be overlooked, a failing test cannot. Break the speedup on purpose once and see the test fail.

## The line for agents

Use the file the project already has (`AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, whatever its tools read). If one only points to another, write in the one it points to. With none, ask before you add one. Agents read this file every time, so every line costs: write the rule and where it is guarded, and leave the numbers and the story to the pull request.

```markdown
- Tests share one build of the main crate (`tests/shared.rs`). Do not build it per test; `shared_build_is_used_once` counts.
```

Take the line out again when the code it speaks of goes.

## The pull request

If the project is on GitHub or a similar service, put the speedup on a branch of its own, apart from features and tidying, so that it can be read, measured and taken back alone. The text:

```markdown
## What changed
One to three lines, and why the answers stay the same.

## Measured
| Case | Before | After |
The machine, the number of runs, and the command that measures it again.

## Tried and dropped
- What, and what it did to the time. If it was disqualified, on which input.

## Not checked
Other systems, sizes, damaged inputs.
```

- Follow the project's own template and rules for branches, checks and merging. Open the pull request if the person asked for one or the project always works that way. Otherwise get the branch and the text ready, and ask once.
- In a project that belongs to someone else, ask before you open anything.
- A pull request may be public. Leave out customers' names, inputs from real work, paths of the machine and anything secret.
- Once it is merged, measure once more on the main branch. Others may have changed the same place.

Without such a service, the same text goes into the commit message. Without Git, put it in a file beside the code, such as `docs/speed.md`.

## Before the next round

Read what the last one left: the lines for agents, `git log --grep` or the closed pull requests for the function's name, and `race.jsonl` if it was kept. Do not repeat an idea that lost, unless its reason is gone (another CPU, other data, a newer compiler). Then say what changed, and race it again.
