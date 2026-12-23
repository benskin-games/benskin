# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, the shape of the ground, how a bike rides, other moto-taxis, a touch between two bikes, potholes, puddles, goats, weather, client comfort, money, purchases, simulated days | No engine |
| `crates/game` | Bike, clients, other moto-taxis, uneven ground, street with bumps, potholes, puddles and goats, wooden bench, model of the bike, sky, rain, camera, input, marks and hints for the thumbs, signs above the clients, light of day and night, lamps, texture limits of each tier | Bevy, Avian, `crates/sim`, `crates/streaming` |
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
| `BENSKIN_TIME` | The time the game starts at, such as `13:00`, on every platform without `--time`. A browser has no other way: `BENSKIN_TIME=13:00 just web` |
| `BENSKIN_COMMIT` | The commit that a bench report names. `just bench` sets it |
| `VERSION` | The version on the browser page: `local` by default, required when `CI` is set |

## Options

| Option | Effect |
|---|---|
| `--time 13:00` or `--time=13:00` | Starts the day at this time instead of 08:00 |

## Day and night

15 hours on the clock of the game are one working day of the rules. The game starts at 08:00, and
the clock stops at 22:00. From an earlier chosen time it also runs to 22:00. A later chosen time
stays.

| Time | Light |
|---|---|
| 07:00 to 17:00 | Day. Lamps are off |
| 17:00 to 19:00 | Sunset. The headlamp comes on by 18:00, the street lamps from 18:15 |
| 19:00 to 05:00 | Moonlit night |
| 05:00 to 07:00 | Dawn, the sunset the other way round |

Six lamp posts stand beside the road, and an arm holds each lamp over it. The headlamp and
the street lamps cast no shadow, and neither do the posts. `LightSettings` says how many
street lamps light at once.

The weather dims or strengthens the light of the hour, so rain at night is a darker night. The
sun or moon casts shadows only under a strong sun. The day of the weather counts its own time:
it starts dry at any hour of the clock, and goes on after the clock stops.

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

## On the screen

The game draws no button.

| What | When |
|---|---|
| A thin, light mark | Under each thumb that touches the screen |
| Hints for the thumbs | Until the player has steered, accelerated and braked, or has used the keyboard. They come back when the game starts again |
| The hint to swap the thumbs | Once, for three seconds, when the bike stops and the player knows the other gestures |
| A yellow exclamation mark | Above the head of each client who is not calm |
