# The look of a model

The game gives every model the same light and the same finish. A new model gets them without any
work, as long as its file follows the rules below. The code is in `finish.rs`, `soup/finish.rs`,
`smooth.rs`, `round.rs`, `shade.rs` and `patch.rs`, in `crates/game/src/show`.

## What the game adds

The [level](quality.md) decides which details show.

| Detail | Shows on | Models |
|---|---|---|
| Soft light over round shapes, and sharp edges on boxes | Every level | All |
| Shade in corners, under roofs and at the foot of walls | Every level. Finer from Medium up | Buildings, stalls, trees, poles |
| A dark patch on the ground under it | Every level | All that stand on the street |
| Relief: ribs and rust on sheets, grain in wood, stains on walls and concrete, and leaves | Medium and up | Buildings, stalls, trees, poles |
| Rounder shapes: more triangles, on round parts only | Strong and up | All |

The resource `ModelDetail` turns the last two on or off, whatever the level. The game draws the
relief with numbers, not with pictures: it takes no download and no memory.

## What a model file needs

| Rule | Why |
|---|---|
| Neighbours share the place of their corners | The game finds round shapes there. A gap stays a sharp edge |
| No side of a round part turns more than 50 degrees from the next one | A sharper turn stays an edge. Crowns of trees may turn further |
| A part with smooth normals in its file keeps them | The file may round what turns further, such as a fruit |
| Each part of a building is a closed shape of its own | The game finds out what each part is made of |
| Sheets are grey, or grey with some blue. Boards are brown and narrower than 60 cm. Leaves are green. A sheet whose file has ribs gets rust, but no second set of ribs | The colour picks the relief |
| No light and no shade in the texture | The game adds both, and they move with the sun |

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
