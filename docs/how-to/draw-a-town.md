# Draw a town

A town of the game is drawn, not typed. You draw the rivers and the large roads by hand. A script grows
the small streets from them, and another one writes the file that the game reads. You need Python 3, and
Pillow for the picture.

The large town is the example: `scripts/town/large_town.py`. For a town on a mountain, look at `scripts/town/buea.py`:
`SLOPE` makes the small streets follow the slope.

## Draw it

1. Look at maps of real towns for their shape. Never copy a coordinate from one: see
   [Real maps](#real-maps).
2. Copy `scripts/town/large_town.py` under the name of your town, such as `mbouda.py`, and write in it, in
   this order:
   - `RIVERS`, `SHORE` and `HILLS`: the land. Give each river few points, so that every bend is wide.
   - `ART`: 10 to 20 large roads. They follow the land, bend, and meet as a Y or a star. Only the roads in
     `STRAIGHT` stay straight: the main street, at `x` = 0.
   - `LAKE`, if there is one: the shore, then the islands. Each is a ring of points.
   - `Q`: the quarters. Let them overlap, or green holes stay between them.
   - `BIG`: large places where no small street goes. `FIXED`: lanes that you draw by hand.
3. Draw the picture:

   ```
   cd scripts/town
   TOWN=mbouda python3 show.py
   ```

4. Look at it. For a green hole, make a quarter larger. If it looks too tidy, give the quarter more
   wobble. The same `SEED` always gives the same town.

## Put it in the game

1. Say in your file who lives where: `LIFE` for the small streets of each quarter and `BIGLIFE` for its large
   roads. The names are those of `Life` in the game, such as `old-homes`. `PAVED` and `QUALITY` are for paving
   stones and for the state of a road. A name in `BIGLIFE` can also be that of one large road. `MAIN` names the
   main street, if `STRAIGHT` has other roads too.
   A quarter over a lake has the life `stilts`: its streets are boardwalks. `WALKS` says for a large one how
   far the planks go to each side of its middle, in metres.
   `QUIET` names short lanes by their first corner: nobody has room for a row of houses there.
   `AIRY` names lanes the same way whose houses stand less close, where a phone would draw too much.
2. Write what only your town needs, such as a roundabout, in the function `edit`. That of the large town
   also cuts the small streets out of `AREAS`, the rectangles of its large buildings. Leave it out if there is
   nothing.
   To add a road to a finished town, put it last. The number of a road in the file decides its ruts, so a
   new one in the middle changes all that follow. In `edit`, start its name with `!!`, as the function `late`
   of the large town does. For the rest of a road that you cut in two, use `!!=`: the lanes that hang on it
   then keep their numbers.
3. Write the file of the streets and look for faults:

   ```
   TOWN=mbouda python3 export.py > ../../data/towns/mbouda.toml
   python3 check.py ../../data/towns/mbouda.toml
   ```

   `POWER` in your file lists the places that the large power lines join. The first one starts at the power
   station.

   `components` must be one number: every street hangs together. `unjoined crossings` must be 0.
4. Read it in the Rust file of your map with `drawn::town(include_str!(…))`: it has the `lanes` and the `power`. That file keeps the places,
   the zones, the gates and the hills.

## The file of the streets

Each line is one lane, from one end to the other:

```toml
{ quarter = "old", life = "old-homes", quality = 0.2, points = [[0.0, 91.2], [-52.0, 88.1]] },
```

| Key | What it says |
|---|---|
| `quarter` | Where it lies, for people who read the file |
| `life` | Who lives and works along it |
| `quality` | Its road: 0 is bare earth with ruts, 1 is smooth asphalt |
| `main` | Optional. The other streets give way to it |
| `paving` | Optional. Paving stones cover it |
| `walk` | Optional, for a boardwalk. Half the width of its planks in metres. Without it, 1.25 |
| `points` | Its corners in metres, `x` to the east and `z` to the south |

`lake`, before or after the lanes, has the shore of a lake and then its islands, each as a list of corners.

Where two lanes meet, both have exactly the same corner there. `export.py` takes care of that.

An open road or an avenue may stop at the edge of the town without a gate. Its asphalt then wears out over
the last 120 metres and becomes an earth track: `crates/sim/src/map/track.rs`.

## Real maps

No coordinate of OpenStreetMap goes into a file of the game. Whoever takes a town from it must credit it and
[must also share the file](https://osmfoundation.org/wiki/Licence/Licence_and_Legal_FAQ) under its licence. Look
at the real town, then draw your own.
