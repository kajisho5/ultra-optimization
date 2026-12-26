# Agents that compete in parallel

What gets faster is building the ideas. Measuring means waiting in line, so more agents stop helping at about "1 + time to build ÷ time to measure" of them (6, if building takes 10 minutes and measuring 2). Usage grows with their number, so tell the person how many you will start before you do.

## What the parent finishes before splitting up

The rules, the reference, `race.toml` and the implementation broken on purpose. Make sure that the judge catches the broken one, and commit. Split up before this is settled, and everyone has to start over.

Then list the ideas to try, and give each agent one of those that **touch different functions**. If you want rival ideas for the same function to compete, decide first that only the one that wins is taken.

## Preventing collisions

| What collides | How to prevent it |
|---|---|
| Edits to files | A separate folder (git worktree) and branch for each agent |
| Build output | Separate, because the folders are. Do not share it with `CARGO_TARGET_DIR` or the like |
| Timing | `ultra race` times only one race at a time on a machine. Comparing answers goes on at the same time |
| Builds and tests during timing | Run them as `ultra busy -- cargo build --release`. That waits while something is being timed, and makes the timing wait while it runs |
| The judge, the reference and the tests | Only the parent edits them |
| Ports, databases, temporary files with a fixed name | Give each agent its own numbers and names |

```bash
git worktree add ../work-v3 -b ultra/v3 <commit of the current best>
```

With Claude Code's Agent, `isolation: worktree` separates them too. But it starts from the default branch, not from where the parent is ([documentation](https://code.claude.com/docs/en/sub-agents)). Have the agent run `git switch -c ultra/v3 <commit of the current best>` first.

Other agents: open one session per folder, for example with `codex exec`, `gemini -p` or `opencode run` started inside it. The folders and branches above work the same.

Waiting in line works among agents that share the temporary folder (`TMPDIR`) on the same machine. Do not compare numbers measured in another container or on another machine.

## What to tell each agent

```
Work in: ../work-v3 (only read the other folders)
Start from: <commit of the current best>. The branch is ultra/v3
Try exactly one change: <which function, and what to change in it>
Do not touch: the reference, race.toml, the implementation broken on purpose, the tests
Command: <full path of ultra>, written as ultra below
Build: ultra busy -- <build command>
Check: fix it until ultra race race.toml --check passes, then measure with --against <best> --only v3
Finish: commit, and report what you changed, the numbers, and what did not work.
        If you feel like loosening a rule, do not; report why instead
```

## Only the parent merges

1. Wait until everyone is done. Numbers from along the way are only a hint, because they may overlap with work that did not go through `ultra busy`
2. Put all candidates into one `race.toml` (`cmd = ["../work-v3/target/release/app", …]`), add inputs the agents have not seen, and measure again in a single `ultra race` ([relay.md](relay.md) tells you how to add them)
3. Take in the fastest. It is the new best
4. Put the other winners on top of the new best one at a time (`git cherry-pick`) and measure. Changes that were fast on their own can make no difference together. If so, drop them
5. Remove the folders and branches you no longer need (`git worktree remove`, `git branch -d`)

Do not take reports at their word. Both "it got faster" and "it did not help" are decided by the parent's measurement.

## Measured (26 December 2026, virtual machine with 2 threads of an Intel Xeon at 2.1 GHz)

The same race was started twice at once. Candidate v1 uses 2 threads, and is 1.79 times as fast when measured alone.

| | First race | Second race |
|---|---|---|
| Waiting in line | 1.79×, faster | 1.80×, faster |
| Not waiting | 0.98×, **no difference** | 0.99×, **no difference** |

Just by overlapping, a good idea is judged useless and thrown away.
