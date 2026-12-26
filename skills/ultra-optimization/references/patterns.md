# Patterns for each step (read by `ultra lookup --step`)

## 1. Decide where to work
- classics/246 | Pareto Principle | Measure the distribution and start with what dominates.
- classics/128 | Amdahl's Law | Work out the best possible speedup from the share of the time, before starting.
- classics/45 | Max Flow / Min Cut | Widening anything but the bottleneck adds nothing.
- classics/322 | Utilization Law | Cut the demand on the busiest resource first.
- classics/124 | Cache Locality | The same operation count can differ tenfold by how memory is touched.
- classics/273 | Latency Numbers Every Programmer Should Know | First count how many times you cross which layer. Then measure what matters yourself.
- classics/325 | The Tail at Scale / Hedged Requests | Design for the slow end, not the average. The more you fan out, the more often you hit it.
- classics/326 | Coordinated Omission | Check that your measurement does not pause together with what it measures.
- modern/12/64 | Goose: What the Remaining Checks Cost | Fake the best case of an improvement and measure it before you start. If the ceiling is low, work on something else.
- classics/384 | Ino Tadataka and the Length of One Degree | A small baseline drowns in error. Measure over a long one, then compare with a value of a different origin.
- modern/5/23 | Dan Luu's Blog | Measure, or go to the source, before believing. Check the conditions and the method too.

## 2. Write down the rules
- classics/183 | Man Asks for Water, Bartender Points a Gun | Find the real purpose behind the requested means.
- modern/5/25 | Working Effectively with Legacy Code | Before changing code, pin its current behavior with tests. If you cannot, find a seam first.
- classics/244 | Hyrum's Law | Someone depends on behavior you never promised. Hide it, or randomize it early.
- classics/243-2 | Chesterton's Fence | Find out why the odd code is there before removing it, and write the reason if it stays.
- classics/37 | Type Systems as Invariants | Make illegal states impossible to express, and runtime checks fall away.
- classics/40-1 | Loop Invariant | Write the invariant of a tricky loop first, and keep it as an assertion.
- modern/3/25 | Robustness Principle / RFC 1122 | Being liberal means not breaking, not guessing. Check strictly at the boundary and record what you let through.
- modern/12/68 | Bend 2: LAWS.bend | Write the rules every answer must obey in a file of their own, short enough to read, and do not let the one who writes the code change them.
- modern/12/72 | Vow: True Contracts | State what must hold, not what your tool can check. If part of it cannot be checked, say so instead of narrowing the rule.
- modern/12/74 | zerolang: Preregistered Gates | Fix the target, the point to give up and the budget before the first run. Count failures at the full budget, and never average the survivors alone.

## 3. Prepare the reference
- classics/72 | Greedy Counterexamples | Compare with brute force on small inputs. Finding no counterexample is not a proof.
- classics/164 | Transylvania Puzzles | Two errors can cancel out. Check the inner state apart from the output.
- classics/295-3 | Reflections on Trusting Trust | Trust covers the compiler, the dependencies and the delivery too. Check by independent means.
- classics/141 | Floating-Point Error / Kahan Summation | The order of adding floats changes the answer. For money, use integers or decimals.
- modern/5/6 | Things You Should Never Do, Part I | Before rewriting, take stock of what the old code protects. Improve in steps.

