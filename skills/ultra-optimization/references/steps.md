# The steps in full

Read this for a whole project, for work that takes more than one session, or when something is unclear. For one small program, SKILL.md is enough.

## 1. Measure, then decide where to work

- Look for what an earlier session left (instructions for agents, pull requests, `race.jsonl`, `race.moves`), and do not repeat an idea that lost unless its reason is gone.
- Given a whole repository, time startup, the main jobs, the build, the tests and CI once each, and start with the biggest.
- If builds or tests are slow, count before you tune: `ultra count -- <the usual command>` lists compilations that ran more than once, and what the repeats cost.
- Use a profiler to find what share of the total time the function takes. A function that takes 20% makes the whole only 1.2 times as fast, even if you make it 10 times as fast.
- Set the target, the rival and the point to give up in numbers, before the first run (for example: as fast as the original C library, half the memory, at most 20 candidates). Race the rival together with the candidates.
- If the time goes into waiting (network, disk, locks), say that faster computing will not help, and choose improvements that wait for several things at once, batch, or avoid redoing work.

## 2. Write down the rules

Put them in a comment at the top of the reference. Every candidate has to follow them.

- **What must not change**: the same bytes for the same input, or how large an error is allowed? How does it end on damaged input?
- **What may change**: the order of work, the layout in memory, the algorithm, the rounding, and so on.
- **More than one right answer** (images, approximations): list what every right answer has to obey, such as "the total stays the same" or "the error is at most 0.01". The judge checks these as laws. Read [references/laws.md](laws.md) first.
- **The loophole**: think of one absurd answer that a lazy implementation could return while still following the rules. If you find one, tighten the rules, and enter that lazy implementation with `broken = true`.

Before you loosen a rule to let a candidate pass, ask the person.

## 3. Prepare the reference

