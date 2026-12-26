# Moves: what `ultra next` hands out, one at a time

The tool puts them in order and hands them out in rounds. Do not read this file to pick one. That is the choice it is there to take away.

Numbers: how much it brings when it works, how often it applies, how much work it is (1 to 5 each). They are estimates to start with. Your own results change the order.

Kind: 1 less work, 2 threads, 3 the layout of the data, 4 a cheaper step. Lower kinds come first. Before all of them come the changes that a "yes" points at (hit).

Facts, needed once before the first round. A "no" rules out every change that needs it. The tool measures what it can (waits, long, and pairs if the input is text) and asks for the rest.

- fact interpreted: Is most of the time spent in an interpreted language (Python, Ruby, plain JavaScript)?
- fact waits: Is elapsed time clearly more than CPU time (disk, network, other programs, locks)?
- fact small-io: Does it read, write, query or request in many small pieces?
- fact same-run: Does the same input, or a large part of it, come again in a later run?
- fact same-step: Does an expensive step get equal values again within one run?
- fact searches: Does a loop search a list, map or tree, or go through a collection to find something?
- fact pairs: Is there a loop inside a loop over the same data, or does time grow faster than the input?
- fact sorts: Is anything sorted?
- fact text: Does it search in, split or parse text or bytes?
- fact choices: Does it search through possibilities (routes, plans, combinations)?
- fact inexact: Do the rules allow an answer that is only close?
- fact large: Is the data of the hot loop larger than the L2 cache (often 1 to 2 MB)?
- fact pointers: Does the hot data hold containers in containers, boxes, strings or linked nodes?
- fact allocates: Does it allocate, clone or build new containers or strings inside a loop?
- fact ranges: Does it repeat one operation many times, or add up or combine over ranges, windows or neighbourhoods?
- fact stages: Is there more than one pass or stage over the data?
- fact few-inputs: Does a computation in the hot loop have few possible inputs (such as one or two bytes)?
- fact divides: Does the hot loop divide, take remainders, roots or powers, or call functions like sin or exp?
- fact long: Does one run take longer than 1 ms, and is there more than one core?

## library | Use a well-known fast library
- outside: yes
- kind: 1
- numbers: 5 4 1
- do: Replace the hot part with the fastest established library for this job, and race it.
- skip when: There is no such library, or it may not be used here.
- proof: The names you searched for and why each one is out.

## batch-io | Read and write in large pieces
- kind: 1
- hit: small-io
- numbers: 5 4 1
- do: Gather many small reads, writes, queries or requests into few large ones (64 KB or more, or one query for many rows).
- skip when: The hot path does no input or output, or already does it in large pieces.
- proof: A count of the system calls or queries for one run (strace -c, a query log).
- needs: small-io
- from: classics/27 classics/28 modern/2/14 modern/4/15

## reuse-buffers | Allocate once and reuse
- kind: 3
- numbers: 4 5 1
- do: Create buffers outside the loop with the right capacity, clear them, and use them again.
- skip when: Allocation takes no visible share.
- proof: A profile, or a count of allocations per item.
- needs: allocates
- from: classics/125 classics/126

## index-lookup | Look it up instead of searching for it
- kind: 1
- hit: searches
- numbers: 5 4 2
- do: Replace a search through a list inside a loop with a hash map, a sorted array or a direct index.
- skip when: No loop searches a collection.
- proof: Every loop of the hot path with what it goes through and how often.
- needs: searches
- from: classics/4 classics/5 classics/29 classics/30

## drop-work | Remove what never reaches the output
- kind: 1
- numbers: 5 4 2
- do: Follow each output back. Delete stages, fields, conversions and sorts that no output needs, and put off what is only sometimes needed.
- skip when: Every stage is needed for every output.
- proof: A list of the stages with the output that needs each one.
- from: modern/2/19 classics/67 classics/85

## loop-order | Go through memory in the order it is laid out
- kind: 3
- numbers: 4 3 1
- do: Swap loops, or change the order of the work, so that neighbours in memory are visited one after the other. Keep the formula in one place and change only the order.
- skip when: All hot loops already run along memory.
- proof: The hot loops with the layout of the data they visit.
- from: modern/12/77 classics/53

## avoid-copies | Borrow instead of copying
- kind: 3
- numbers: 3 4 1
- do: Pass views, slices or references. Remove clones, string building and conversions there and back.
- skip when: The hot path copies nothing that it only reads.
- proof: A profile, or the list of copies on the hot path.
- needs: allocates
- from: classics/112