## 4. Prepare the judge
- classics/259 | Confirmation Bias | Write what would prove you wrong before you see the result.
- classics/200 | Coupon Collector's Problem | Random tests need n log n tries to cover n cases. Aim at the last ones directly.
- classics/2 | Counterfeit Coin / Balance Puzzle | Get the most from each test: run first the one that shrinks the suspects whatever its result.
- classics/222 | Sylvester–Gallai Theorem | Take the smallest counterexample before you investigate.
- modern/1/13 | Cloudflare Outage on June 21, 2022 | Where order matters, reordering is a change of meaning. Pick at least one canary of each architecture.
- modern/1/20 | CrowdStrike Falcon Content Update Outage | The more privileged the code, the stricter the checks, stages and stop. Detect by machine when definition and implementation disagree.
- modern/1/15 | Cloudflare November 2025 Outage | Distrust data you generated yourself as much as outside input. On odd sizes, fall back to the last good version.
- classics/240 | Goodhart's Law | Once a metric is the target, it stops measuring. Use it to diagnose.
- classics/383 | Yozume: The Unintended Solution | Before you publish a test, hunt for ways to pass it that you did not intend. Keep each one as an entry that is broken on purpose.
- modern/12/73 | Agentic Verified Optimization | Race a program against itself to learn how much the machine wobbles, and distrust smaller gains. At the end, measure the whole program, not the function.

## 5. Remove work that need not be done
- classics/63 | Memoization / Tabulation | Reuse only what the same input always produces. Put hidden inputs into the key.
- modern/2/43 | Git Internals: Content-Addressable Object Model | Naming immutable data by its content makes sharing, checking and caching simple.
- classics/95-2 | Merkle Tree | Compare from the root, and visit only what differs.
- classics/55-3 | Topological Sort | Order by dependency. Whatever comes out together can run in parallel.
- classics/12 | Birthday Paradox | With N values, collisions become likely near the square root of N. Size hashes and IDs by the square of the count.
- classics/95 | Hashing / Pigeonhole Principle | For tampering, use a cryptographic hash, not the fast one from a hash table.
- classics/291 | Time-of-Check to Time-of-Use, TOCTOU | Check and use the same handle, with no name lookup in between.
- modern/2/11 | Scaling Memcache at Facebook | Prepare a cache for both staleness and stampedes. Invalidation makes or breaks it.
- modern/4/26 | Cache-Aside Pattern | A cache is a deal with staleness. Design expiry, invalidation and the stampede at expiry together.
- classics/328 | Cache Stampede | A cache shields what is behind it, until it expires and everyone comes at once.
- classics/329 | Cache Penetration and Avalanche | Plan for the day when the hit rate is zero.
- classics/123 | LRU / Page Replacement | Cycling over slightly more than fits makes almost every access miss.
- modern/3/31 | Long-Term Viability of Protocol Extension Mechanisms / RFC 9170 | Exercise extension points and switches all the time. One you never use or test does not count as existing.
- modern/1/7 | Google User ID Service Quota Outage | Never shrink resources on odd readings. Treat zero or missing as "unknown", and ask a person before a large cut.
- classics/376 | Mamakodate | Before you simulate the steps, look for a rule that gets the next answer from a smaller one. The whole simulation may go.
- classics/386 | Toyama's Medicine Boxes | Place supplies near the point of use ahead of time and top up only what was used. The record of use tells you what to stock.
- modern/12/69 | bend-cache: Traced Reads | Record what a check really read instead of trusting a hand-written list. Skip the cache for cheap work, and make the last run without it.
- modern/12/79 | Unison: Content-Addressed Code | Before hashing a cache key, normalize away what cannot change the answer, such as the output folder. Test that nothing that matters was removed, and when in doubt, leave it in.
- modern/12/80 | Truss: Published Evidence | Do an expensive search once and save the result; each time you use it, run only the cheap check that it is still right. If the check fails, fall back to the plain way.

