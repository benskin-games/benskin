# Agent guide: Benskin

`CLAUDE.md` is a symlink to this file. Edit `AGENTS.md` only.

Benskin is a moto-taxi game in Rust, with Bevy and Avian, for phones, browsers and
computers. The rules of the game live in `crates/sim`, without the engine.

## How we work

This repository follows AA-SSDLC. Run `just setup` to install the skills, then load
`aa-ssdlc` before any change. Load `benskin-encounters` for encounters or money, and
`rust-best-practices` for Rust.

Rules of this repository that override the skills:

1. No build output enters git: no build, lock file or installed skill, even where
   `aa-ssdlc` says to commit it. Pin direct dependencies to an exact version.
2. `crates/sim` never depends on Bevy. `crates/game` calls a rule and never copies it.
3. Every amount of money is in `data/tariffs.toml`. Only a person sets `calibrated = true`.
4. Store builds never turn on the `self-update` feature.
5. The game holds 60 frames per second. [The budgets](docs/reference/budgets.md) are limits,
   not goals.
6. A change to money, updates or workflows is high tier.
7. A file of code has 400 lines at most. The game has
   [ports and adapters](docs/reference/layout.md#ports-and-adapters).

## Commands

- `just check`: what CI runs.
- `just play`: play on this computer.
- `just demo`: [start at one thing to try](docs/how-to/try-one-thing.md).
- `just ride 5000`: compare how simulated riders earn.
- [Layout](docs/reference/layout.md)