## reduce-first | Reduce the number of items first
- kind: 1
- numbers: 4 3 1
- do: Move filters, limits and the join that drops most to the front, so that the later stages see fewer items.
- skip when: There is one stage, or the first one already drops most.
- proof: The number of items before and after each stage.
- needs: stages
- from: classics/61 classics/343 classics/344

## early-exit | Stop as soon as the result is certain
- kind: 1
- numbers: 4 3 1
- do: Leave the loop once nothing can change the answer, test the likely case first, and reject the impossible before the expensive part.
- skip when: Every item has to be seen in full.
- proof: How far each loop runs on real input, and where the answer was already fixed.
- from: classics/73 classics/32 classics/35 classics/36

## one-pass | Turn nested loops into one pass
- kind: 1
- hit: pairs
- numbers: 5 3 3
- do: Use a sliding window, two pointers, a stack of candidates or a sweep over sorted events, so that each item is visited a fixed number of times.
- skip when: Time grows in step with the input.
- proof: The time for inputs of size N, 2N and 4N.
- needs: pairs
- from: classics/338 classics/339 classics/337 classics/336 classics/369 classics/362 classics/67-2 classics/64

## memo | Keep results that come back
- kind: 1
- hit: same-step
- numbers: 5 3 2
- do: Store the result of a pure step by its input for the length of the run.
- skip when: Inputs of the expensive step hardly ever repeat.
- proof: The number of calls and the number of different inputs.
- needs: same-step
- from: classics/63 classics/40 classics/57 classics/58 classics/60

## persist-cache | Keep results between runs
- kind: 1
- hit: same-run
- numbers: 5 2 3
- do: Store results on disk under a hash of everything that can change them. Read references/cache.md first.
- skip when: The same input hardly ever comes again.
- proof: How often the same input came back in real use.
- needs: same-run
- from: modern/2/43 classics/95 classics/12 modern/12/79 modern/12/69 modern/4/26 modern/2/11 classics/328 classics/329

## incremental | Redo only what changed
- kind: 1
- numbers: 5 2 4
- do: Split the work into parts, compare their hashes, and compute only the parts that differ.
- skip when: Runs share no parts, or one change reaches everything.
- proof: Two real inputs in a row and the share that differs.
- needs: same-run
- from: classics/95-2 classics/55-3 classics/334

## filter-cheap | Cheap test first, expensive test after
- kind: 1
- numbers: 4 3 2
- do: Put a test in front that never rejects a right one (a length, a hash, a first byte, a bounding box), and confirm only what passes.
- skip when: There is no expensive test, or nearly everything passes.
- proof: The share that the expensive test rejects.
- from: classics/137 classics/83 classics/363 classics/55 classics/145

## precompute | Compute once ahead, answer at once
- kind: 1
- hit: ranges
- numbers: 4 3 2
- do: Prepare running totals, an index or the result of a long search before the loop, or at build time, and check cheaply when you use it.
- skip when: Nothing is asked twice of the same data.
- proof: How many questions are asked of data that does not change.
- from: classics/335 classics/340 classics/333 classics/342 classics/346 modern/12/80

## fuse-passes | Do several passes in one
- kind: 3
- numbers: 3 4 2
- do: Merge loops over the same data, so that each item is loaded once and nothing is kept in between.
- skip when: The data is gone through only once.
- proof: The number of passes over the data in one run.
- needs: stages
- from: classics/355 classics/367

## flat-layout | Flat arrays and short indices
- kind: 3
- numbers: 4 3 3
- do: Put nodes and records into one array, and use u32 indices instead of pointers.
- skip when: The hot data is flat already.
- proof: The types on the hot path with the size of one item and the number of pointers in it.
- needs: pointers
- from: modern/12/65 classics/345 classics/353 classics/31

## hot-cold | Keep together what is used together
- kind: 3
- numbers: 3 3 3
- do: Split the fields the hot loop needs from the rest (an array per field), so that a cache line holds only what is used.
- skip when: The hot loop uses nearly all fields.
- proof: The size of one item and the bytes of it that the hot loop reads.
- needs: large
- from: classics/124

