# The town plan

This page says how the large town is divided, so that several people can build at the same time.
[The map](map.md) says how the streets work.

## Limits

| Limit | Value | Checked by |
|---|---|---|
| Size of one map | Under 2,000 m on each side. The town uses 1,960 m by 1,960 m | `map/tests/streets.rs` |
| Houses and objects in view on the lowest level | 14,000 triangles | `town_view/tests.rs` |
| Ground on the lowest level | 20,000 triangles, for the whole map together | `view/tests/shape.rs` |
| Time lost on the way around a police check | 32 to 48 seconds on average | `spots/tests.rs` |
| Crossings, bends and ends of streets | About 500, or the start of the game gets slow | Nothing yet |

The map is full: a new place takes the room of another one, or goes to another town.

## Who builds what

Each quarter has one file in `crates/sim/src/layout/quarters/`. Only its builder edits that file. The
streets that are there now are the least that a quarter needs to join the town.

| Quarter | File | Its ground | What makes it special |
|---|---|---|---|
| Hill | `hill.rs` | `x` -510 to -110, `z` -620 to -200 | Small houses close to each other, dark lanes, a small market |
| University | `campus.rs` | `x` -510 to -190, `z` -960 to -680 | Lecture halls, lawns, students in a hurry |
| Ministries | `ministries.rs` | `x` 90 to 550, `z` -620 to -200 | Large buildings, an avenue with a roundabout, guards |
| Factories | `industry.rs` | `x` 190 to 610, `z` -980 to -680 | Stores, a bottling works, trucks, the power station |
| Stadium | `stadium.rs` | `x` 350 to 730, `z` 200 to 560 | The stadium, bars, a small market |
| Plantations | `plantation.rs` | `x` -450 to -190, `z` 200 to 400 | Bananas, cocoa, the cattle market |
| Fishermen | `fishers.rs` | `x` 350 to 730, `z` 560 to 800 | A village, boats, the edge of a lake |

`trunk.rs` holds the large roads between them. Nobody changes it alone: every quarter depends on it.

## Rules for a quarter

- A quarter may add 100 ground triangles on the lowest level. One that needs more takes streets out.
- Keep the places where your streets meet the large roads. A test fails when a street hangs loose.
- Put a good road around the quarter, and a short lane in a bad state straight through it. The normal
  road of a client takes the good one, so a driver who knows the lane earns more.
- Every place needs two ways to it. A cable or a crash may close one.
- Give the quarter one landmark that shows from far away: a line in `map/landmark.rs`.
- To put a building at one spot, or plants in rows, write a list of `Standing` or of `Field` in the file
  of the quarter. Then name the list in `standing()` or `plants()` of `layout/quarters.rs`. The front of
  each building looks at a street less than 20 m away. Plants without room do not grow.
- Buildings that no quarter has yet need a `BuildingKind`. Send the model first, in its own pull
  request, so that the quarters only meet for a short time.

## Large power lines

The power comes from the factories, at 400, -830. It leaves at the steel frame in the yard of
transformers, near 388, -877, six metres above the ground. `Map::power_lines` has the lines, and
their poles follow these roads:

| Line | Its way |
|---|---|
| North | `x` = 400 from the factories to `z` = -1010, then to the bus station |
| Boulevard | `z` = -650, from the housing estate to the track in the west |
| Main | The main street, from the boulevard to the market |
| Axis | The heavy axis, then the road in the east down to the stadium |

Every other street takes its power from the nearest of these.

## Markets

`Map::markets` lists every place where a client with a load can wait:

- The large market, in the south.
- A small one on the hill, and another beside the stadium.
- The cattle market, in the plantations.

## Other towns

No map can grow over 2,000 metres, because one picture covers its ground, and some phones take no
larger one. So each town is a map of its own. The road to the others leaves at the toll, at 1160,
-1010. An old earth road also leads there.

| Map | What it is | About how long |
|---|---|---|
| Large town | This page | Up to 7 minutes from end to end |
| First road | Hills, coffee, villages beside the road, trucks | 4 km of bends |
| Mountain town, Nkongsamba | Cooler and greener, below a mountain, with a railway station | 1 km wide |
| Second road | High grassland, fog in the morning | 4 km of bends |
| Market town, Mbouda | A large weekly market, with cattle | 1 km wide |
| Forest village | Groups of houses a short walk apart, in thick forest. Its paths are 1 m wide at most, with grass on both sides, so only bikes and people get through | Its own road leaves the first road |

None of the others exists yet. The first step is to let the game change from one map to another
at the toll. Each map then has its own file.
