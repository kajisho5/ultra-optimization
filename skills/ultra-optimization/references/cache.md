# Building a cache

## Where it fits, and where it does not

- It fits when the same input always gives the same answer, the computing is heavy, and the same input keeps coming back
- It does not fit work that runs only once, or light work where making the key takes longer than the work
- Never cache work whose answer depends on the time, on chance, on the network or on the state of another process, or whose ingredients you cannot list in full

## The key

Hash these in order, with a cryptographic 256-bit hash such as SHA-256, not shortened.

1. The name and version of the cache (for example `myapp-cache/1`). Raise the number when the storage format or the meaning changes
2. The content of the executable itself. When the program is fixed, old answers stop being used without further work
3. The arguments, and the environment variables and settings that change the answer. Treat "not set" and "empty" as different
4. The content of the input. Path, size and modification time are not ingredients (an overwrite that keeps the time would be missed)
5. The versions of external tools and libraries in use. If paths or names appear in the answer, include those too. Two folders with the same content are a common trap: the answer of one still points at the other

Write the length of each item before its content. Without that, `ab`+`c` and `a`+`bc` give the same key.

Make it possible to log the list of ingredients, so that you can find out why an entry was not used.

## Writing and reading

- Write to a temporary file and rename it at the end. Nobody may read a half-written state
- Put a hash of the content before the content, and check it on every read. If it does not match, throw the entry away and compute
- If the write lock is taken, do not wait; give up storing. The answer is already there, so nothing is lost
- Do not store failures, partial results or timeouts. If a key that passed before now fails, delete the old pass too
- Limit the size and delete the oldest first. A deleted entry may only cost time, never change an answer
- Provide an off switch (`--no-cache`). Run with it off in CI at least once a day. That is how you find an ingredient missing from the key
- Do not keep the cache where strangers can write. The hash finds damage, not tampering. That includes the program or agent whose work is being checked: if it can write the record, it can write "passed"

## Redoing only a part

Like a carpenter who replaces the rotten foot of a pillar and keeps the rest, choose the joint first: split the work into small units and give each its own key. The key of a later unit contains the **hash of the answer** of the unit before it. If an earlier unit is redone but gives the same answer, the later ones need not run.

Test that redoing a part gives the same bytes as redoing everything: put `{cache}` into the candidate's `cmd`, and the judge changes the input and compares. Add inputs to the judge's cases that change only the item just before or just after a unit boundary.

For CI and tests, see [ci.md](ci.md). The bundled `ultra ci` takes care of all these rules.

## What the judge tries

For a candidate that uses `{cache}`, `ultra race` tries the following by itself.

| What it tries | The mistake it finds |
|---|---|
| The same input a second time | Mixed-up storing and reading |
| Input with one bit changed at the start, middle or end, with the same size and modification time | Going by modification time, or looking at only part of the content |
| Stored data cut in half | Trusting half-written data |
| Stored data with one bit damaged | Not checking the hash |

It cannot try these, so check them yourself: does it return old answers after the program was changed, does the answer change when you change each argument and environment variable in turn, and does anything break when two run at the same time?

## Measured (25 December 2026, virtual machine with 2 threads of an Intel Xeon at 2.1 GHz)

| Work | No cache | First time | Second time |
|---|---|---|---|
| Find black frames in a 20-second 1080p video (own engine) | 2,355 ms | 2,411 ms | 62 ms (about 38×) |
