# Making a program parallel

## Where it fits, and where it does not

- It fits when there are many jobs of the same kind that do not depend on each other (rows of an image, files, blocks of data)
- It does not fit short jobs, jobs that need the previous answer, or jobs that are held up by reading and writing memory
- The limit is set by the share that can run in parallel (`ultra lookup Amdahl`). If that is 80%, you get at most 5 times, however many cores there are

CPU time does not go down. On a machine that runs on a battery, or a server that does other work at the same time, speed on one thread can matter more.

## Find the size below which it gets slower

Just starting a thread and waiting for it takes time. If the work is shorter than that, splitting it is slower.

1. Measure the time to start a thread that does nothing and wait for it, about 2,000 times, and take the median
2. The break-even point is that time ÷ (1 − 1/number of threads). An input that takes less than this on one thread does not get faster by splitting
3. Switch at about 4 times the break-even point. Close to it, the gain is small and the noise is large
4. Add the sizes around the switch (−1, exact, +1) to the judge's cases

`ultra race` measures a program from start to exit, so differences on small inputs vanish behind the startup time. Add an argument that repeats the same input 10,000 times inside the program, and measure with that.

## How to split

- **Do not let the block size depend on the number of threads.** The last digits of a sum of floating-point numbers depend on the order of adding, so blocks of "total ÷ threads" give different answers on different machines. Always use the same block size (for example 4,096) and add the blocks' answers in order
- **Whichever thread is free takes the next job.** If jobs differ in length and you split them evenly, everyone waits for the slowest thread. Keep one counter (`fetch_add` on an `AtomicUsize`), and let a thread that finishes take the next number
- **Hand out the longest jobs first.** If a long job is left at the end, everyone waits for it
- **Put the results in the order of the jobs, not in the order they finish**
- Give each thread its own place to write (`chunks_mut`). When different threads write to small variables next to each other, it gets slow (`ultra lookup false sharing`)
- Take the number of threads from `std::thread::available_parallelism()`, and allow an argument or environment variable to lower it to 1

In Rust, `std::thread::scope` is enough. Only when jobs are so small that starting and waiting matters, try a pool that reuses threads as a candidate.

## Finding answers that change from run to run

1. Put `{threads}` in the candidate's `cmd`. `ultra race` runs it with 1, 2, 3, 7, the number of cores and twice that many threads, 3 times each, and disqualifies it if a single answer differs. For more runs, use `--check --repeat 200`
2. In the implementation broken on purpose, either put results in the order they finish, or forget the remainder that does not divide evenly
3. If you share data with `unsafe` or a C library, run it under Miri (a tool that checks how Rust executes, one instruction at a time)

```bash
rustup toolchain install nightly --component miri,rust-src
cargo +nightly miri test name_of_function                                # finds simultaneous access to the same place
MIRIFLAGS="-Zmiri-many-seeds" cargo +nightly miri test name_of_function  # tries 64 orders in which threads can advance
```

Miri is very slow and does badly with networking and calls to C, so use it only for tests with small inputs. With every one of these, "none found" does not prove "none there". If you wrote lock-free synchronization yourself, also use loom (a tool that runs the code many times, rearranging the ways it can advance). Sources: [Miri](https://github.com/rust-lang/miri), [loom](https://github.com/tokio-rs/loom)

## Measured (26 December 2026, virtual machine with 2 threads of an Intel Xeon at 2.1 GHz, Rust 1.101.0, range of 3 runs)

**Break-even**: starting one thread and waiting for it takes 35–37 microseconds. The calculated break-even point is about 72 microseconds, close to what was measured.

| Turn an RGB image into brightness | One thread | Speed with 2 threads |
|---|---|---|
| 64×36 | 2 µs | 0.06–0.07× |
| 160×90 | 13–25 µs | 0.3–0.6× |
| 320×180 | 56–77 µs | 0.9–1.2× |
| 640×360 | 223–335 µs | 1.1–1.6× |
| 3840×2160 | 8.3–8.5 ms | 1.4–1.9× |

**Handing out work**: 40 jobs of different length (the last one alone is 20% of the total) on 2 threads. The theoretical limit is 4.5 ms.

| One thread | First half and second half | Whoever is free takes the next | Longest first, whoever is free takes it |
|---|---|---|---|
| 9.0 ms | 5.3–5.5 | 5.7–5.9 | **4.6–4.8** |

With a long job at the end, "whoever is free takes the next" alone is slower than an even split. Sorted, it gets close to the limit.

**A sum of floating-point numbers** (1 million f32): split into 1, 2, 3 and 8 parts, it gave 499995.56, 500009.3, 500004.75 and 500004.47, all different. Split into blocks of 4,096 every time, it gave the same 500002.9 with 1, 2 and 3 threads.

**The judge**: for a job that works through 6 MB in blocks of 64 KB, 2 threads were 1.77 times as fast, and the same candidate on one thread made no difference. The broken implementation that puts results in the order they finish was caught in the first run with 2 threads.

**How easily mistakes are found**: a mistake that adds into the same place with `unsafe` never failed in 200 runs of an ordinary test, and Miri found it in one. The mistake of putting results in the order they finish was the reverse: it failed in 55 of 200 runs of an ordinary test, but in only 1 of 64 orders under Miri. Use both.
