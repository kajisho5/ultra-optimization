# Working in Rust

## Move only the heavy computing out of Python or Node

- First make a candidate that improves the algorithm in the current language. If that is enough, do not move
- Move only parts whose input is a run of bytes or numbers, and whose answer can be returned as bytes or numbers. If you call it item by item, the handover takes longer than the work
- Use the original Python or Node code as the reference, and enter the Rust executable as a candidate. Include text handling (upper and lower case, line endings, broken UTF-8), integer overflow, rounding, and the order of equal items in a sort in the cases. Answers tend to differ between languages there
- Startup time counts too. If short jobs are called many times, measure them called that way

## Shorten the round

The time from an edit to a verdict decides how many ideas you can try. Measure one round before you start, and shorten its longest part.

- Find type errors first, with `cargo check`
- While you only look at the answers, build with settings that redo only what changed. When you measure speed, and for the `--check` that decides whether to take a change, always build again with the real settings

```bash
CARGO_TARGET_DIR=target/try cargo build --release \
  --config profile.release.incremental=true --config profile.release.codegen-units=256
```

- Skip checks that passed with `ultra ci` ([ci.md](ci.md))
- Try existing tools as well: [sccache](https://github.com/mozilla/sccache) reuses build results, [cargo-nextest](https://nexte.st) runs tests side by side, [mold](https://github.com/rui314/mold) links quickly. Measure before and after, and remove whatever does not make it shorter

Measured after one edit in 70,000 lines of Rust (26 December 2026, virtual machine with 2 threads, Rust 1.101.0, 3 runs each): 24–25 seconds with the real settings, 2.0–2.1 with the settings above, 0.4–0.5 for `cargo check`. With the settings above, only the very first build gets longer, from 48 to 77 seconds.

## Try build settings without editing files

Treat settings as just another candidate. With separate output folders, they can race side by side.

```bash
CARGO_TARGET_DIR=target/base cargo build --release

CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
  CARGO_TARGET_DIR=target/lto cargo build --release
```

PGO (optimization based on a recording of a real run) takes three steps, after `rustup component add llvm-tools`.

```bash
RUSTFLAGS="-Cprofile-generate=$PWD/prof" CARGO_TARGET_DIR=target/gen cargo build --release
target/gen/release/APP TRAINING_INPUT        # not the input you measure with
"$(rustc --print sysroot)"/lib/rustlib/*/bin/llvm-profdata merge -o app.profdata prof
RUSTFLAGS="-Cprofile-use=$PWD/app.profdata" CARGO_TARGET_DIR=target/pgo cargo build --release
```

`-Ctarget-cpu=x86-64-v3` is easy, but the program will not start on a PC without AVX2. For anything you ship, check with `is_x86_feature_detected!` and switch only the functions marked `#[target_feature]`. For ARM (Apple Silicon), write a separate one for `aarch64`.

## Measurements (25 December 2026, virtual machine with 2 threads of an Intel Xeon at 2.1 GHz, Rust 1.100.1)

The numbers are a guide. They change with the machine and the code, so always measure for yourself.

**An own video and audio engine (about 45,000 lines, median of 7 rounds, all outputs identical).** Speed with the current settings as 1.00.

| Work | LTO + 1 codegen unit | plus PGO | first column plus AVX2 |
|---|---|---|---|
| Decode H.264 (1080p, 20 s) | 0.99 | **0.94** | 1.06 |
| Decode H.264 (one keyframe, 10 s) | 1.02 | **0.88** | 1.09 |
| Take out one frame from the middle | 1.01 | **0.83** | 1.06 |
| Decode AAC (5 min) | 1.00 | 1.05 | 1.10 |
| Decode MP3 (5 min) | 0.98 | 1.06 | 1.06 |
| Measure loudness (5 min) | 1.08 | 1.07 | 1.13 |
| Detect silence (5 min) | 1.89 | 1.81 | 2.76 |

The executables shrank from 16.8 MB to 13.2 MB in total. What this shows: settings alone mostly speed up simple loops, and PGO makes things slower when the training input differs from the real one.

**An own zlib compressor (level 9; the rule was not one byte different from the original zlib 1.3; 23 cases)**

| Candidate | Change added | Screen image (6.2 MB) | Text data (2.6 MB) | Verdict |
|---|---|---|---|---|
| Reference | The original code | 1.00 | 1.00 | |
| v1 | Count the length of a match 8 bytes at a time | 1.22 | 1.03 | kept |
| v2 | Tables from `usize` to `u16`, so a quarter of the memory is touched | 1.30 | 1.69 | kept |
| v3 | Compare 2 bytes at a time when sifting, and use fixed-length arrays for the tables to drop bounds checks | 1.54 | 1.91 | kept |
| v4 | Write bits 4 bytes at a time | no difference | no difference | dropped |

v3 has no `unsafe`, and its ratio to the original in C is 1.01 and 0.94.

## What usually helps

- In a loop over indexes, fix the length first with `let w: &[u8; N] = slice.try_into().unwrap();`, and the bounds checks tend to disappear
- Compare 8 bytes at a time with `u64::from_le_bytes`, and find where they differ with `trailing_zeros() / 8`
- Go through a table in the order it is laid out in memory. For the same sum over a 4096×4096 table, going along the rows took 3–8 ms and going down the columns 108–122 ms
- Reduce the number of items before the heavy step. Picking 1% of a million items and sorting them was 27–33 times as fast as sorting first and picking after
- For threads, use `std::thread::scope`. [parallel.md](parallel.md) tells you how to find the break-even point, and how to find answers that change

## When you use unsafe

Even if every answer is right, the code may be reading or writing outside its bounds. Build the same code with AddressSanitizer (which stops the program when it touches the outside), and enter it in the race as another candidate.

```bash
rustup toolchain install nightly
RUSTFLAGS=-Zsanitizer=address CARGO_TARGET_DIR=target/asan \
  cargo +nightly build --release --target "$(rustc -vV | sed -n 's/^host: //p')"
```

- Add the executable from `target/asan/<target>/release/` as an `[[entry]]`, and run `--check`. It is slower, so do not compare its speed
- `debug-assertions = true` alone did not find a mistake that reads past the end straight from a pointer (measured in [relay.md](relay.md))
- It works on Linux, macOS and Windows on x64. For mistakes with threads, use Miri ([parallel.md](parallel.md))

## Where to put the reference and the tests

Put the reference in `#[cfg(test)] mod reference;`. For random numbers without a crate, this is enough.

```rust
fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
```

When a test fails, print the seed and the length of the input, and keep a shortened input as an ordinary test.

## Kani (a proof tool that checks every input)

- It fits small functions of fixed length (converting numbers, computing boundaries, reading and writing bits). It also shows that there is no overflow, no access out of range and no panic
- It does not fit long loops, 128-bit division, long sums of floating-point numbers, or threads
- When you add a proof, make sure that it fails on code with a deliberate mistake before you count it
- `kani::assume` is a restriction, "holds only in this range", so say so in a comment
