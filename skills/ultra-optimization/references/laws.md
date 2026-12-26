# Laws: judging when there is more than one right answer

Use this when a candidate may give other bytes than the reference and still be right: images, sound, simulations, approximations, a GPU version of a CPU function, a set in any order. If the bytes can be the same, compare bytes. That is stricter, and needs nothing from this page.

## The settings

```toml
compare = false          # do not compare bytes with the reference; go by the laws alone

[[law]]
name = "the total stays the same"
cmd = ["./law-total", "{in}", "{out}"]

[[law]]
name = "error against the slow answer"
cmd = ["./law-error", "{ref}", "{out}"]
max = 0.01
```

- `{in}` is the input, `{out}` the answer to check, `{ref}` the reference's answer to the same input
- The program ends with 0 if the answer obeys the law and with 1 if not. Anything else counts as a fault in the law itself and stops the race
- With `max`, the last line of its output has to be a number. Larger than `max`, or not a number (NaN), and the candidate is out. The numbers of all candidates are printed side by side
- Exit codes still have to match. Every candidate, threads and caches included, still has to give the same answer every time
- Without `compare = false`, laws are checked on top of the bytes

## Finding laws

| Kind | Examples |
|---|---|
| Something is kept | the sum, the count, the average colour, the total energy, the set of items |
| Something never happens | more light goes out than came in, a value below 0, a gap at the seam of a tile |
| Two ways agree | the CPU and the GPU at many points, near and far views on average, a round trip (pack and unpack) |
| Changing the input changes the answer in a known way | twice the volume, twice the samples; a shifted image, a shifted result |
| A correction stays small | how much a step had to scale its result to make it fit. A large factor means that something before it is wrong |

One law is rarely enough: an empty picture keeps many of them. Take one that something is kept, one that compares with the slow answer, and one for the edges.

## Do not let the laws go soft

- Set `max` **before** you see the candidates' numbers, from what a person would notice or what the next step needs. If you feel like raising it to let a candidate pass, stop and ask
- An entry with `broken = true` is required. Take a likely mistake, not a wild one: rows shifted by one, the last block left out, one channel swapped
- If the judge says that a law "caught no broken entry", add a broken entry that this law should catch. If you cannot think of one, the law is not worth keeping
- Write the law from the rules, not from the candidate's code. The author of a candidate must not change a law
- Include sizes where the two ways differ most: near 0, very large, very flat, the switch from one method to the other
- A law that a tool cannot check in full stays as it is. Report the unchecked part instead of narrowing the law

## The error of an approximation

Keep the slow, exact version as the reference, enter the fast one, and print the worst error for each case with `max`. Report the table, not only "passed": the worst case, where it is, and the average. Many inputs in one case are cheaper than many cases.
