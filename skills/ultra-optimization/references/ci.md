# CI that does not rerun what passed

For each check, make a key from everything that can change its result (the command, the content of the files involved, tool versions, environment variables, the OS), and record it **only when the check passes**. When the same key comes up again, do not run the check; say that the earlier pass is used.

- After a failure, everything that passed stays on record. Fix it and run again, and only the failed and the missing checks run
- After a one-line fix, only the checks that depend on that line run
- Undo a change, and the earlier pass is good again

The bundled `ultra ci` does this. `ultra ci --help` shows how to write the settings.

## Steps

0. Run `ultra count -- <the build or test command>` once. A cache per check cannot help if one check builds the same thing nine times. Build it once and share it, but only between users that really need the same thing (same settings, same names in the output)
1. Time your CI, and separate preparation (such as installing dependencies) from checks. Move the biggest into `ci.toml` first
2. In `files`, list every file the check reads. When in doubt, leave `files` out (it then means the whole repository)
3. Run `ultra ci ci.toml` once, then `ultra ci ci.toml --strict`. That runs each check in a folder that holds only the files you listed, so **a forgotten file makes it fail**. Without this, a forgotten file means a broken check is reported as an earlier pass
4. Test whether the checks are too lenient. For each check, break one place in its `files` on purpose, and watch it run and fail
5. Replace the workflow with the one below, and compare the time before and after under the same conditions

Put slow preparation in `before`, not in the workflow. If no check has to run, the preparation is skipped too.

## GitHub Actions

Save this as `check.yml`. If you use another name, change the file name inside `same` as well.

```yaml
on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read
  actions: read   # to read earlier passes

defaults:
  run:
    shell: bash

jobs:
  same:   # if main got exactly what passed in the pull request, do not run it again
    if: github.event_name == 'push' && github.run_attempt == 1
    runs-on: ubuntu-latest
    outputs:
      passed: ${{ steps.look.outputs.passed }}
    steps:
      - id: look
        env:
          GH_TOKEN: ${{ github.token }}
          TREE: ${{ github.event.head_commit.tree_id }}
          BEFORE: ${{ github.event.before }}
        run: |
          at="repos/$GITHUB_REPOSITORY"
          head=$(gh api "$at/actions/workflows/check.yml/runs?event=pull_request&status=success&per_page=100" --jq "
            [.workflow_runs[] | select(.head_commit.tree_id == \"$TREE\" and .head_repository.full_name == \"$GITHUB_REPOSITORY\")][0].head_sha // empty") || true
          # if the pull request contained all of the previous main, its checks saw the same content
          behind=$([ -z "$head" ] || gh api "$at/compare/$BEFORE...$head" --jq .behind_by) || true
          [ "$behind" != 0 ] || echo passed=true >> "$GITHUB_OUTPUT"

  check:
    needs: same
    if: ${{ !cancelled() && needs.same.outputs.passed != 'true' }}
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - name: Get ultra
        env:
          GH_TOKEN: ${{ github.token }}
          VERSION: 0.4.0
        run: |
          case "$RUNNER_OS" in Linux) os=linux ;; macOS) os=macos ;; Windows) os=windows exe=.exe ;; esac
          file="ultra-$os-$(echo "$RUNNER_ARCH" | tr A-Z a-z)${exe:-}"
          dir="$RUNNER_TEMP/ultra" && mkdir -p "$dir" && cd "$dir"
          gh release download "v$VERSION" --repo kajisho5/ultra-optimization --pattern "$file" --pattern SHA256SUMS
          grep " $file\$" SHA256SUMS | if command -v sha256sum > /dev/null; then sha256sum -c -; else shasum -a 256 -c -; fi
          mv "$file" "ultra${exe:-}" && chmod +x "ultra${exe:-}"
          if [ "$RUNNER_OS" = Windows ]; then cygpath -w "$dir"; else echo "$dir"; fi >> "$GITHUB_PATH"

      - env:
          GH_TOKEN: ${{ github.token }}
        run: |
          run=$(gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=passed-${{ matrix.os }}&per_page=100" --jq '
            [.artifacts[] | select((.expired | not) and .workflow_run.head_repository_id == .workflow_run.repository_id)][0].workflow_run.id // empty') || true
          [ -z "$run" ] || gh run download "$run" --name "passed-${{ matrix.os }}" --dir .ultra || rm -rf .ultra
      - run: ultra ci ci.toml ${{ github.event_name == 'push' && github.run_attempt == 1 && '--all' || '' }}
      - uses: actions/upload-artifact@v7
        if: always()   # after a failure, keep what passed so far
        with:
          name: passed-${{ matrix.os }}
          path: .ultra
          include-hidden-files: true
          overwrite: true
```

