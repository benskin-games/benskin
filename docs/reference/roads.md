# The roads

What covers a road comes from its `Street` in `crates/sim`. What the player sees comes from
`ground.wesl`, which draws each pixel of the ground, and from five photos of real ground.

## What covers a road

| Road | Rule | What the player sees |
|---|---|---|
| Paving stones | `Street::paving` | Interlocking stones of grey concrete, with the earth of the place in the joints and a row of concrete on each side. No line of paint |
| Good asphalt | `quality` above 0.85 | Lines of paint, polished wheel tracks, dust along the edges and a row of concrete on each side |
| A [highway](map.md#highways) between two towns | `Street::highway` | The same as good asphalt, everywhere and at any `quality` |
| Worn asphalt | `quality` about 0.4 | Patches with broken edges, small slabs with earth between them, squares of new tar |
| Earth | `quality` under 0.3 | The [earth of the place](soils.md), with wheel tracks, thin lines of tyres and pebbles |

The street of houses in the centre has paving stones. So do the street at `x` = 320 in the new
quarter and the small streets of the housing estate. Towns in Cameroon pave streets like this:
[Yaoundé](https://pridesoft.armp.cm/_lib/file/doc/0903/2023/04/18/C_YAOUNDE_II/DAO%20004(%20%20BIS%20)%20CAY%202.pdf)
and [Bonanjo](https://cameroon-tribune.cm/article.html/54377/fr.html/details_2) in Douala. The choice of
the streets is a guess.

Where a street of paving stones meets better asphalt, the asphalt goes on. Everywhere else, the
stones do.

## Pave a street

In a drawn town, name the quarter in `PAVED`. In another map, put the lane in `paved(...)`. The stones lie
along `x` and `z`, so this looks right on straight streets of a grid.

## The photos

The photos give the light, the height and the lean of the grain. The colours stay those of
`surface_color` and of `soil_look.rs`. So one photo of earth serves all kinds of soil.

| Layer | Photo | Repeats after |
|---|---|---|
| 0 | [Asphalt031](https://ambientcg.com/view?id=Asphalt031) | 2.3 m |
| 1 | [Asphalt021](https://ambientcg.com/view?id=Asphalt021), in small slabs | 2.9 m |
| 2 | [Red laterite with stones](https://polyhaven.com/a/red_laterite_soil_stones) | 2.1 m |
| 3 | [PavingStones072](https://ambientcg.com/view?id=PavingStones072) | 1.35 m |
| 4 | [Grass004](https://ambientcg.com/view?id=Grass004) | 1.5 m |

All five are free for any use (CC0). `scripts/pack_grounds.py` in `benskin-assets` packs them.

| Platform | Files | Memory |
|---|---|---:|
| Phone and browser | `*-512.png`, 4 MB in all | 7 MB |
| Computer | `*-1024.png`, 17 MB in all | 28 MB |

Until the photos are there, the ground shows its plain colours.

## No road changes in front of the bike

The bike rides on pieces of ground that exist only near it. Farther away, `view/ahead.rs` shows each road with
the same ruts and holes, in one mesh for each part of it. [The level](quality.md) says how far. Beyond that, one flat
mesh shows the whole town. A test rides with the turbo and checks that no road comes near without its ruts and holes.

The graphics chip draws each mesh by itself, so ground that is some way off shares meshes. All pieces
that show their flat look only are one mesh, and so are all parts of the map more than 300 m away. The
yards are in that second mesh too. Both have the same corners as the ground whose place they take, so the
player sees no change.
