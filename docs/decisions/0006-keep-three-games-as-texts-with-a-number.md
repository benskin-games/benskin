---
status: proposed
date: 2026-12-25
decision-makers: Stephane Segning
---

# Keep three games as texts with a number

**Decision:** The game keeps three saved games. The first one keeps the names that players already have,
such as `savings`. The others add their number, such as `savings-2`. A text called `games` says which one
the player played last. See [the reference](../reference/layout.md#what-the-game-keeps-between-two-starts).

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **One text for each part of each game** | Nobody loses a game; no text changes its format; works in a file and in a browser | Up to twelve small texts |
| One text for each whole game | One thing to copy or to delete | Moves the money of each player into a new format once |
| Any number of games | No game must go away | A list to scroll on a phone; the port would need a list of names |

Chosen because the money of the players stays where it is.

## Consequences

* Good: an older version of the game still opens the first game.
* Good: a part of the game reads and writes its text without knowing which game is open.
* Bad: a fourth game needs the place of another one. The game asks first.
* New state that belongs to one game must join `Kept` in `play/games.rs`, or all the games share it.

## Confirmation

`cargo test -p benskin --test games` starts the game from texts of each kind and checks that a new game
leaves the others as they were.