## smaller-types | Make each item smaller
- kind: 3
- numbers: 3 3 2
- do: Use the smallest type that fits, replace values by their rank or number, and pack flags.
- skip when: The hot data fits into the L1 or L2 cache already.
- proof: The size of the hot data against the size of the caches.
- needs: large
- from: classics/341 classics/76

## fast-path | A short way for the common case
- kind: 4
- numbers: 3 4 2
- do: Measure what the data is like (short, sorted, plain ASCII, all equal) and give the most common kind a way of its own.
- skip when: No kind makes up more than a fifth of the data.
- proof: The shares of the kinds in real input.
- from: classics/380 classics/6 classics/70 classics/77 classics/62

## table | Look up instead of computing
- kind: 4
- numbers: 3 3 2
- do: For few possible inputs (a byte, two bytes, a small state), make a table, and keep it smaller than the L1 cache.
- skip when: The hot computation has more than 65,536 possible inputs.
- proof: The hot computation with the range of its inputs.
- needs: few-inputs
- from: classics/360 classics/350 classics/376 classics/226

## size-switch | A winner for each size
- kind: 4
- numbers: 3 3 2
- do: Keep the simple way for small inputs and the clever one for large ones. Measure the threshold and test on both sides of it.
- skip when: One way wins at every size.
- proof: The race of both ways at a small and a large size.
- from: classics/140 modern/12/78

## dedup | Do equal items once
- kind: 1
- numbers: 4 2 2
- do: Group equal items, do the work for one, and hand out the result.
- skip when: Items are nearly all different.
- proof: The number of items and of different items.
- needs: same-step
- from: classics/78

## top-k | Do not sort more than needed
- kind: 1
- hit: sorts
- numbers: 4 2 2
- do: Take the smallest, the largest or the middle with selection or a heap of k instead of a full sort.
- skip when: Nothing on the hot path is sorted, or the whole order is used.
- proof: A profile, or the use of each sorted list.
- needs: sorts
- from: classics/20 classics/19 classics/179 classics/21

## sort | Sort without comparing, or less
- kind: 1
- hit: sorts
- numbers: 4 2 2
- do: For numbers and short keys, use radix or counting sort. Sort keys with indices instead of whole records.
- skip when: Sorting takes no visible share.
- proof: A profile.
- needs: sorts
- from: classics/30-1 classics/18

## string-search | Do not look at every byte
- kind: 1
- numbers: 4 2 2
- do: Search with memchr, Boyer-Moore or an automaton for many patterns, and never go back over matched text.
- skip when: The hot path searches no text or bytes.
- proof: A profile, or the searches on the hot path.
- needs: text
- from: classics/136 classics/135 classics/366 classics/365 classics/138

## wait-together | Wait for everything at the same time
- kind: 1
- hit: waits
- numbers: 5 2 2
- do: Start independent requests, reads or processes together, and prepare before the point where others wait.
- skip when: The program does not wait: CPU time equals elapsed time.
- proof: CPU time and elapsed time of one run.
- needs: waits
- from: classics/160 modern/11/63 classics/386 classics/385

## in-place | Write over what nobody needs any more
- kind: 3
- numbers: 3 3 2
- do: Change the input in place instead of building a new copy, and count allocations in a test.
- skip when: The input is still needed, or no new copy is made.
- proof: What is allocated on the hot path, and who reads the input afterwards.
- needs: allocates
- from: modern/12/76 classics/22

## stream | Work on pieces instead of the whole
- kind: 3
- numbers: 3 2 2
- do: Read, handle and write piece by piece, so that the data stays in the cache and memory stays small.
- skip when: All data is needed at once, or it fits into the L2 cache.
- proof: The peak memory of one run against the size of the input.
- needs: large
- from: classics/24 classics/123 classics/331

## blocks | Go through large data in blocks
- kind: 3
- numbers: 3 2 3
- do: Cut loops over two large ranges into tiles that fit into the cache.
- skip when: No loop goes over the same large data more than once.
- proof: The hot loops with the bytes they touch between two uses of the same data.
- needs: large
- from: classics/67-1 modern/2/7

## bounds-checks | One check outside instead of many inside
- kind: 4
- numbers: 2 4 1
- do: Take a slice of known length, or use chunks and iterators, so that the compiler can drop the checks. Remove one by hand only where being wrong gives a wrong value, never a bad memory access.
- skip when: The hot loop has no checks left.
- proof: The generated code of the hot loop, or the time with all checks switched off.
- from: modern/12/64 modern/12/66