- **In a pull request**, only the checks that changed or did not pass before are run.
- **On main**, nothing runs if the content is byte for byte what passed in the pull request. If it differs (a direct push, or another pull request went in first), `--all` runs everything.
- Whether the content is the same is decided by the git tree, a hash made from all files. It includes the workflow and `ci.toml`, so a change to how checks are chosen makes them run too. If GitHub does not answer, everything runs.
- Start jobs that follow the checks (release, publish) with `needs: [same, check]` and `if: ${{ !cancelled() && (needs.same.outputs.passed == 'true' || needs.check.result == 'success') }}`.
- The records are kept in an artifact, not in `actions/cache`. What a pull request writes to the cache cannot be read by other pull requests or by main ([GitHub's rules](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching)). The keys are made from content, so a pass from any branch is safe to use.
- Records and passes from pull requests out of forks are not used, so that strangers cannot fake a pass.
- Records disappear after 90 days. That only means running the checks again.
- `--all` now runs less often. If you also want to notice when something stops passing because the machines were updated, run `--all` once a week.

Use the same `ultra ci ci.toml` on your own machine and while agents work. It waits while a race is being timed.

## Order

- **What fails early goes first.** `ultra ci` runs the checks that failed last time, then new ones, then those that finished quickest. While you are fixing something, `--stop` ends the run at the first failure
- **With several machines, split the longest check.** The total can never be shorter than the longest one. Hand out the rest from the longest down, to whichever machine is free
- Combine the required checks (those that protect a branch) into one. If a skipped check is required, the pull request waits for it forever

## Checks you must not skip

Those whose result changes for reasons outside the repository: answers from the network, dead links, vulnerabilities in dependencies, dates, chance.

For a check that should run at least once a day, put the date into the key: `with = [["date", "+%F"]]`.

For checks on a built executable, use the content of the executable instead of the source, and you can skip those whose result did not change even after a shared part was edited: `with = [["sha256sum", "target/release/app"]]`. First make sure that the same source builds the same executable.

## Where it comes from

Blood's CI picks the jobs to run from the list of changed files, and runs everything if there is the slightest doubt. Pull requests only read the stored results; only the main line writes them. whizzler reuses earlier results by keys made from content. `ultra ci` combines the two. Because it goes by content and not by a list of files, it also helps on the second push to a pull request and on a rerun after a failure.

## Measured (26 December 2026, the ultra-optimization repository)

On a virtual machine with 2 threads, running all four checks takes 16.0 seconds, and running them again without a change takes 0.3. With one byte of a picture changed, only the two picture checks ran and one failed. With the byte restored, all four used the earlier pass.

One run on GitHub Actions, from the start of the job to its end:

| | Before (always everything) | Pull request that changes only documentation | Pull request that changes the tool |
|---|---|---|---|
| Ubuntu | 26 s | **12 s** | 30 s |
| macOS | 37–51 s | **11 s** | 46 s |
| Windows | 51–55 s | **18 s** | 51 s |

**Skipping checks does not remove the wait for a machine.** In a pull request on the same day, it took 18 minutes until a Mac was free, and 56 seconds to run the checks. Starting again on main means the same wait again. If the content is the same, it is better not to start the job at all.

It does not get faster when you change a file that most checks depend on. It helps in repositories where many checks have nothing to do with what you changed, and on reruns after a failure. When one test failed, the next run started with that test and skipped the picture checks that had passed.

Tried on another repository: in one with 41 Rust tools, one tool was fixed and everything rebuilt, and only that one executable had changed. With the executable as the key, the checks of the other 40 could be skipped. After a change to a shared part, more would change (not measured).