## 6. Choose the next change
Do less:
- modern/2/19 | Dremel: Interactive Analysis of Web-Scale Datasets | Speed also comes from not reading. Design the data layout together with the execution.
- classics/136 | Boyer-Moore | Not reading beats reading quickly.
- classics/20 | Quickselect | For a median or the top k, do not sort everything. Are you doing more than was asked?
- classics/73 | Alpha-Beta Pruning | Skip work that provably cannot change the result. Trying good candidates first helps more.
- classics/54 | Closest Pair of Points | Prove from the properties which pairs need no comparing, and the cost drops by orders of magnitude.
- classics/137 | Rabin-Karp / Rolling Hash | Filter with a cheap test, confirm with the expensive one.
- classics/83 | Bloom Filter | Says "definitely not here" cheaply. The basic form cannot delete.
- classics/67 | Lazy Evaluation | Do not compute until needed, but watch the order of effects, late errors and piled-up memory.
- modern/12/65 | Goose: Compact Layouts | Shrink the bytes touched per unit of work: one flat array, u32 indices instead of pointers. Expect nothing on data that is flat already.
Change the shape of the data:
- classics/27 | B-Tree | Find the unit that dominates the cost (disk, round trip, cache miss) and size the data to it.
- classics/28 | Log-Structured Merge Tree | Reads, writes and space cannot all be best. Let the workload decide which one gives.
- classics/335 | Sparse Table | If the data never changes, compute ahead and answer at once.
- classics/340 | Prefix Sum and Difference Array / Imos Method | Turn an operation on a range into one on its ends, and convert back once.
- classics/341 | Coordinate Compression | If only the order matters, replace values by their ranks.
- classics/139 | Exponentiation by Squaring | Find the property an operation needs, and the count drops from n to log n.
- classics/333 | Fenwick Tree / Binary Indexed Tree | Put the structure into the index itself, and memory and code shrink.
- classics/380 | Build by the Nature of the Wood | Do not average the data away. Measure its nature (already sorted, few distinct values, short) and choose the method by it.
Fit the machine:
- classics/127 | Branch Prediction / Speculative Execution | Remove branches that cannot be predicted. Undone work can still leave traces.
- classics/357 | Branchless Min/Max/Abs | Turn the condition into a value, and the branch disappears.
- classics/358 | Mask-Based Conditional Select | Combine instead of choosing. Check the generated code, because the compiler may put the branch back.
- classics/360 | Lookup Table Instead of Branching | With few kinds of input, remembering beats computing.
- classics/349 | SWAR Population Count | Treat one register as a bundle of small lanes.
- classics/65 | Amortized Analysis | Cheap overall can still be slow once. Check the worst case if response time matters.
Do it at the same time:
- classics/17 | Quicksort | Independent parts can run in parallel. Pair a method that is fast on average with a guard for the worst case.
- classics/75-2 | List Scheduling / Graham's Algorithm | Hand out the big jobs first, so that none is left over at the end.
- classics/332 | Server Pooling / Square-Root Staffing | Do not divide work in advance. Let whoever is free take the next.
- classics/319 | False Sharing | Data that is logically separate must not share a cache line either.
- classics/324 | Universal Scalability Law | Past some point, adding makes it slower. Measure contention and coordination first.
- classics/61 | Matrix Chain Multiplication | The order of joining changes the cost enormously. With floats, it changes the rounding too.
- modern/4/20 | Competing Consumers | Check for order dependence before going parallel. If order matters, narrow it, for instance per key.
- classics/381 | Dismantling Repair and Numbered Tags | Tag every piece with its place before you take things apart. Then parts can be done in any order and still go back the same.
Give a little, where the rules allow it:
- classics/84 | Count-Min Sketch / HyperLogLog | Decide the precision you need first, and counting becomes very cheap.
- classics/356-2 | Fast Inverse Square Root | A rough guess plus one correction can beat the exact method, until the hardware changes.
- classics/113 | Monte Carlo / Las Vegas Algorithms | Lower the chance of error as far as you like by repeating.
- classics/375 | Takebe Katahiro's Computation of Pi | If intermediate values approach the answer in a regular way, read ahead instead of grinding on. Check by other means how many digits are right.
When stuck:
- classics/268 | TRIZ Technical Contradiction and Contradiction Matrix | Write the conflict as a pair: what improves, what gets worse. Then look for a way to have both.
- classics/269 | TRIZ Physical Contradiction and Separation | Do not settle for one value. Separate by time, place or condition.
- classics/271 | TRIZ 40 Inventive Principles | Pick a few, such as split, do it beforehand or reverse it, and turn them into proposals.
- classics/277 | Pólya's Working Backwards | Start from the wanted output and work backwards.
- classics/278 | Pólya's Specialization, Generalization and Inventor's Paradox | Try the smallest and the extreme case. If special cases pile up, try the general one.
- classics/188 | Nine Dots Puzzle | Check whether you added a rule that nobody wrote.
- classics/377 | Worm-Eaten Arithmetic | Fill in what must be so first; each certainty shrinks the rest. Search only what is left.
When to stop:
- classics/30-1 | Comparison Sort Lower Bound / Radix Sort | Near a lower bound, stop polishing. Change the assumption, for example by not comparing.
- classics/230 | Law of Large Numbers / Central Limit Theorem | Half the error takes four times the samples. Check first whether the tails are heavy.
- classics/10 | Secretary Problem | When you cannot go back, fix in advance when to stop looking. Check that the assumptions hold.
- modern/8/31 | Culminating Point of Attack | Set the conditions for stopping before you expand, and pause before the strength runs out.
- classics/261 | Sunk Cost Fallacy | Ask: would I choose this today, starting from here?
- classics/267 | IKEA Effect | Judge your own design and the existing one by the same measure.
- modern/12/75 | zerolang: Code Alignment | An unrelated edit can shift where a loop sits in memory. If a gain of a few percent disappears when you move code around, it was luck.
- modern/12/76 | Koka: fip | If nobody else needs the input, reuse its memory in place. Then guard it with a test that counts allocations, so that the next edit cannot bring them back unnoticed.
- modern/12/77 | Halide: Algorithm and Schedule | Write what one element is in a single place, and vary only the order, tiles and threads around it. Then an experiment with the order cannot damage the formula.
- modern/12/78 | Futhark: Autotuned Thresholds | If small and large inputs have different winners, keep both and switch by size. Measure the threshold, keep it in one place with the command that measures it, and test on both sides of it.

