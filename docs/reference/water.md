# Rivers, the sea, bridges and the quay

This page says where water lies in the large town, what it does to the player, and how to add more.
The rules are in `crates/sim/src/water.rs`, and the places in `crates/sim/src/layout/waters.rs`.

## The rivers

Nobody knows where the rivers start. All of them end in the sea, in the south.

| River | Width | Depth | Its way |
|---|---|---|---|
| Large | 10 m | 3.2 m, too deep | Down the west of the town, about `x` = -530, then past the plantations |
| Brook | 2 m | 0.35 m. One walks or rides through it | Between the hill and the old quarter. It joins the large river at -527, -205 |
| Narrow | 2 m | 2.2 m, too deep | Down the east of the town, past the stadium |

The coast goes along the whole south, about `z` = 700 to 750. Its beach is 9 metres wide, with pale
sand like the one of Kribi. The sea is as deep as a person about 7 metres out.

All water is level, 0.8 m under the ground. That keeps the shape of the ground simple, and a mirror
for the water needs one height only.

## The bridges

`Waters::with_bridges` builds a bridge wherever a street crosses a river, so nobody places them by
hand. The street decides what it is made of:

| Street | Bridge | Width between the rails |
|---|---|---|
| Quality under 0.3 | Planks on wooden posts | 3.8 m |
| Quality from 0.3 to 0.6, or paving stones | Paving stones on arches of stone | 6.8 m |
| Quality from 0.6 | Asphalt on beams of concrete | 9.2 m |

`PAVED` names a place that has a bridge of paving stones whatever its street is. Rails are walls for a
bike. A narrow bridge of planks for a path of 1 m has its own models, `building-bridge-path` and
`building-bridge-path-long`, which the large town does not use.

## The quay

The port has a quay of 100 by 27 m: `QUAYS` in `layout/waters.rs`. It is level ground over the beach and
the sea, with a wall at three sides. An edge on the wall stops a bike. Its back must lie on dry land,
and at least 0.5 m of water must be in front of it.

A ship of 77 m lies beside it. The bike cannot get on board. Only something whose middle is on the
quay may stand there, such as the large crane, whose arm reaches over the ship.

## What water does to the player

- **Water up to 0.6 m** slows a fast bike down to about 4 metres per second. It splashes.
- **Deeper water** takes the bike or the walker. After 1.6 seconds, the player is back on the last
  safe place, turned around. It costs nothing.

`crates/game/src/play/deep_water.rs` does this.
Thieves and clients who flee do not look at the water yet: they may walk through a river bed.

## How it is drawn

| File in `crates/game/src/` | What it does |
|---|---|
| `play/ground/banks.rs` | What the bike touches: the banks, the beds, the roads and rails of bridges |
| `play/ground/quays.rs` | The quay, its edge and the ship: what the bike touches |
| `show/town_view/quays.rs` | The pieces of the wall, and the model of the ship |
| `show/banks_view.rs` | The banks and the water in parts of 120 m, with a simple copy from far |
| `show/open_water.wesl` | The brown river that flows, the sea, its foam, the wet sand |
| `show/town_look/bridges.rs` | Which model a bridge has |
| `show/mini_map/waters.rs` | Water and beach on the small map |

Banks and water have [their own limit](town-plan.md#limits) of triangles.

## To add a river

1. Add its points to `layout/waters.rs`, and a `River::through` to `waters`. Its last point lies in
   the sea or on another river.
2. The map needs ground under it. Where there is none, add an area to `OPEN`. No two areas overlap.
3. A river that a bike rides through needs a gentle bank: 3.7 m wide for the brook. On a bank of
   2.6 m, the bike did not get out again.
4. Keep 1.5 m between the bank and each building. The map leaves out what stands in the water.
5. Run `cargo test -p benskin-sim`. The tests check that rivers stay on the ground, end in the sea, and
   that no street turns off on a bridge.