## whole-words | Eight bytes at a time
- kind: 4
- numbers: 3 3 2
- do: Compare, copy, count or search in whole machine words, and use bit counting and masks.
- skip when: The hot loop does not go byte by byte or bit by bit.
- proof: The hot loop with the size of one step.
- from: classics/349 classics/347 classics/348 classics/356

## branchless | Remove branches that cannot be predicted
- kind: 4
- numbers: 2 3 2
- do: Turn the condition into a value (min, max, mask, select), and check in the generated code that the branch is gone.
- skip when: Mispredicted branches are rare.
- proof: perf stat -e branch-misses, or the share of each side of the branch.
- from: classics/127 classics/357 classics/358 classics/359 classics/361

## specialize | A version for each kind
- kind: 4
- numbers: 2 3 2
- do: Decide the type or mode once, outside the loop, and run a loop made for it.
- skip when: The hot loop makes no decision that stays the same for the whole run.
- proof: The decisions inside the hot loop.
- from: modern/2/45 modern/2/12 classics/156-3

## simd | SIMD
- kind: 4
- numbers: 4 3 4
- do: Give the loop independent lanes, so that the compiler can use SIMD, or write it with intrinsics and keep a plain version for other CPUs.
- skip when: Each step needs the result of the one before, or the hot loop is not arithmetic on arrays.
- proof: The hot loop and what each step depends on.
- from: classics/16

## threads | Several threads
- kind: 2
- hit: long
- part: threads
- numbers: 4 3 3
- do: Number the pieces, let free threads take the next one, large ones first, and put the results back in order. Without the part, read references/parallel.md first.
- skip when: One run is shorter than about 1 ms, or there is one core.
- proof: The time of one run and the number of cores.
- needs: long
- from: classics/17 modern/4/20 classics/381 classics/75-2 classics/332 modern/2/1 modern/2/18

## contention | Keep threads out of each other's way
- kind: 4
- numbers: 2 1 2
- do: Give each thread its own counters and buffers on cache lines of their own, hold locks briefly, and join the results at the end.
- skip when: There is one thread, or two threads take half the time of one.
- proof: The time with one, two and all threads.
- needs: long
- from: classics/319 classics/320 classics/324 classics/108

## prune-pairs | Compare only what can match
- kind: 1
- hit: pairs
- part: near
- numbers: 4 2 3
- do: Sort or grid the items, so that only neighbours are compared, and show why the rest cannot match.
- skip when: No loop compares items with each other.
- proof: The hot loops, and the number of comparisons per run.
- needs: pairs
- from: classics/54 classics/52

## native | Move the hot part to Rust
- kind: 1
- hit: interpreted
- numbers: 5 2 4
- do: If the hot part is in Python, Ruby or JavaScript, move only that part, and hand over data in one large piece.
- skip when: The hot part is compiled code already.
- proof: The language in which most of the time is spent.
- needs: interpreted

## better-search | A better order of search
- kind: 1
- hit: choices
- numbers: 4 1 3
- do: Fix what is certain first, try the most constrained choice next, use a bound to cut branches, or an estimate to go toward the goal.
- skip when: The program does not search through possibilities.
- proof: The hot path in one sentence each step.
- needs: choices
- from: classics/41 classics/42 classics/168 classics/377 classics/190 classics/74

## log-steps | Halve or double instead of counting
- kind: 1
- numbers: 4 1 2
- do: Repeat by squaring, halve a range, or merge in pairs wherever the operation may be regrouped.
- skip when: No step is repeated many times in a row with the same operation.
- proof: The loops that repeat one operation.
- needs: ranges
- from: classics/139 classics/346-2 classics/88

## transform | Solve it in another form
- kind: 1
- numbers: 5 1 4
- do: Change to a form in which the operation is cheap (Fourier, logarithms, remainders, differences), and change back.
- skip when: The hot path is no convolution, product of large numbers or operation on ranges.
- proof: The hot computation as a formula.
- needs: ranges
- from: classics/86 classics/206 classics/237-4 classics/89 classics/227

## approximate | Approximate where the rules allow it
- kind: 1
- numbers: 4 1 3
- do: Use a sketch, a sample, a good first guess with one correction, or read ahead from the trend.
- skip when: The rules want exact answers.
- proof: The rules, with the sentence on exactness.
- needs: inexact
- from: classics/84 classics/356-2 classics/375 classics/145a classics/113