- If the current code is plain and correct, a copy of it is the reference. If it is complicated, write a slow one that just follows the specification from top to bottom. Never speed up the reference.
- Get one right answer **from a different origin** than the reference (the output of the original tool, an example in the standard, an implementation in another language). If the reference and a candidate share the same wrong belief, the reference alone will not show it.
- Check what that right answer really is. The same name can hide something else (for example, Python's `zlib` is zlib-ng on some systems, and its output has different bytes).

## 4. Prepare the judge, and test whether it is too lenient

Write `race.toml` (more: `ultra race --help`; do not read the source of the tool):

```toml
rounds = 7

[[entry]]                # first: the reference
name = "reference"
cmd = ["./reference", "{in}", "{out}"]

[[entry]]
name = "v1"
cmd = ["./v1", "{in}", "{out}"]

[[entry]]
name = "broken"
cmd = ["./broken", "{in}", "{out}"]
broken = true

[[case]]
name = "empty"
in = "cases/empty"
time = false             # answers only; leave it out for the large inputs
```

Include these cases:

- empty, one item, two items, and both sides of every internal boundary (buffer size −1, exact, +1)
- all values equal, random data with a fixed seed, damaged input
- two or more large inputs that are close to the real ones but differ in character. Only these are timed
- at least one **implementation broken on purpose** (`broken = true`), with a likely mistake such as a boundary off by one. If the judge misses it, add cases before you add candidates

If a candidate can use a varying number of threads, put `{threads}` in its `cmd`. The judge runs it many times with different numbers, and a single answer that changes disqualifies it.

```bash
# build the reference and the broken one, then:
ultra race race.toml --check               # answers only
ultra race race.toml --log race.jsonl      # answers, then speed, with a line for the record
```

## 5. First remove work that need not be done

If the same input keeps coming back (CI, builds, repeated analysis), try a cache as a candidate first. If nothing changed, return the earlier answer; if a part changed, redo only that part; otherwise compute everything as usual.

Read [references/cache.md](cache.md) before you build one. Break any of these four rules and it will sometimes return an old answer.

- Make the key from content (the input, the arguments, the settings that change the answer, the program itself). Do not go by modification time and size.
- Store a hash with every answer, and check it on every read.
- If some of the key's ingredients cannot be read, if a hash does not match, or if you cannot list all the ingredients, compute as usual. Never let the job fail because of the cache.
- Do not store answers that failed, were cut short or timed out.

Put `{cache}` in a candidate's `cmd`, and the judge tries old answers and damaged stored data by itself. Always include one that goes by modification time, with `broken = true`.

If CI, tests or lint are slow, use `ultra ci` instead of building your own cache. It skips a check that passed before until a file it depends on changes, and runs only what failed or changed. Read [references/ci.md](ci.md) before you add it.

## 6. Race one change at a time

1. **Your own best version first.** Write the fastest version you can think of, enter it, and race it. If it wins, it is the base for the rest.
2. **The settings, without an agent.** List the build settings (LTO, codegen units, optimization level, PGO through a script) and the numbers in the program (buffer and chunk sizes, thresholds, threads) as `[[knob]]`, and run `ultra sweep race.toml`. It builds and races every value by itself, so it costs no tokens. `ultra sweep --help` shows the format.
3. **What you have not thought of.** Read [ideas.md](ideas.md), pick the three that fit the code best and that you have not tried, and race each by itself on top of the best. Go on while they win.
4. **A part instead of new code**, if one fits (Rust only, standard library, no `unsafe`): `parts/near.rs` finds close points, `parts/threads.rs` spreads work over all cores, `parts/numbers.rs` reads and writes numbers. The first lines show how to use them. Before you write threads yourself, read [parallel.md](parallel.md).
5. **Stuck, and the target is still far away?** `ultra next race.toml` measures the reference, asks for some facts, and hands out all changes in rounds of six, each in a folder of its own. `ultra next --help` shows what race.toml needs for it. Expect many tokens. In our comparison, agents that started this way ended slower than agents that started with an idea of their own, so it comes last.

What to do with a verdict:

- Disqualified: drop it or fix it. Do not take it, however fast it is.
- No difference, or slower: drop it. Try it once more if something else wins later, because the code around it has changed then.
- Slower in one case: if the size decides, keep both and switch at a threshold you measured. Otherwise go back to the rules, decide which case matters more, and write that in the report.
- Before you name a winner: add it to `race.toml` as an entry, make new inputs with seeds you have not used, and run `--check` again. An implementation that has just memorized the answers to the inputs it knows passes the same inputs however often you run them.

When you have a winner, take out each change you kept, one at a time, and if that makes no difference, delete it to keep the code short.

**Agents in parallel** pay only for large programs: calling one can cost more than writing a round yourself. Folders and timing have to be kept apart. Read [references/agents.md](agents.md) first.

Faced with a conflict such as "faster means less accurate", ask whether you can have both by separating situations, before you look for a compromise.

Put the last tidy-up (renaming, comments, removed leftovers) through the same race as every other change.

`ultra lookup word word` searches all 664 sources behind the ideas. `ultra lookup --full <number>` shows one in full (in Japanese).

**If that brings nothing either, switch to a relay**: hand over to a fresh session with only the rules, the reference, the judge and the current best with its comments removed. Someone else decides whether it passed, with inputs the runner has not seen. Read [references/relay.md](relay.md) first.

If you cannot start one, write one candidate from the rules alone, without looking at the current best, and move only the parts that win into the best. If that changes nothing, stop.

## 7. Lock it in

The next agent has not seen this session and will tidy your fast code away. Read [references/keep.md](keep.md) and leave the knowledge in the project: a test that fails when the speedup is lost, a comment at the odd-looking line, one line in the project's instructions for agents, and, on GitHub, a pull request that also lists what lost.

- Keep the reference on the test side, and add a test to the project that compares the answers, random inputs with a fixed seed included.
- For small functions with a clearly bounded input, check every input with a proof tool (Kani for Rust). If it does not finish within a minute, use tests instead.
- Give a cache an off switch (such as `--no-cache`), and run the tests regularly with it off. For `ultra ci`, that is `--all`.
- If you removed a bounds check or used `unsafe`, keep a build that has every check, and compare the answers of both. Remove a check only where being wrong gives a wrong value, never a bad memory access.
- Guard a fix of slow growth with a count (items visited, copies made) instead of a time. A busy machine cannot blur it.
- To watch speed in CI, limit the ratio to the reference or a rival on the same machine, not milliseconds. Only ever lower the limit.
- For every OS and CPU you support, check that the fast path is really the one that runs. Fast on x86 but still slow on ARM Macs is a common result.

## 8. Report

- The winner against the reference (per case, on one thread and on all cores), against the rival, memory, and the machine (say so if it was busy or virtual)
- The changes that helped, the ones that were dropped, and the ones that did not apply or were not tried
- What was checked, and what was not (other OSes and CPUs, sizes, damaged inputs). Use different words for "proven for every input", "tried on these inputs" and "only read"
- The whole program as well as the part you changed. A function that is twice as fast often moves the whole by a few percent
- What you could not solve: the rules, the inputs you tried and the best result so far, so that the next one can start there

Write "N times as fast" only for equal conditions. If one side used one thread and the other all cores, the ratio does not show a difference in language or code.

If the judge disqualified a fast candidate, `ultra race race.toml --card` draws `red-card.png`, a picture that says how much faster the wrong code was. It holds no names and no data, and it goes nowhere by itself. Offer it when the person might like to show it.
