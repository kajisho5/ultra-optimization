# Ideas

What to try after your own best version. One change at a time, on top of the best so far, and the race decides. The numbers are for `ultra lookup --full`.

## Faster

### Less work

- **Use a well-known fast library.** Replace the hot part with the fastest established library for this job, and race it. *Not if:* there is no such library, or it may not be used here.
- **Read and write in large pieces.** Gather many small reads, writes, queries or requests into few large ones (64 KB or more, or one query for many rows). *Not if:* the hot path does no input or output, or already does it in large pieces. (classics/27)
- **Look it up instead of searching for it.** Replace a search through a list inside a loop with a hash map, a sorted array or a direct index. *Not if:* no loop searches a collection. (classics/4)
- **Remove what never reaches the output.** Follow each output back. Delete stages, fields, conversions and sorts that no output needs, and put off what is only sometimes needed. *Not if:* every stage is needed for every output. (modern/2/19)
- **Reduce the number of items first.** Move filters, limits and the join that drops most to the front, so that the later stages see fewer items. *Not if:* there is one stage, or the first one already drops most. (classics/61)
- **Stop as soon as the result is certain.** Leave the loop once nothing can change the answer, test the likely case first, and reject the impossible before the expensive part. *Not if:* every item has to be seen in full. (classics/73)
- **Turn nested loops into one pass.** Use a sliding window, two pointers, a stack of candidates or a sweep over sorted events, so that each item is visited a fixed number of times. *Not if:* time grows in step with the input. (classics/338)
- **Keep results that come back.** Store the result of a pure step by its input for the length of the run. *Not if:* inputs of the expensive step hardly ever repeat. (classics/63)
- **Keep results between runs.** Store results on disk under a hash of everything that can change them. Read references/cache.md first. *Not if:* the same input hardly ever comes again. (modern/2/43)
- **Redo only what changed.** Split the work into parts, compare their hashes, and compute only the parts that differ. *Not if:* runs share no parts, or one change reaches everything. (classics/95-2)
- **Cheap test first, expensive test after.** Put a test in front that never rejects a right one (a length, a hash, a first byte, a bounding box), and confirm only what passes. *Not if:* there is no expensive test, or nearly everything passes. (classics/137)
- **Compute once ahead, answer at once.** Prepare running totals, an index or the result of a long search before the loop, or at build time, and check cheaply when you use it. *Not if:* nothing is asked twice of the same data. (classics/335)
- **Do equal items once.** Group equal items, do the work for one, and hand out the result. *Not if:* items are nearly all different. (classics/78)
- **Do not sort more than needed.** Take the smallest, the largest or the middle with selection or a heap of k instead of a full sort. *Not if:* nothing on the hot path is sorted, or the whole order is used. (classics/20)
- **Sort without comparing, or less.** For numbers and short keys, use radix or counting sort. Sort keys with indices instead of whole records. *Not if:* sorting takes no visible share. (classics/30-1)
- **Do not look at every byte.** Search with memchr, Boyer-Moore or an automaton for many patterns, and never go back over matched text. *Not if:* the hot path searches no text or bytes. (classics/136)
- **Wait for everything at the same time.** Start independent requests, reads or processes together, and prepare before the point where others wait. *Not if:* the program does not wait: CPU time equals elapsed time. (classics/160)
- **Compare only what can match.** Sort or grid the items, so that only neighbours are compared, and show why the rest cannot match. There is a tested Rust part, `parts/near.rs`. *Not if:* no loop compares items with each other. (classics/54)
- **Move the hot part to Rust.** If the hot part is in Python, Ruby or JavaScript, move only that part, and hand over data in one large piece. *Not if:* the hot part is compiled code already.
- **A better order of search.** Fix what is certain first, try the most constrained choice next, use a bound to cut branches, or an estimate to go toward the goal. *Not if:* the program does not search through possibilities. (classics/41)
- **Halve or double instead of counting.** Repeat by squaring, halve a range, or merge in pairs wherever the operation may be regrouped. *Not if:* no step is repeated many times in a row with the same operation. (classics/139)
- **Solve it in another form.** Change to a form in which the operation is cheap (Fourier, logarithms, remainders, differences), and change back. *Not if:* the hot path is no convolution, product of large numbers or operation on ranges. (classics/86)
- **Approximate where the rules allow it.** Use a sketch, a sample, a good first guess with one correction, or read ahead from the trend. *Not if:* the rules want exact answers. (classics/84)

### All cores

