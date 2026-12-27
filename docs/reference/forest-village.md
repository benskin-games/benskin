# The forest village

The village, Fond Brousse, is a map of its own, larger than the town. Twenty groups of
houses stand in the forest, about one minute of riding from each other. Nothing there is tarred.

`crates/sim/src/layout/regions/forest_village.rs` lays the map. To move a group of houses, or to add
one, edit the two lists `HAMLETS` and `PATHS`.

## What the map promises

The tests beside the file check each of these:

| Promise | Value |
|---|---|
| From one group to the next | 40 to 80 seconds at 8 metres per second |
| Ways to each group | Two or more, so that a crash closes none |
| Width of a path | 1 metre, on earth |
| Rivers | A deep one of 10 metres and six shallow brooks of 3 metres. A path crosses them on a wooden bridge, never through the water |
| Ground | Ridges and valleys: the houses stand up to about 50 metres above each other. `data/relief/forest-village.toml` [draws the water](../how-to/shape-the-land.md) that shapes them. A path between two groups may cross one river only |
| Cars, police checks, kiosk, workshop | None |

The way in is a path that leaves the first road, between the large town and the mountain town.

## Paths

A path is a `Street` with a smaller `half_width`: call `Street::path`. It has one groove in its middle
in place of two ruts, and never any asphalt. Its two kinds of `Life` are new:

| Life | What stands there |
|---|---|
| `Hamlet` | Houses of earth of one family, with banana plants and palms, around a swept yard |
| `Forest` | No house. Trees and bushes stand close to the path |

A bridge comes by itself where a path crosses a river, and it is only 1.6 metres wide between its
rails. A path goes straight on for 19 metres on both sides of a river, so nobody turns on the
planks.

## The houses

| Building | What it is | Where it stands |
|---|---|---|
| `EarthHouse` | A house of earth on poles, under a roof of raffia. The second look has a veranda | Along each path of a group |
| `OpenHut` | A roof of raffia over two benches and a fire. A bike gets in under its two gables | One in each group: it takes the place of the house nearest to the middle |

No house has electric light, and there is no shop. `show/village_look.rs` names the models and says from
how far they show. `town/solids/plans/village.rs` says which parts are solid.

## The forest

`crates/sim/src/forest.rs` says where each tree stands. The map has about 100,000 of them, so nothing
keeps a list: each part of the map finds its own trees from the seed. A rider can leave the path
anywhere and ride between the trunks.

| Rule | Value |
|---|---|
| From the middle of a path to a trunk | 2.8 metres or more |
| Around the yards of the houses | No tree up to 13 metres |
| High grass | From 0.6 metres beside the middle of a path |
| Under the trees, far from any path | Broad leaves in place of grass, because no light arrives, and young trees higher than a rider |

Two parts of the game read these rules:

- `play/trunks.rs` makes the trunks around the player solid, the same ones on every quality level.
- `show/forest_view.rs` draws the forest in squares of 20 metres, with fewer leaves further away. A
  better level draws more leaves and sees further. The trees come from `show/flora/forest.rs`.

No plant of the forest changes its shape when the player comes near. A square holds a copy of each plant
for every step of detail that may show soon. The shader fades from one copy to the next. When the camera
has moved some metres, the square gets its next mesh. Further away, `show/forest_view/afar.rs` shows each
tree as [a picture of itself](model-look.md#plants).