## numbers | Read and write numbers without strings
- kind: 3
- hit: text
- part: numbers
- numbers: 3 3 1
- do: Parse whole numbers straight from the bytes of the file, and write the digits into one buffer that is written once at the end.
- skip when: The program reads and writes hardly any numbers as text.
- proof: The count of numbers read and written, or a profile.
- needs: text

## cheaper-steps | Cheaper operations for the same result
- kind: 4
- hit: divides
- numbers: 3 3 1
- do: Replace divisions, remainders, roots, powers and float conversions in the hot loop with a multiplication, a shift, an addition from the step before, or a comparison of squares. Prove or test that the result is the same for every input that can occur.
- skip when: The hot loop only adds, compares and copies.
- proof: The operations in the hot loop.
- needs: divides

## Not moves

The other sources cannot be tried as one change to the code. They are about judging, failures, security, people and ways of working, or they are ideas that a move above already covers. `ultra lookup` finds them.

modern/1/1 modern/1/2 modern/1/3 modern/1/4 modern/1/5 modern/1/6 modern/1/7 modern/1/8 modern/1/9 modern/1/10 modern/1/11 modern/1/12 modern/1/13 modern/1/14 modern/1/15 modern/1/16 modern/1/17 modern/1/18 modern/1/19 modern/1/20 modern/1/21 modern/1/22 modern/1/23 modern/1/24 modern/1/25 modern/1/26 modern/1/27 modern/1/28 modern/1/29 modern/2/2 modern/2/3 modern/2/4 modern/2/5 modern/2/6 modern/2/8 modern/2/9 modern/2/10 modern/2/13 modern/2/15 modern/2/16 modern/2/17 modern/2/20 modern/2/21 modern/2/22 modern/2/23 modern/2/24 modern/2/25 modern/2/26 modern/2/27 modern/2/28 modern/2/29 modern/2/30 modern/2/31 modern/2/32 modern/2/33 modern/2/34 modern/2/35 modern/2/36 modern/2/37 modern/2/38 modern/2/39 modern/2/40 modern/2/41 modern/2/42 modern/2/44 modern/3/1 modern/3/2 modern/3/3 modern/3/4 modern/3/5 modern/3/6 modern/3/7 modern/3/8 modern/3/9 modern/3/10 modern/3/11 modern/3/12 modern/3/13 modern/3/14 modern/3/15 modern/3/16 modern/3/17 modern/3/18 modern/3/19 modern/3/20 modern/3/21 modern/3/22 modern/3/23 modern/3/24 modern/3/25 modern/3/26 modern/3/27 modern/3/28 modern/3/29 modern/3/30 modern/3/31 modern/4/1 modern/4/2 modern/4/3 modern/4/4 modern/4/5 modern/4/6 modern/4/7 modern/4/8 modern/4/9 modern/4/10 modern/4/11 modern/4/12 modern/4/13 modern/4/14 modern/4/16 modern/4/17 modern/4/18 modern/4/19 modern/4/21 modern/4/22 modern/4/23 modern/4/24 modern/4/25 modern/4/27 modern/4/28 modern/4/29 modern/4/30 modern/4/31 modern/4/32 modern/4/33 modern/5/1 modern/5/2 modern/5/3 modern/5/4 modern/5/5 modern/5/6 modern/5/7 modern/5/8 modern/5/9 modern/5/10 modern/5/11 modern/5/12 modern/5/13 modern/5/14 modern/5/15 modern/5/16 modern/5/17 modern/5/18 modern/5/19 modern/5/20 modern/5/21 modern/5/22 modern/5/23 modern/5/24 modern/5/25 modern/5/26 modern/5/27 modern/5/28 modern/5/29 modern/5/30 modern/5/31 modern/5/32 modern/6/1 modern/6/2 modern/6/3 modern/6/4 modern/6/5 modern/6/6 modern/6/7 modern/6/8 modern/6/9 modern/6/10 modern/7/11 modern/7/12 modern/7/13 modern/7/14 modern/7/15 modern/7/16 modern/7/17 modern/7/18 modern/7/19 modern/7/20 modern/7/21 modern/7/22 modern/8/23 modern/8/24 modern/8/25 modern/8/26 modern/8/27 modern/8/28 modern/8/29 modern/8/30 modern/8/31 modern/8/32 modern/9/33 modern/9/34 modern/9/35 modern/9/36 modern/9/37 modern/9/38 modern/9/39 modern/9/40 modern/9/41 modern/9/42 modern/10/43 modern/10/44 modern/10/45 modern/10/46 modern/10/47 modern/10/48 modern/10/49 modern/10/50 modern/10/51 modern/10/52 modern/11/53 modern/11/54 modern/11/55 modern/11/56 modern/11/57 modern/11/58 modern/11/59 modern/11/60 modern/11/61 modern/11/62 modern/12/67 modern/12/68 modern/12/70 modern/12/71 modern/12/72 modern/12/73 modern/12/74 modern/12/75 classics/1 classics/2 classics/3 classics/7 classics/8 classics/9 classics/10 classics/11 classics/13 classics/14 classics/15 classics/23 classics/25 classics/26 classics/33 classics/34 classics/37 classics/38 classics/39 classics/40-1 classics/43 classics/44 classics/45 classics/46 classics/47 classics/48 classics/49 classics/50 classics/51 classics/55-2 classics/56 classics/59 classics/65 classics/66 classics/68 classics/69 classics/71 classics/72 classics/75 classics/75-1 classics/79 classics/79-2 classics/80 classics/81 classics/82 classics/86-2 classics/87 classics/90 classics/91 classics/91-2 classics/92 classics/93 classics/94 classics/96 classics/97 classics/98 classics/99 classics/100 classics/101 classics/102 classics/103 classics/103-2 classics/104 classics/105 classics/106 classics/107 classics/109 classics/110 classics/111 classics/114 classics/115 classics/116 classics/117 classics/118 classics/119 classics/120 classics/121 classics/122 classics/122a classics/122b classics/128 classics/129 classics/130 classics/131 classics/132 classics/133 classics/134 classics/141 classics/142 classics/143 classics/144 classics/146 classics/147 classics/148 classics/149 classics/150 classics/151 classics/151-3 classics/152 classics/153 classics/154 classics/155 classics/156 classics/156-2 classics/157 classics/158 classics/159 classics/161 classics/162 classics/163 classics/164 classics/165 classics/166 classics/167 classics/169 classics/170 classics/171 classics/172 classics/173 classics/174 classics/175 classics/176 classics/177 classics/178 classics/180 classics/181 classics/182 classics/183 classics/184 classics/185 classics/186 classics/187 classics/188 classics/189 classics/191 classics/192 classics/193 classics/194 classics/195 classics/196 classics/197 classics/198 classics/199 classics/200 classics/201 classics/202 classics/203 classics/204 classics/205 classics/207 classics/208 classics/209 classics/210 classics/211 classics/212 classics/213 classics/214 classics/215 classics/216 classics/217 classics/218 classics/219 classics/220 classics/221 classics/222 classics/223 classics/224 classics/225 classics/228 classics/229 classics/230 classics/231 classics/232 classics/233 classics/234 classics/235 classics/236 classics/237 classics/238 classics/238-2 classics/239 classics/240 classics/241 classics/242 classics/243 classics/243-2 classics/244 classics/245 classics/246 classics/247 classics/248 classics/249 classics/250 classics/251 classics/252 classics/253 classics/254 classics/255 classics/256 classics/257 classics/258 classics/259 classics/260 classics/261 classics/262 classics/263 classics/264 classics/265 classics/266 classics/267 classics/268 classics/269 classics/270 classics/271 classics/272 classics/273 classics/274 classics/275 classics/276 classics/277 classics/278 classics/279 classics/280 classics/281 classics/282 classics/283 classics/284 classics/285 classics/286 classics/287 classics/288 classics/289 classics/290 classics/291 classics/292 classics/293 classics/294 classics/295 classics/295-1 classics/295-2 classics/295-3 classics/296 classics/297 classics/298 classics/299 classics/300 classics/301 classics/302 classics/303 classics/303-1 classics/304 classics/305 classics/306 classics/307 classics/308 classics/309 classics/310 classics/311 classics/312 classics/313 classics/314 classics/315 classics/316 classics/317 classics/318 classics/321 classics/322 classics/323 classics/325 classics/326 classics/327 classics/330 classics/351 classics/352 classics/354 classics/364 classics/368 classics/370 classics/371 classics/372 classics/373 classics/374 classics/378 classics/379 classics/382 classics/383 classics/384