- **Several threads.** Number the pieces, let free threads take the next one, large ones first, and put the results back in order. There is a tested Rust part, `parts/threads.rs`. Without it, read references/parallel.md first. *Not if:* one run is shorter than about 1 ms, or there is one core. (classics/17)

### The layout of the data

- **Allocate once and reuse.** Create buffers outside the loop with the right capacity, clear them, and use them again. *Not if:* allocation takes no visible share. (classics/125)
- **Go through memory in the order it is laid out.** Swap loops, or change the order of the work, so that neighbours in memory are visited one after the other. Keep the formula in one place and change only the order. *Not if:* all hot loops already run along memory. (modern/12/77)
- **Borrow instead of copying.** Pass views, slices or references. Remove clones, string building and conversions there and back. *Not if:* the hot path copies nothing that it only reads. (classics/112)
- **Do several passes in one.** Merge loops over the same data, so that each item is loaded once and nothing is kept in between. *Not if:* the data is gone through only once. (classics/355)
- **Flat arrays and short indices.** Put nodes and records into one array, and use u32 indices instead of pointers. *Not if:* the hot data is flat already. (modern/12/65)
- **Keep together what is used together.** Split the fields the hot loop needs from the rest (an array per field), so that a cache line holds only what is used. *Not if:* the hot loop uses nearly all fields. (classics/124)
- **Make each item smaller.** Use the smallest type that fits, replace values by their rank or number, and pack flags. *Not if:* the hot data fits into the L1 or L2 cache already. (classics/341)
- **Write over what nobody needs any more.** Change the input in place instead of building a new copy, and count allocations in a test. *Not if:* the input is still needed, or no new copy is made. (modern/12/76)
- **Work on pieces instead of the whole.** Read, handle and write piece by piece, so that the data stays in the cache and memory stays small. *Not if:* all data is needed at once, or it fits into the L2 cache. (classics/24)
- **Go through large data in blocks.** Cut loops over two large ranges into tiles that fit into the cache. *Not if:* no loop goes over the same large data more than once. (classics/67-1)
- **Read and write numbers without strings.** Parse whole numbers straight from the bytes of the file, and write the digits into one buffer that is written once at the end. There is a tested Rust part, `parts/numbers.rs`. *Not if:* the program reads and writes hardly any numbers as text.

### Cheaper steps

- **A short way for the common case.** Measure what the data is like (short, sorted, plain ASCII, all equal) and give the most common kind a way of its own. *Not if:* no kind makes up more than a fifth of the data. (classics/380)
- **Look up instead of computing.** For few possible inputs (a byte, two bytes, a small state), make a table, and keep it smaller than the L1 cache. *Not if:* the hot computation has more than 65,536 possible inputs. (classics/360)
- **A winner for each size.** Keep the simple way for small inputs and the clever one for large ones. Measure the threshold and test on both sides of it. *Not if:* one way wins at every size. (classics/140)
- **One check outside instead of many inside.** Take a slice of known length, or use chunks and iterators, so that the compiler can drop the checks. Remove one by hand only where being wrong gives a wrong value, never a bad memory access. *Not if:* the hot loop has no checks left. (modern/12/64)
- **Eight bytes at a time.** Compare, copy, count or search in whole machine words, and use bit counting and masks. *Not if:* the hot loop does not go byte by byte or bit by bit. (classics/349)
- **Remove branches that cannot be predicted.** Turn the condition into a value (min, max, mask, select), and check in the generated code that the branch is gone. *Not if:* mispredicted branches are rare. (classics/127)
- **A version for each kind.** Decide the type or mode once, outside the loop, and run a loop made for it. *Not if:* the hot loop makes no decision that stays the same for the whole run. (modern/2/45)
- **SIMD.** Give the loop independent lanes, so that the compiler can use SIMD, or write it with intrinsics and keep a plain version for other CPUs. *Not if:* each step needs the result of the one before, or the hot loop is not arithmetic on arrays. (classics/16)
- **Keep threads out of each other's way.** Give each thread its own counters and buffers on cache lines of their own, hold locks briefly, and join the results at the end. *Not if:* there is one thread, or two threads take half the time of one. (classics/319)
- **Cheaper operations for the same result.** Replace divisions, remainders, roots, powers and float conversions in the hot loop with a multiplication, a shift, an addition from the step before, or a comparison of squares. Prove or test that the result is the same for every input that can occur. *Not if:* the hot loop only adds, compares and copies.

## Smaller

Leave out first, then arrange, then pack. Packing cannot make up for what should not be there. `goal = "size"` in `race.toml` lets the judge weigh every step.

### Leave out

