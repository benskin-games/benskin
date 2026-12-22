---
status: proposed
date: 2026-12-22
decision-makers: Stephane Segning
---

# Use Bevy and Avian for the game

**Decision:** The game is written in Rust with Bevy 0.20 and Avian 0.8 physics. The versions
stay fixed until launch.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **Bevy and Avian** | Everything is text that agents can write and review; runs in a browser and on phones; free CI machines can build it | The bike's handling is ours to write; each version breaks the last |
| Unreal Engine | Mature physics and vehicles | Binary assets that agents cannot review; no browser export; the engine cannot sit in a public pipeline |
| Godot with Rust | Light, open, text scenes | Two languages at the border; less of the game in Rust |

Chosen because agents do most of the work, and in Bevy all of that work can be reviewed.

## Consequences

* Good: a pull request shows every change to the game.
* Bad: two weeks go to the feel of the bike before any art.
* If gate 1 fails on the reference phone, a new ADR moves the game to Godot.

## Confirmation

Gate 1: a grey-box ride with a chase holds 30 frames per second on the reference phone.
