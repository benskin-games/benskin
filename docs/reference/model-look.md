# The look of a model

The game gives every model the same light and the same finish. A new model gets them without any
work, as long as its file follows the rules below. The code is in `finish.rs`, `soup/finish.rs`,
`smooth.rs`, `round.rs`, `shade.rs` and `patch.rs`, in `crates/game/src/show`. The detail of the
houses is in `soup/dress` and `town_look/dress.rs`.

## What the game adds

The [level](quality.md) decides which details show.

| Detail | Shows on | Models |
|---|---|---|
| Soft light over round shapes, and sharp edges on boxes | Every level | All |
| Shade in corners, under roofs and at the foot of walls | Every level. Finer from Medium up | Buildings, stalls, trees, poles |
| A dark patch on the ground under it | Every level | All that stand on the street |
| Relief: rust on sheets, grain in wood, joints between bricks, blocks and tiles, stains and lost plaster on walls, and leaves | Medium and up | Buildings, stalls, trees, poles |
| Glass that shows the sky or the street | Every level | Buildings |
| Houses up close: see below | Medium and up | Buildings |
| Rounder shapes: more triangles, on round parts only | Strong and up | All |

The resource `ModelDetail` turns the relief and the rounder shapes on or off, whatever the level. The game draws the
relief with numbers, not with pictures: it takes no download and no memory.

## Houses up close

The files of the houses are simple, so that phones can draw them. From Medium up, the game adds the
detail when it loads a house. It finds the places by the shape and the colour of the boxes.

| The file has | The game adds |
|---|---|
| Thin grey or rusty boxes that slope | Ribs, a board and the ends of the beams under the edge, a board at each end |
| A dark upright box as large as a window | A frame, a sill, glass, and for some houses bars and a small concrete roof |
| A dark upright box as large as a door | A frame, a step, and for some houses a curtain or sliding glass |
| A painted upright box as large as a door | A frame, a handle and hinges |
| A narrow painted upright box | The slats of a shutter |
| Two long slopes of a closed roof | A cap over their edge |

`dress_of` in `town_look/dress.rs` says what each house gets: the kind of glass, bars, a curtain, a
meter, pipes, coolers, a dish. A house that it does not name gets only the detail of its roof.

## What a model file needs

| Rule | Why |
|---|---|
| Neighbours share the place of their corners | The game finds round shapes there. A gap stays a sharp edge |
| No side of a round part turns more than 50 degrees from the next one | A sharper turn stays an edge. Crowns of trees may turn further |
| A part with smooth normals in its file keeps them | The file may round what turns further, such as a fruit |
| Each part of a building is a closed shape of its own | The game finds out what each part is made of |
| Sheets are grey, or grey with some blue. Boards are brown and narrower than 60 cm. Leaves are green. Bricks and tiles are the red of burnt earth. Glass is the blue grey of `#7796a8` | The colour picks the relief |
| A sheet whose file has ribs gets rust, but no second set of ribs | The game counts its narrow sides |
| A window or a door is one box, not more than 15 cm thick, that stands out of the wall | The game finds it by its size |
| No light and no shade in the texture | The game adds both, and they move with the sun |

## How things stand

Nothing sinks into the ground, hangs in the air or goes through something else. `standing.rs` in
`crates/game/src/play` decides where each thing stands, and a test of the town measures all of them.

| What | How it stands |
|---|---|
| Parked and driving vehicles | On their four tyres, also on a speed bump. `VehicleKind::tyres` says where the tyres are. When you move an axle of a model, change it there too |
| Tables, goods, barriers, and what people keep beside a house | They lean with the ground |
| Houses, poles and signs | Upright. The ground is level where houses stand |
| Parts of one stall | Next to each other. Only the pole of a parasol may go through the middle of a table |

The test allows 10 cm between a foot and the ground, because the ground has bumps that a table cannot
follow. Plants are free: roots go into the earth, and leaves reach over fences.

## The test scene

`just showroom` photographs every model on one stage, and writes the pictures to `target/showroom`.

| Option | Effect |
|---|---|
| `--only bike,shop-0` | Only the models whose name holds one of these words |
| `--tier low` | The quality tier: `low`, `medium` or `high` |
| `--platform phone` | The platform whose tier it shows: `browser`, `phone` or `computer` |
| `--hours 12,18.3,21` | The hours of the day. When the last one is 19 or later, it adds a picture under a bulb |
| `--relief on`, `--relief off` | The relief, whatever the level |
| `--round on`, `--round off` | The rounder shapes, whatever the level |
| `--out <folder>` | Another folder for the pictures |

Before a model goes into the game, look at it at noon, at dusk, at night and under a bulb, with
`--tier low --platform browser` and with `--tier high`.
