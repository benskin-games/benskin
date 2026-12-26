# The kinds of ground

Each quarter of a map names the earth it stands on, so one town can have several. The ground, the
mud and the dust behind the wheels take their colours from it.

| `Soil` | What it looks like | In the rain | Where it is found |
|---|---|---|---|
| `Laterite` | Red earth full of small rusty stones | Dark red-brown | Hills of [Yaoundé](https://horizon.documentation.ird.fr/exl-doc/pleins_textes/pleins_textes_5/b_fdi_14-15/17999.pdf) |
| `RedClay` | Deep red, smooth, few stones, fine cracks | Red and slippery | [Under the laterite](https://comptes-rendus.academie-sciences.fr/geoscience/item/10.1016/j.crte.2004.03.019.pdf), where someone cut into a hill. Also the [plateau](https://core.ac.uk/download/39890329.pdf) around Mbouda |
| `ValleyClay` | Grey-brown, cracked, with rusty spots | Dark grey | [Valley bottoms](https://comptes-rendus.academie-sciences.fr/geoscience/item/10.1016/j.crte.2004.03.019.pdf) between the hills |
| `CoastSand` | Yellow-brown sand with a little clay | Brown | [Douala](https://core.ac.uk/download/39891034.pdf) |
| `Volcanic` | Dark brown, crumbly, with blocks of lava | Nearly black | [Nkongsamba](https://core.ac.uk/download/39891034.pdf), and older lava around Buea |
| `BlackEarth` | Black and fine, full of small cinders | Black | The young slopes of [Buea](https://edepot.wur.nl/184434). A player who knows the town asked for black |
| `PaleSand` | Pale brown, loose and soft | Brown | Sandy ground of [Maroua](https://core.ac.uk/download/39886511.pdf) |
| `CrackedClay` | Grey, in slabs with wide cracks | Dark grey | Clay plains around [Maroua](https://core.ac.uk/download/39886511.pdf) |

The colours come from the Munsell codes and the words in these soil surveys. Nobody has compared
them with photos yet.

## How each kind takes the rain

`Soil::drinks` is the share of the rain that goes into the ground. The rest stands on it or runs
off. Wheels pack the earth, so water always stands in their tracks first.

In a heavy rain, brown water also runs down both sides of every road. `runoff.wesl` draws it. It is
only a look: no rule reads it.

| `Soil` | Drinks | What the player sees | Source |
|---|---|---|---|
| `PaleSand` | 95% | Dark and dull. Water only in the wheel tracks. The first to be dry again | A guess: [sand drinks fastest](https://www.fao.org/3/S8684E/s8684e0a.htm) |
| `CoastSand` | 85% | The same | A guess, less than pure sand |
| `Volcanic`, `BlackEarth` | 80% | Nearly black and dull. The stones stick out | A guess: it is [light and crumbly](https://orbi.uliege.be/bitstream/2268/335327/1/Ndzana%20et%20al%202025%20Geoderma%20Regional.pdf) |
| `Laterite` | 52% | Red water in the tracks and hollows, with gravel sticking out | [Measured](https://afes.fr/wp-content/uploads/2023/04/EGS_2_2_MAHOP.pdf) on gravelly red earth near Maroua |
| `CrackedClay` | 36% | The first rain runs into the cracks. Then they close and wide puddles stand | [Measured](https://afes.fr/wp-content/uploads/2023/04/EGS_2_2_MAHOP.pdf) on worn clay near Maroua |
| `RedClay` | 30% | A slick red skin and wide puddles | A guess: [clay drinks slowest](https://www.fao.org/3/S8684E/s8684e0a.htm) |
| `ValleyClay` | 10% | Almost a sheet of water | A guess: the ground below is full already |

A hole is as wet as `wetness ^ (1 + 2 × drinks)`, where 1 is a soaked
street. On sand, the puddles come later in a shower and leave sooner after it, so the bike slides in
fewer places. On a soaked street, every hole is full. The water of a puddle takes the colour of the
mud, and stays clearer where the ground drinks more.

## How slippery it gets

The grip is the share of the dry grip that is left. Everyone on the ground reads the same one from
`benskin_sim::slip`. It falls as the ground gets wet and comes back as it dries. Ground that drinks
more gets slippery later in a shower, and is dry sooner after it.

| Ground | Grip when soaked | The player stops from top speed in about |
|---|---|---|
| Dry ground, whatever it is | 100% | 6.5 m |
| `PaleSand` | 90%: wet sand packs | 7 m |
| `CoastSand` | 80% | 8 m |
| Asphalt | 70% | 9 m |
| `Volcanic`, `BlackEarth` | 65% | 10 m |
| Paving stones | 60% | 11 m |
| `Laterite` | 52%: the gravel still bites | 12 m |
| `CrackedClay` | 45% | 14 m |
| `RedClay` | 42% | 15 m |
| `ValleyClay` | 40% | 16 m |

These shares are choices for the game, not measurements. Two studies set their scale. On unpaved
roads, tyres hold with [0.40 to 0.85](https://journals.sagepub.com/doi/10.3141/2016-06) of the weight
on them. Nine riders out of ten braked with at least 3.3 m/s² on a dry road and
[2.75 m/s² on a wet one](https://trid.trb.org/View/1252491). We found no figure for wet laterite or
clay.

| Who | On slippery ground |
|---|---|
| The player's bike | Starts and brakes more slowly, turns wider, and slides sideways in a fast turn |
| Other riders | The same, so they ride slower and brake sooner |
| Cars | Drive slower and brake sooner |
| The driver on foot | Runs slower, and slides before he stops or turns |
| People and animals | Walk and run slower. They step on the road only when a bike could still stop on that ground |

No bike slides down a slope when it stands, and a puddle never holds better than the ground around
it.

## Give a place its ground

1. In `crates/sim/src/layout.rs`, set `soil` of the `Zone`.
2. For two grounds in one quarter, make two zones side by side. They mix over 18 metres.

One map has four kinds at most. Outside the zones, the ground of the nearest zone goes on.

| Town | Its grounds |
|---|---|
| Yaoundé | `Laterite` on the hills, `ValleyClay` between them, `RedClay` where people build |
| Douala | `CoastSand` |
| Nkongsamba | `Volcanic`, and `RedClay` on the old lava |
| Mbouda | `RedClay` |
| Buea | `BlackEarth` |
| Maroua | `PaleSand` near the rivers, `CrackedClay` on the plains |

The town of the game uses the grounds of Yaoundé.

## Stones, moss and lawn

[The level Full](quality.md#the-finest-ground) shows these. The first colour is the most common one.

| Kind | Stones |
|---|---|
| `Laterite` | Rust, ochre, grey, quartz, basalt |
| `RedClay` | Grey, rust, quartz, ochre, basalt |
| `ValleyClay` | Grey, ochre, rust, quartz, basalt |
| `CoastSand`, `PaleSand` | Shells, ochre, quartz, grey, basalt |
| `Volcanic` | Basalt, dark grey, rust, grey, quartz |
| `BlackEarth` | Basalt, grey, dark grey, rust, quartz |
| `CrackedClay` | Quartz, grey, ochre, rust, basalt |

The share of pebbles and that of large stones in `look` say how many lie there. Wheels throw them aside, so
few lie on the road. Moss and short lawn like clay and hardly grow on sand. The colours are a guess.

## Add a kind

Add it to `Soil` in `crates/sim/src/soil.rs`, its four colours to `look` in
`crates/game/src/show/soil_look.rs`, and its stones to `colors` in `crates/game/src/show/pebbles/heap.rs`. The last number of each colour is a share from 0 to 1: pebbles,
large stones, cracks and softness. `ground.wesl` draws the rest.