- **Find the big ones.** List everything by size (`du`, `cargo bloat`, a bundle analyzer, the entries of a database), and start at the top.
- **Parts nobody uses.** Remove dependencies, languages, fonts, images, features and generated files that nothing loads. Check by building and running without them.
- **Build for size.** Strip symbols, drop debug data from the release, use link-time optimization and one codegen unit, and try the size level (`opt-level = "s"` or `"z"`, `-Os`). Race it as well: small code can be slower.
- **The same thing once.** Store equal files, rows and blocks a single time, and point to them.
- **What can be computed again.** Do not store thumbnails, indices or copies that can be made from the rest in a moment.

### Arrange

- **Like next to like.** Store a table by column, and split mixed data into one stream for each kind.
- **Differences instead of values.** For times, counters, positions and samples, store the step from the one before. If the step hardly changes, store the change of the step.
- **Numbers as numbers.** Not as text. Use as many bits as the largest value needs, or a variable length if most are small.
- **A dictionary for words that come back.** Replace repeated strings by their number. (classics/341)
- **Sort, if the order means nothing.** Neighbours then resemble each other. If the order matters, count the cost of storing it too.
- **Byte planes.** For floats and fixed-width numbers, put all first bytes together, then all second bytes. Test that it helps on your data.

### Pack

- **Try the established ones first.** zstd, xz and brotli, at several levels, on the arranged data. For many small files, train a dictionary, or pack them together.
- **A longer memory.** A larger window finds repeats that are further apart, and needs more memory to unpack. (classics/78)
- **Runs.** If long runs of the same value are common, store value and length. (classics/77)
- **A better model, then arithmetic coding or ANS.** What can be predicted well costs almost nothing. Mix several predictions where time does not matter. (classics/76)
- **A way for each block.** Store a block as it is when packing makes it larger, and choose the method by the kind of data.

### Know the limit

- **Estimate it.** The entropy of what your model does not predict is the floor. If you are close, stop. (classics/76)
- **No method shrinks everything.** Some inputs have to grow. (classics/38)
- **Do not tune on the test.** Keep files apart that you look at only once, at the end.
- **Check the way back.** Packing that cannot be unpacked is deletion. Test damaged and cut files too: they have to fail cleanly, never return wrong data.

## Arithmetic

For the innermost loop only. Compilers already turn a division by a **constant** into a multiplication and a remainder by a constant power of two into a mask, so look for what they cannot know. Test every one of these against the plain form, at the edges of the range first.

- **Many divisions by the same number.** Work out its reciprocal once, then multiply and shift. For `n` and `d` that fit into 32 bits, with `d` at least 2: `m = u64::MAX / d + 1`, and `n / d` is `(m as u128 * n as u128) >> 64`, exactly.
- **A remainder that only wraps around.** `i += 1; if i == n { i = 0 }` instead of `(i + 1) % n`.
- **A sum over a moving window.** Add what comes in, subtract what goes out, instead of adding everything again.
- **Sums over many ranges.** Keep running totals once. Every range is then one subtraction.
- **Comparing fractions or distances.** `a * d < c * b` instead of `a / b < c / d`, for positive `b` and `d` and if nothing overflows. Squares instead of roots, but if the old code rounded, a tie can come out differently.
- **Powers and polynomials.** Square repeatedly, and use `(a * x + b) * x + c` instead of powers of `x`.
- **Quotient and remainder together.** Divide once, and get the remainder as `n - q * d`.
- **Many small values in one step.** Pack yes and no into the bits of a word, and work on 64 of them with one `&`, `|`, `^` or addition. Counting neighbours in the game of life this way was about 60 times as fast in our comparison, other changes included.

## Shorter code

Shorter is not faster by itself, so race it like everything else. But short code is easier to check, and it often shows that work was done twice. Short means fewer things to understand, not fewer characters.

- **A formula instead of a loop.** The sum of 1 to n is `n * (n + 1) / 2`. Look for a rule before you simulate the steps. (classics/376)
- **One case instead of five.** Choose the data so that the edges need no code of their own: a border around the grid, an end mark, an empty first entry.
- **Data instead of branches.** A table of cases, and one loop that reads it.
- **One pass that answers everything.** Collect the count, the sum and the largest value together.
- **What the standard library has already.** Sorting, searching, chunks, windows and grouping are tested, and usually fast.
- **Delete.** Options nobody sets, checks that cannot fail, conversions there and back, code for a case that cannot occur. Prove that it cannot, or keep it.
- **Stop when it gets harder to read.** If a line needs a longer comment than the code it replaced, it is not shorter.
