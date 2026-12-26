# Where this comes from, and whether to adopt new languages and compilers

Write product code in a stable language such as Rust, and take only the ideas from the four projects below.

Written on 25 December 2026 after reading each repository. All of them move fast, so read the README, the LICENSE and the latest release again before you decide to use one.

## What this method took from them

| Origin | How it works there | How it is used here |
|---|---|---|
| Rattle (`skills/rattle/references/large.md`, `examples/zlib`) | A slow, short reference is the specification, and the fast implementation is proven to meet it. Guesswork such as search stays outside the proof, and only its result is checked. At the end, a bug is planted on purpose | The rules, the reference, the implementation broken on purpose |
| Blood (`AGENTS.md`, `docs/guide/perf.md`, `tools/`) | Measure before making it faster. Compare with stored records and rivals. Random tests with a fixed seed, and failures that can be reproduced. Baselines that stop only changes for the worse | A judge that alternates the runs, records, limits that only go down |
| Blood's CI (`.github/workflows/ci.yml`) | Picks the jobs to run from the changed files. Runs everything when it cannot decide. Pull requests only read stored results, and only the main branch writes them | `ultra ci`. It chooses by a key made from content, not by a list of files |
| Trust (release notes) | Shows checks that cannot be proven separately, as "checked at run time", and does not call them "proven" | A report that separates what was checked from what was not |
| whizzler (`docs/usage-and-store.md`, `docs/security-and-integrity.md`, `crates/whizzler-cargo-driver/src/keys`) | Reuses earlier results by keys made from content, replaces only the functions that changed, and builds everything if that fails. Stored data carries a hash, and at the slightest doubt it is rebuilt. Edits that keep size and modification time are part of the tests | Step 5, "First remove work that need not be done", and the judge's `{cache}` checks |

## May you use them?

| | What it is | License | Fit for products? |
|---|---|---|---|
| Rattle (anthropics/rattle) | A Rust-like language with proofs | Apache-2.0 | No. Its README says it is for research, not maintained and not for production. x86-64 Linux only |
| Blood (anomalyco/blood) | A new systems language with fast incremental checking and tests | MIT | Not yet. Its README says pre-alpha, no compatibility before 1.0, and known holes in the ownership checks. Cryptography and TLS are unaudited and not to be used in production. Windows is experimental |
| Trust (alabsystems/trust) | A compiler that adds proofs to Rust | PolyForm Noncommercial 1.0.0 | Not for work (commercial use needs a separate contract). The source is closed; the public repository holds only documentation and release notes |
| whizzler (WhizzleWhizzle/whizzler) | A Rust compiler without LLVM, and a shared cache | Apache-2.0 | Take the ideas, and wait with the program itself. Beta. The published numbers are the author's own. Protections such as stack protection are not implemented |

## Memory of apps with a screen

There is a report that memory dropped a lot when an app with a web screen (Tauri, Electron) was replaced by one that also draws its own screen. The main reason is probably that it no longer carries a browser component, so changing only the language will not give the same result. (This is a guess. Measure the browser component and the rest separately in your own app.) Before you switch, check text input for Japanese and similar languages, screen readers, stability on the systems you support, and the effort of the rewrite.
