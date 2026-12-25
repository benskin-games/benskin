---
status: proposed
date: 2026-12-25
decision-makers: Stephane Segning
---

# Load each model when the player comes near

**Decision:** The game loads each model of the town when the player comes near the first thing that
shows it. A phone lets it go when they are far from the last one. In the far town, plain houses stand
in for the models that are not there yet. See [the reference](../reference/loading.md).

The game loaded every model before the ride. Seven more quarters, two more towns and a forest village are
on their way, and a phone with 4 GB of RAM has 800 MB for the game.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **Each model by its distance** | The map already says where everything stands, so a quarter needs no list; works behind a gate too | The far town is joined again when models come |
| One pack for each quarter | One request for each quarter | Quarters share most models, so packs hold the same files, or someone keeps a list by hand |
| Everything at the start, with simpler models | No code | The maintainer wants more detail, not less |

## Consequences

* Good: a new quarter adds nothing to the first load, unless it stands near the start.
* Bad: joining the far town again costs time during the ride. Browsers do it in steps of 3 ms.
* Bad: on a very slow network, the player sees plain houses for a while.

## Confirmation

`near.rs`, `far.rs` and `tests.rs` in `show/town_view` test when a model comes and what stands in for it.
`just size` checks the first load.