## 7. Lock it in
- modern/1/14 | Cloudflare Regex Outage | Give regular expressions a time limit or a linear-time engine. Stage config rollouts, and test that safeguards still exist.
- classics/378 | The Famous Tree Climber | Mistakes come after the hard part, when it looks easy. Put the final tidy-up through the same checks as the first change.
- classics/382 | Shikinen Sengu: Rebuilding the Shrine | Rebuild from nothing on a schedule, while the old one still works: a build without caches, a restore from backup, a setup from the written steps.
- modern/12/66 | Una: Eliding Proven Checks | Remove a check only if being wrong gives a wrong value, never a bad memory access. Count what you removed, and compare with a build that keeps everything.
- modern/12/71 | Chelis: Counted Guards | Double the input and watch the growth. Guard a fix with a count of items visited, which a busy machine cannot blur.
- modern/11/59 | Poka-Yoke / Mistake-Proofing | Make mistakes impossible to make, instead of writing warnings.
- modern/9/35 | Clonal Selection / Immunological Memory | Detect, amplify, remember: turn past failures into checks that run by themselves next time.
- modern/4/33 | Big Ball of Mud | Left alone, structure decays. Plan continuous upkeep.
- modern/1/27 | SEC Administrative Proceeding: Knight Capital Americas LLC | Delete dead code and never reuse a flag. Verify by machine that every server runs the same version, and have a stop button.

## 8. Report
- modern/2/4 | Spanner: Google's Globally-Distributed Database | Do not hide uncertainty; give it as an interval. A known interval lets you buy guarantees with waiting.
- classics/264 | Survivorship Bias | Collect the failures and dropouts too, and suspect the logs that never arrived.
- modern/12/70 | Chelis: Graded Verdicts | Name how each claim was checked: proven for every input, tried on these inputs, or only read. A bare "passed" hides the difference.
- classics/379 | Idai: Problems Left for the Next Reader | Leave the open problem in a shape the next person can start on: the rules, the inputs tried and the best so far.
- classics/242 | Hofstadter's Law | Give a range, not a point, and revisit it often.
