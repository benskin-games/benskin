---
status: accepted
date: 2026-12-24
decision-makers: Stephane Segning
---

# Give the game ports and adapters, in files of 400 lines at most

**Decision:** `crates/game` gets four folders: `ports`, `adapters`, `play` for what moves and `show`
for what the player sees and hears. No file of code is over 400 lines. The rules stay in `crates/sim`.
See [the layout](../reference/layout.md#ports-and-adapters).

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **Folders in `crates/game`** | Small moves, one area at a time; the other pull requests go on | A script must check who knows whom, not the compiler |
| One crate for each part | The compiler checks who knows whom | Every module moves at once, while over 30 pull requests change them |
| Only the limit of 400 lines | The least work | Small files that still know everything |
| Do nothing | No conflict | `view.rs` has 1,717 lines, and 11 open pull requests change it |

Chosen because the maintainer asked for ports, adapters and 400 lines, and the work on the game goes on
meanwhile.

## Consequences

* Good: a test gives the game a store in memory, and no device.
* Good: two changes meet less often in the same file.
* Bad: for some weeks, the code has two shapes.
* An open pull request that changes a long file lands before the file is split.
* A new port, or a new kind of folder, needs a new decision.

## Confirmation

`just lengths` fails on a file over 400 lines. `scripts/long-files.txt` names the old ones, and gets
shorter. A check that `play` never uses `show` comes with the first folder.
