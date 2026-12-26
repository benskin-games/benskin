# Shape the land of a map

A land is the ground of a whole map with its ridges and valleys. You draw the water, and a script makes the
ground from it. In a real country, brooks cut the valleys, and towns stand on the ridges between them.
A map without a land can have single [hills](../reference/map.md#hills).

You need Python 3 with numpy. The mountain town is the example: `data/relief/mountain-town.toml`.

## Draw the water

1. Look at the relief of real places for the shape. Never copy a coordinate from a map.
2. Copy `data/relief/mountain-town.toml` under the name of your map, and write in it:
   - `zero`: the height above the sea that is 0 on the map.
   - `low` and `high`: the corners of the land, 500 m outside of the ground.
   - `brooks`: water that a rider sees. Lead it behind the houses and straight across the streets. Each
     crossing gets a bridge.
   - `valleys`: dry valleys. They come every 400 to 700 m, and each one joins a brook or another valley.
   - `level`: the gates, and what is too large for a slope: a market, a station, a pitch.
3. Give each water its `heights`, from its first point to its last one. They only go down. Where two
   waters meet, both have the same height.
4. Make the ground:

   ```
   python3 scripts/relief/carve.py mountain-town
   ```

   It writes `data/relief/mountain-town.bin`. Commit it: the game reads it.

## Put it in the game

1. In the file of the map in `crates/sim/src/layout/regions`, set `land` to `Land::read(…)` and `rivers` to
   `map::brooks(…)`. The mountain town shows how.
2. Each map counts heights from its own zero. `Region::zero` says how high that is, so that the road meets
   at each gate. The test `the_ground_of_two_maps_meets_at_their_gate` says the new numbers.
3. Copy the tests of the mountain town: no street is too steep, and every brook runs down.

The script cuts off whatever climbs by more than 10 cm for each metre. The steepest that a tired engine
climbs is 12 cm.
