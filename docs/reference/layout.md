# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, the shape of the ground, how a bike rides, other moto-taxis, a touch between two bikes, potholes, puddles, goats, weather, client comfort, money, clients who flee, purchases, simulated days | No engine |
| `crates/game` | Bike, clients who get on, pay or flee, the purse and the kiosk, other moto-taxis, uneven ground, street with bumps, potholes, puddles and goats, wooden bench, model of the bike and how it moves, sky, rain, camera, input, marks and hints for the thumbs, signs above the clients, texture limits of each tier | Bevy, Avian, `crates/sim`, `crates/streaming` |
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
| F2 | Swap what the left and right thumbs do, until the game closes. No menu has this option yet |
| Both thumbs, slid together until they nearly touch, when the bike has stopped | The same swap |
| Both thumbs, landed together and at rest, when the bike has stopped | The bike waits one second, or as long as the hint to swap shows, then accelerates |
| 1, 2, 3 | Pick the low, medium or high [quality tier](quality.md) |
| F1 | Go to the next quality tier |

## On the screen

The game draws no button.

| What | When |
|---|---|
| A thin, light mark | Under each thumb that touches the screen |
| Hints for the thumbs | Until the player has steered, accelerated and braked, or has used the keyboard. They come back when the game starts again |
| The hint to swap the thumbs | Once, for three seconds, when the bike stops and the player knows the other gestures |
| A yellow exclamation mark | Above the head of each client who is not calm |
| A client who leans out of the bike | For three seconds or more before they can jump off with the fare |
| A yellow coin | Beside a client who is there and pays at the next stop. Above a client who fled, while the player can still catch them |
| Cash in yellow, which a thief could take, and mobile money in cream | At the top, for two seconds when the money changes, and while the bike has stopped |
| The last change of the money | Under both amounts, for two seconds |
