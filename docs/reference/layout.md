# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, potholes, puddles, goats, client comfort, money, simulated days | No engine |
| `crates/game` | Bike, clients, street with bumps, potholes, puddles and goats, camera, input | Bevy, Avian, `crates/sim` |
| `crates/bench` | Frame time measurements of any scene: see [the bench](bench.md) | Bevy |
| `crates/updater` | Desktop updates | Velopack |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web/index.html`, `Trunk.toml` | The page that hosts the browser version, and how it is built | Trunk |
| `docs/decisions` | Architecture decisions | Nothing |

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |
| `bench` | Off | Adds `crates/bench` and the ride of `just bench`. No store build turns it on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |
| `BENSKIN_COMMIT` | The commit that a bench report names. `just bench` sets it |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Down arrow or S | Brake, then reverse |
| Left and right arrows, or A and D | Steer |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |
