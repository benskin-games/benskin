# The checks on GitHub

A check runs only when a changed file is one that it reads. `scripts/changed.mjs` holds the rules, and
its first line of output names the files that decided.

| Check | Runs for a change of | Leaves out |
|---|---|---|
| `check`, the quick part: texts, file lengths, parts of the game, scripts | Any file | Nothing |
| `check`, the Rust part: format, lint, tests, simulated days | Any file that Rust builds, tests or reads, such as `crates`, `data`, `Cargo.toml` or [the budgets](budgets.md) | Texts, `site`, `web`, `android`, scripts, other workflows |
| `ride`, on [the bench](bench.md) | Any file that can change a frame or its limits | The same, and also tests, `crates/updater` and `crates/bake` |
| `update`, on Windows and Linux | The updater, the start of the game, `Cargo.toml` and what builds the packages | Everything else |

A kind of file that no rule names starts the first three. The `justfile` starts a check only when one of
the recipes of that check changed.

## What GitHub shows

| Shown | Meaning |
|---|---|
| `rust 1` to `rust 4` | The Rust part, shared between four computers. `check` waits for all of them |
| `check` green after about a minute | No file for the Rust part changed. The page of the run says so |
| `ride` skipped, `ride-needed` green | No file of the ride changed |
| `ride` skipped, `ride-needed` skipped | The pull request is a draft. "Ready for review" starts the ride |
| `ride` missing | GitHub has not started the workflow, or the branch conflicts with `main` |

`update` and `update-needed` work the same way. GitHub counts a skipped check as passed.

## How the tests are shared

`just test-part 1 4` runs the first of four parts. `scripts/test-part.mjs` takes the list of tests from
Cargo, so a new file in `tests` needs no change there. It gives the slowest ones out first. When one part
takes much longer than the others, correct the seconds in that script.

## The saved build

Each run starts from a saved build of Bevy and the other dependencies, so that it builds only our own
crates. It holds `Cargo.lock` too, so every run of a week uses the same versions. `scripts/kept-build.sh`
says why.

The `save-build` workflow saves one build for `check` and one for `ride`, without running a test. It runs
on `main` when the root `Cargo.toml`, the `Cargo.toml` of a crate or `vendor` changed, and each evening
for the day after. Until it ends, each part of `check` builds Bevy itself and takes 20 to 28 minutes. To
save a build at once, start `save-build` by hand on `main`. It stops early when the build is there.

## On `main` and at night

On `main`, the Rust part looks at every file that changed since the last green run there. A change of a
text after a red run therefore stays red until someone repairs it. `ride` runs every night and `update`
every Monday, whatever changed.
