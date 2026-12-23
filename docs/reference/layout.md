# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, the shape of the ground, potholes, puddles, goats, weather, client comfort, money, purchases, simulated days | No engine |
| `crates/game` | Bike, clients, uneven ground, street with bumps, potholes, puddles and goats, sky, rain, camera, input | Bevy, Avian, `crates/sim` |
| `crates/updater` | Desktop updates | Velopack |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web`, `Trunk.toml` | The page that hosts the browser version, its loading bar and messages, and how it is built | Trunk |
| `scripts` | The browser build's size check, and the version, date and commit on its page | Node |
| `docs/decisions` | Architecture decisions | Nothing |

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |
| `VERSION` | The version on the browser page: `local` by default, required when `CI` is set |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Down arrow or S | Brake, then reverse |
| Left and right arrows, or A and D | Steer |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |
| N, not in release builds | Skip to the next change of weather |
