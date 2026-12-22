# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, potholes, puddles, goats, client comfort, money, simulated days | No engine |
| `crates/game` | Bike, clients, street with bumps, potholes, puddles and goats, bench, camera, input | Bevy, Avian, `crates/sim` |
| `crates/game/assets` | The clean models, and `SOURCES.txt`: where each one comes from | `benskin-assets` |
| `crates/updater` | Desktop updates | Velopack |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web/index.html`, `Trunk.toml` | The page that hosts the browser version, and how it is built | Trunk |
| `docs/decisions` | Architecture decisions | Nothing |

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Down arrow or S | Brake, then reverse |
| Left and right arrows, or A and D | Steer |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |
