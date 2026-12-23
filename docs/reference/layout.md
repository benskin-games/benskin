# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, the shape of the ground, potholes, puddles, goats, weather, client comfort, money, purchases, simulated days | No engine |
| `crates/game` | Bike, clients, uneven ground, street with bumps, potholes, puddles and goats, wooden bench, model of the bike, sky, rain, camera, input, texture limits of each tier | Bevy, Avian, `crates/sim`, `crates/streaming` |
| `crates/game/assets` | The clean models, and `SOURCES.txt`: where each one comes from | `benskin-assets` |
| `crates/streaming` | [Texture streaming](texture-streaming.md), and what is near the viewer. Knows nothing about Benskin | Bevy |
| `crates/bake` | The tool that turns each texture into every size, with BC7 and ETC2 encoders | Bevy, for PNG and KTX2 |
| `crates/bench` | Frame time measurements of any 3D scene: see [the bench](bench.md) | Bevy |
| `crates/updater` | Desktop updates | Velopack |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web`, `Trunk.toml` | The page that hosts the browser version, its loading bar and messages, and how it is built | Trunk |
| `scripts` | The checks of the browser build's size and of the models' source file, the comparison of two bench reports, and the version, date and commit on its page | Node |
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
| `VERSION` | The version on the browser page: `local` by default, required when `CI` is set |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Down arrow or S | Brake. Once the bike has stopped, hold to reverse slowly |
| Left and right arrows, or A and D | Steer |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |
| Right thumb, slid down | Brake. Once the bike has stopped, hold to reverse slowly |
| N, not in release builds | Skip to the next change of weather |
