# The town plan

This page says how the large town is divided, so that several people can build at the same time.
[The map](map.md) says how the streets work.

## Limits

| Limit | Value | Checked by |
|---|---|---|
| Size of one map | Under 2,000 m on each side. The town uses 1,960 m by 1,960 m | `map/tests/streets.rs` |
| Houses and objects in view on the lowest level | 14,000 triangles | `town_view/tests.rs` |
| Ground on the lowest level | 20,000 triangles, for the whole map together | `view/tests/shape.rs` |
| Rivers and sea with their banks, around the bike | 10,000 triangles | `view/tests/shape.rs` |
| Time lost on the way around a police check | 32 to 48 seconds on average | `spots/tests.rs` |
| Crossings, bends and ends of streets | About 500, or the start of the game gets slow | Nothing yet |

The map is full, from one side to the other: a new place takes the room of another one, or goes to
another town.

## Who builds what

Each quarter has one file in `crates/sim/src/layout/quarters/`. Only its builder edits that file. The
streets that are there now are the least that a quarter needs to join the town.

| Quarter | File | Its ground | What makes it special |
|---|---|---|---|
| Hill | `hill.rs` | `x` -510 to -110, `z` -620 to -200 | A hill 12 metres high, houses on bases of stones, dark lanes, a mast on the top, a small market |
| University | `campus.rs` | `x` -510 to -190, `z` -960 to -680 | Lecture halls, lawns, students in a hurry |
| Ministries | `ministries.rs` | `x` 90 to 550, `z` -620 to -200 | Large buildings, an avenue with a roundabout, guards |
| Factories | `industry.rs` | `x` 190 to 610, `z` -980 to -680 | Warehouses, a brewery, trucks, the power station |
| Stadium | `stadium.rs`, and `arena.rs` for the stadium itself | `x` 350 to 730, `z` 200 to 560 | The stadium, bars, a small market |
| Plantations | `plantation.rs` | `x` -450 to -190, `z` 200 to 400 | Bananas, cocoa, the cattle market |
| Fishermen | `fishers.rs` | `x` 350 to 730, `z` 560 to 800 | A village, boats, the beach |
| Hospital | `hospital.rs` | `x` 790 to 1190, `z` -340 to 0 | A large hospital, schools, people in a hurry |
| Mosque | `mosque.rs` | `x` 790 to 1190, `z` 0 to 380 | Tailors, grilled meat, narrow lanes |
| Port | `port.rs` | `x` 790 to 1190, `z` 380 to 760 | Containers, trucks, customs, a bit of beach |
| Quarry | `quarry.rs` | `x` 970 to 1190, `z` -680 to -340 | A hill that people cut away, dust |
| Scrapyards | `scrapyards.rs` | `x` 790 to 1130, `z` -980 to -860 | Wrecks, mechanics, cheap parts |

`trunk.rs` holds the large roads between them. Nobody changes it alone: every quarter depends on it.
`shortcuts.rs` holds four dark lanes in a bad state between quarters. Two leave the track in the west, for
the old quarter and for the hill. The others go behind the market and into the back of the bus station.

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
  A new plant for fields is a `Crop`.
- Your models [load by themselves](loading.md) when the player comes near. That page says what a new one needs.
- Buildings that no quarter has yet need a `BuildingKind`. Send the model first, in its own pull
  request, so that the quarters only meet for a short time.

## Rules for every town and zone

- Take the mood of real places, never a copy of one. No monument or building repeats a real one, and
  none carries a real name or sign. [The names of places](names.md) lists the invented ones.
- Houses of a town stand close together along its streets. Leave a gap only for a yard, a passage, a
  field or a view that you want. The roads in the open country and the forest village stay loose.
- Fill every other gap between two buildings with a stall, a callbox or a shop, and the rest with
  tall grass. Short grass counts as empty. Only the lawns of the ministries stay short.
