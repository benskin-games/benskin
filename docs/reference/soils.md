# The kinds of ground

Each quarter of a map names the earth it stands on, so one town can have several. The ground, the
mud and the dust behind the wheels take their colours from it.

| `Soil` | What it looks like | In the rain | Where it is found |
|---|---|---|---|
| `Laterite` | Red earth full of small rusty stones | Dark red-brown | Hills of [Yaoundé](https://horizon.documentation.ird.fr/exl-doc/pleins_textes/pleins_textes_5/b_fdi_14-15/17999.pdf) |
| `RedClay` | Deep red, smooth, few stones, fine cracks | Red and slippery | [Under the laterite](https://comptes-rendus.academie-sciences.fr/geoscience/item/10.1016/j.crte.2004.03.019.pdf), where someone cut into a hill. Also the [plateau](https://core.ac.uk/download/39890329.pdf) around Mbouda |
| `ValleyClay` | Grey-brown, cracked, with rusty spots | Dark grey | [Valley bottoms](https://comptes-rendus.academie-sciences.fr/geoscience/item/10.1016/j.crte.2004.03.019.pdf) between the hills |
| `CoastSand` | Yellow-brown sand with a little clay | Brown | [Douala](https://core.ac.uk/download/39891034.pdf) |
| `Volcanic` | Dark brown, crumbly, with blocks of lava | Nearly black | [Nkongsamba](https://core.ac.uk/download/39891034.pdf), and the young slopes of [Buea](https://edepot.wur.nl/184434) |
| `PaleSand` | Pale brown, loose and soft | Brown | Sandy ground of [Maroua](https://core.ac.uk/download/39886511.pdf) |
| `CrackedClay` | Grey, in slabs with wide cracks | Dark grey | Clay plains around [Maroua](https://core.ac.uk/download/39886511.pdf) |

The colours come from the Munsell codes and the words in these soil surveys. Nobody has compared
them with photos yet.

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
| Buea | `Volcanic` on the young slopes, `RedClay` on the old ones |
| Maroua | `PaleSand` near the rivers, `CrackedClay` on the plains |

The town of the game uses the grounds of Yaoundé.

## Add a kind

Add it to `Soil` in `crates/sim/src/soil.rs`, and its four colours to `look` in
`crates/game/src/soil_look.rs`. The last number of each colour is a share from 0 to 1: pebbles,
large stones, cracks and softness. `wet.wesl` draws the rest.