- Fill the streets: people who walk, sell and wait, and vehicles that drive and park. The budgets in
  [Limits](#limits) still hold, so put the crowd where the player rides most.

## Large power lines

The power comes from the factories, at 400, -830. `Map::power_lines` has the lines, and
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

| Map | Its file in `crates/sim/src/layout/regions/` | What it is | About how large |
|---|---|---|---|
| Large town | None: `layout.rs`, `outskirts.rs` and `quarters/` | This page | Up to 7 minutes from end to end |
| First road | `first_road.rs` | Hills, coffee, villages beside the road, trucks | 4 km of bends |
| Mountain town, Nkongsamba | `mountain_town.rs` | Cooler and greener, below a mountain, with a railway station | 1.3 km wide, 1.8 km long |
| Second road | `second_road.rs` | High grassland with hills and two villages, fog in the morning | 4 km of bends |
| Market town, Mbouda | `market_town.rs` | A large market beside the national road, with cattle, below the Bamboutos | 1.8 km wide |
| Forest village | `forest_village.rs` | [Groups of houses in the forest](forest-village.md), joined by paths of one metre | 1,940 m by 1,960 m, larger than the town |
| Slope town, Buea | `slope_town.rs` | Black earth on the slope of the highest mountain, students, fog | 1.2 km wide, 1.5 km long. Its own road leaves the first road |

The two roads and the two towns are there with the least that a rider needs to go through them. Only the builder of a
map edits its file.

### Nkongsamba

The real town lies in a basin between volcanoes, on black earth. The railway from the coast ended
there from 1911 to 1991. Our streets have the shape of such a town, but no street is a copy:
`scripts/town/nkongsamba.py` draws them, and [Draw a town](../how-to/draw-a-town.md) says how.

| Part | Where | What is there |
|---|---|---|
| Crossroads of Lele | 0, 20 | The painted cone of Lele on its corner. The main street goes north from there, and the good road to the cathedral. The stand for the parades is at 49, 3 |
| Central market | 62, 121 | The gate tower and the hall of 1969, on the street of the traders |
| Station | -115, -63 | The station of 1911, a store for coffee on each side, and two old wagons behind it |
| Statue of the railway worker | -162, -34 | Across the street from the station |
| Town hall | -91, 78 | Beside the good road to the coast |
| Plateau of Poola | A hill of 12 m around -215, -260 | Houses of the old administration, gardens |
| Mission | A hill of 8 m around 208, -202 | The cathedral at 211, -195, with its bell tower, and quiet streets around it. It is our own design |
| Quarters with numbers | `x` 190 to 570, `z` 60 to 400 | Lanes between two large roads, and a round church at 393, 97 |
| Stores | `x` -500 to -190, `z` 100 to 480 | Stores and houses beside the national road |
| Low ground | `x` -200 to 480, `z` 380 to 700 | Crooked lanes on wet clay |
| Northern quarter | `x` -330 to 400, `z` -800 to -400 | Houses, and a football pitch with two goals around 165, -645 |

The road from the coast comes in at -265, 960, and the one to the grassland leaves at -90, -790.

`STANDING` in `mountain_town.rs` places these buildings. Photos of the real town inspired their models, but no
place has to be a copy.

### The first road

It climbs from the warm low ground to the mountains, like the real road from the coast. In
`first_road.rs`, a `Village` is a group of houses with its own lanes. The ground is wider around each hill,
because it is level again before the edge of the map.

| Part | Where | What is there |
|---|---|---|
| First village | -470, 770 | Traders on both sides of the road, on black earth |
| Kapok tree | 15, 806 | Where the path to the forest village leaves the road |
| First pass | 210, 740 | A hill of 9 m, with nobody on it |
| Second village | 690, 560 | The largest one, where the road turns back |
| Coffee | -124, 760; 160, 288; -156, 302; -206, -173 | Four fields on both sides of the road, in the shade of banana plants |
| Third village | -430, 30 | The last one before the mountains |
| Second pass | 270, -340 | A hill of 9 m, and Nkongsamba behind it |

### Mbouda

The real town lies on a high plateau of red earth, along a national road. Its market is one of the
largest of the highlands, right beside that road. The map takes the spirit of the town and is no copy of
it: every street is drawn by hand, 61 km in all. `scripts/town/mbouda.py` holds the plan, and
[Draw a town](../how-to/draw-a-town.md) says how it becomes `data/towns/mbouda.toml`. These are the parts of
the map:

| Part | Where | What is there |
|---|---|---|
| Main street | `x` = 0 | The national road, good asphalt, with the high houses of the centre |
| Large market | `x` 63 to 213, `z` -10 to 150 | 40 roofs and 64 small stands on four lanes |
| Cattle market | 640, 250 | A shed, pens, a ramp for the trucks and the statue of a zebu |
| Bus station | -250, -287 | Where the roads to the other towns start |
| Monument to the riders | 0, -150, in the roundabout | A rider climbs a road with the luggage piled high. The real town has another one |
| Monument of the drums | 17, 163 | One giant drum and three small ones, on the corner of the market |
| Statue of the trader | 281, 156 | A trader with a basin on her head, where the street behind the market comes to it |
| Banana shed and cocoa dryers | 865, 335 | At the edge of the town, beside the road to the other towns |
| Two rivers | West and south-east | Small streets end at them, and the large roads cross on bridges |

The Bamboutos stand behind the town. `crates/sim/src/country.rs` places
them.

### The road to Mbouda

Eight hills, none steeper than 12%, and two villages, one in each large bend. The first village has a
small market with cattle. An old baobab stands in the second, at -443, 22. Between the bends, an earth track goes straight over the back of a hill:
shorter, but slower for a careful rider.

Fog lies on this road in the morning, and a little of it in Mbouda. It lifts from 7:30 to 9:30:
`crates/sim/src/fog.rs`.

### The land beyond the ground

A rider reaches the ground of a map, up to a bank of grass around it. Beyond it, 520 metres of
grassland go on with the hills of the map: `crates/game/src/show/beyond.rs` draws them for every map
but the large town. So a hill may cross the edge of the ground. The bank follows the hills and goes
round the corners of the ground in a bend: `crates/game/src/play/edge/line.rs`.

### Buea

The player reads the name Black Ground. The town lies on one slope, 80 m from its lowest house to its highest.
`SLOPE` in `slope_town.rs` is a hill far larger than the map, and the town stands on its lower half. The
streets come from `scripts/town/buea.py`: see [Draw a town](../how-to/draw-a-town.md).

| Part | Where | What is there |
|---|---|---|
| Entrance | 170, 780 | The road from the first road, between bananas |
| Bus station | 85, 625 | Buses and those who feed them |
| Stadium | 186, 520 | Its gate, on the long street. The ground is nearly level there |
| Students | `x` -250 to 170, `z` 400 to 620 | Bars, shops, rooms to rent |
| Main street | `x` 0, `z` -220 to 140 | The only straight part of the long street |
| Market | 103, 77 | Eight roofs along a lane |
| Statue of the runner | 14, -212 | Where the main street ends and the climb to the old quarter begins. He climbs towards the mountain |
| Gardens | `x` -410 to -10, `z` -460 to -160 | Villas along paved lanes, and the town hall at -255, -428 |
| Old quarter | `z` -640 to -460 | Small houses close together, under the forest |
| Tea | 560, -205 | Rows of tea and those who pick it, below the last road on the mountain, with the view over the low land |

- `SLOPE` in `buea.py` turns the small streets: some stay level, and the others climb.
- `Region::lies_on` in `country.rs` says how the country rises behind the town and falls in front of it.
- Every building on a hill stands on a base of lava stones, on each map: `foundations.rs` draws it.

### How two maps join

`crates/sim/src/region.rs` holds the rule. A `Region` is one map, and `Map::of` lays it. `Map::first`
is the large town.

A `Gate` is the end of a road, with the map behind it. A rider who comes closer than 5 metres to it
leaves. They come in at the gate of the other map that leads back, 25 metres inside and looking into
the map.

`crates/game/src/play/travel.rs` changes the map while the picture is dark. Everything with a
`Transform` leaves with the old map, unless it has the component `Stays`. Then the systems that build a
map run again. So add such a system with `on_each_map`, and never only to `Startup`. A gate does not
take a player who runs after someone or stands at a police check. It takes a client only when they move
to a town behind it, with the component `Beyond`: see [moving house](layout.md#moving-house-and-pigs-from-the-market).

A saved game goes on in the town where the bike slept. The driver's room, where the bike is safe for
free, is in the large town only.

To look at a map, start the game on it with its key: `BENSKIN_MAP=mountain-town just play`.

### Where a map lies in the country

`Region::laid` in `crates/sim/src/country/laid.rs` holds one table: where the zero of each map is, and how far
the map is turned. It is in metres from the middle of the large town, with `x` to the east and `z` to
the south. `out` goes from a place on a map to the country, and `back` the other way.

At each gate, both ends of the road are one point of the country, and the road goes straight on. So whoever
moves a gate changes the table too. The failing test says which numbers fit. A second test keeps the maps
off each other. It lists the pairs that still overlap: take a pair out once its roads are repaired.

### Rules for a map

The tests of `region.rs` check each of these for every map:

- Each gate stands at the end of a street, and the other map has a gate that leads back. You may move
  a gate, but the map behind it stays the same.
- A road starts with the gates of its two towns, 3.5 to 4.6 km from each other. A smaller way may leave
  it through another gate.
- Every street hangs together with the others and has ground under it. No two areas of the ground
  overlap. `ground_beside` finds the ground beside bends for you.
- The borders of the ground lie at a multiple of 20 along `z`, and at 10 past one along `x`.
- The map stays under 2,000 metres on each side.
- A town has a kiosk, a workshop, a market and one main street, at `x` = 0 along `z`. The other riders
  and those who cross look for it there. A road has no main street, so nobody else rides on it yet.
- The kiosk stands 16 metres east of a street along `z`, and the workshop 16 metres west of one.
- A map may have `hills`. None is steeper than a tired engine climbs.
- A village promises none of these: no main street, no counter, no car and no police check.

To add a map, add a value to `Region` with its key, name and kind, a file in `layout/regions/`, and a
gate on each side.

A place works as in a quarter of the large town. A building at one spot goes into `STANDING` of the
file of the map, and plants in rows into `FIELDS`. A `Market` brings its round hall in the large town
only.
