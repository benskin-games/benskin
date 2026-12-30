# Rivers, the sea, bridges and the quay

This page says where water lies in the large town, what it does to the player, and how to add more.
The rules are in `crates/sim/src/water.rs`, and the places in `crates/sim/src/layout/waters.rs`.

## The rivers

Nobody knows where the rivers start. All of them end in the sea, in the south.

| River | Width | Depth | Its way |
|---|---|---|---|
| Large | 10 m | 3.2 m, too deep | Down the west of the town, about `x` = -530, then past the plantations |
| Brook | 2 m | 0.35 m. One walks or rides through it, except after [a hard rain](#after-a-hard-rain) | Between the hill and the old quarter. It joins the large river at -527, -205 |
| Narrow | 2 m | 2.2 m, too deep | Down the east of the town, past the stadium |

No river is as wide everywhere, and none has an even edge. `crates/sim/src/water/wild.rs` makes each
side wider and narrower on its own:

| Part | Size |
|---|---|
| Water | From 20% narrower to 36% wider than the width in the table |
| Bank | Up to 55% wider than the river says, never steeper. On a brook, at least 20% wider, so that a bike gets out |
| Shallow water beside the bank of a deep river | 0.22 m deep, up to 1.9 m wide |

The shader lays mud on the shallow part, up to 0.24 m high, so the water ends in small bays.
Grass, bushes and trees grow on the banks, almost down to the water.
A river that opens before the sea is a `River::with_mouth`.

The shallower a river is, the wilder it is (`River::wild`). `water/stream.rs` says how the water moves:

| Depth | Fastest water | How it looks |
|---|---|---|
| 0.4 m or less | 2.1 m per second | Humps over the stones, threads of white water |
| 3 m or more | 0.5 m per second | Smooth, with some bubbles |

Between these depths, both change evenly. In each river, the water beside a bank has a quarter of the
full speed, and in a bend the outside is the fastest. Leaves, bubbles and streaks of mud float down.
The shader has the same two speeds, in `FLOWS`. It carries away whoever falls into deep water (`Waters::current`).

Behind each post of a bridge, the water swings from side to side and carries foam. Where the brook joins
the large river, its clearer water flows beside the brown water for 55 m, with foam on the line between
them. `BridgeLook::posts` lists the posts of each model: a new model of a bridge needs its line there.

## After a hard rain

`Sky::flood` in `crates/sim/src/weather/flood.rs` says how full the rivers are, from 0 to 1:

| Weather | What the rivers do |
|---|---|
| A torrential rain | They rise by up to 0.45 m within 90 seconds |
| A lighter rain | They rise by 0.11 m at most |
| No rain | They fall back within 270 seconds |

In a flood, the water is browner and up to 80% faster. The brook is then too deep to ride through, for about
two minutes after the rain: one hour of the game. The player takes a bridge, or waits. The sea does not
rise. `play/river_level.rs` gives the level to the rest of the game: ask it, not `Waters::depth`, how deep
the water is now. The simple copy of a river from far does not rise. The people of the street and the mud
on the shoes do not look at the level yet.

`just demo weather flood` starts in front of the brook right after such a rain.

## Who follows a river

Who follows deep rivers often and far meets [a former minister](former-minister.md). People fish on the banks.

## The coast

The coast goes along the whole south, about `z` = 700 to 750. Its beach is 9 metres wide, with pale
sand like the one of Kribi. The sea is as deep as a person about 7 metres out.

The brown water of a river spreads in the green sea, further for a wide mouth. A line of foam shows where
the two meet. `Waters::mouths` finds each mouth.

Without rain, all water is 0.8 m under the ground beside it. On level ground it is level too, and one mirror shows
the houses in it.

## What the water mirrors

`show/still_water.wesl` draws the water of a lake: wind that wrinkles it in patches, and a mirror that reaches far.
A calm river has the same mirror. The less steeply one looks at the water, the more it mirrors. Close to the player,
one sees its own brown colour.

| Level | What the mirror shows | Where it looks for water |
|---|---|---|
| Least and Light | No mirror, only the light of the sky | Nowhere |
| Medium, and high on a phone | Simple copies of near houses | Straight ahead, up to 22 m |
| High on a computer | Houses up to 320 m away, and boardwalks | Ahead and to both sides, up to 50 m |

`show/mirror/open.rs` finds the water, and a lake comes before a puddle on its shore. A lake never rises
after rain, so its boats stay afloat.

## Water on a slope

On a hill or a [land](map.md#land), water, banks and bridges lie on the ground and lean with it
(`Relief::cells`, `Relief::deck`). Water that falls by 5% or more is as wild as a shallow brook. It has no
mirror. A river that starts on its map starts at a spring (`River::from_a_spring`): it gets deep over 24 m.

## The bridges

A river is narrow near its bridges, as people build them where a river is narrow, so that each bridge
fits one of the models. `Waters::with_bridges` builds a bridge wherever a street crosses a river, so
nobody places them by hand. The street decides what it is made of:

| Street | Bridge | Width between the rails |
|---|---|---|
| Quality under 0.3 | Planks on wooden posts | 3.8 m |
| Quality from 0.3 to 0.6, or paving stones | Paving stones on arches of stone | 6.8 m |
| Quality from 0.6 | Asphalt on beams of concrete | 9.2 m |

`PAVED` names a place that has a bridge of paving stones whatever its street is. Rails are walls for a
bike. A narrow bridge of planks for a path of 1 m has its own models, `building-bridge-path` and
`building-bridge-path-long`, which the large town does not use.

## What water does to the player

- **Water up to 0.6 m**, such as the brook, slows a fast bike down to about 4 metres per second. It splashes.
- **Deeper water** soaks everyone on it, and takes the bike or the walker down the river. After 2.4 seconds, the player is back on the last
  safe place, turned around. It costs nothing. Someone who was nowhere safe on this map yet
  comes to the nearest bank with room for a bike. This happens when they sink while the next map takes over.
  Nobody gets off a bike that sinks.

The camera stays over the water, also when the player looks up: from below, the water would not show.

`crates/game/src/play/deep_water.rs` does this, and `deep_water/bank.rs` finds the bank.
Thieves and clients who flee do not look at the water yet: they may walk through a river bed.

## What the water sounds like

The player hears the water around them, on the bike and on foot. It gets louder towards the water.

| Sound | Heard from | How loud |
|---|---|---|
| Torrent | 45 m | The shallower the river, the louder. After a hard rain, every river sounds like one, also the deep one |
| Calm river | 30 m | The deeper the river, the louder. A flood covers most of it |
| Waves | 90 m | The same in each weather |

The loudest river of each kind hides the others. The volume of the street in the settings also sets the
water. The rule is in `crates/sim/src/water/murmur.rs`, and `crates/game/src/show/sound/water.rs`
asks it where the player is.

## What dirty water does

Wheels throw mud on the bike and on the shoes of everyone on it. It changes no ride. In rich
quarters, clients [pay more for a clean bike](layout.md#what-rich-quarters-add). Puddles dirty most, then soaked earth, and wet asphalt least. More speed throws
more. Feet that walk through water get dirty too.

The mud has the colour of [the earth](soils.md) that lies there. It is dark while the street is wet,
and gets as light as dust when it dries. The savings keep the mud of the
bike, and the shoes of the driver start with as much. It goes away in two ways:

- a few metres through a brook or along the edge of the sea rinse it off for free;
- someone beside the road washes it off for money.

Nobody washes the bike overnight.

A client keeps the mud on the shoes when they get off, and gets more of it on foot. The bikes and shoes of the other riders stay
clean.

### Pay for a wash

A man with a drum of water, a bucket and a sponge stands beside the road, beside a shop, a bar or a house. Two
of them are 300 m from each other or more, and each town has at least one. A drop of water shows them
on the map.

A driver with a dirty bike or dirty shoes stops within 9 m of the drum, on the bike at rest or on foot. A
button shows the price. The key R does the same, but it mends a small part of the bike and puts up a
fallen pole first. The man walks to the bike and washes it for 8 seconds. The bike, the shoes of
the driver and those of the clients on the seat get clean little by little. The clients wait
meanwhile. Who rides off keeps the rest of the mud, and gets no money back. Who leaves the game
during a wash finds the bike clean at the next start.

The price is `bike` under `[wash]` in `data/tariffs.toml`, and the time is `wash` under `[time]`. The simulated days
have drivers who never wash the bike, always do, or do it when it pays.

| File | What it does |
|---|---|
| `crates/sim/src/wash.rs` | Where they stand, and what they ask for |
| `crates/game/src/play/washing.rs` | Who can pay, and how the mud goes |
| `crates/game/src/show/street_people/washer.rs` | The man and his bucket |
| `crates/game/src/show/wash_button.rs` | The button with the price, and the drop of water |
| `crates/sim/src/dirt.rs` | The rule of the mud and its numbers, which are guesses |
| `crates/game/src/play/soiled.rs` | Who gets dirty, and where |
| `crates/game/src/show/mud_view.rs` and `muddy.wesl` | The look. It adds no draw call |

`just demo bike muddy` shows a muddy bike, and `just demo weather rain --speed 40` how it gets muddy.
`just demo bike washed` pays a man beside the road who washes it, and `just demo place washer` starts beside him.

## The quay

The port has a quay of 100 by 27 m: `QUAYS` in `layout/waters.rs`. It is level ground over the beach and
the sea, with a wall at three sides. An edge on the wall stops a bike. Its back must lie on dry land,
and at least 0.5 m of water must be in front of it.

A ship of 77 m lies beside it. The bike cannot get on board. Only something whose middle is on the
quay may stand there, such as the large crane, whose arm reaches over the ship.

## How it is drawn

| File in `crates/game/src/` | What it does |
|---|---|
| `play/ground/banks.rs` | What the bike touches: the banks, the beds, the roads and rails of bridges |
| `show/banks_view.rs` | The banks and the water in parts of 80 m, with a simple copy from far. All copies that show are one mesh of ground and one of water. On Least and Light, so are the near ones |
| `show/banks_view/coast.rs` | The beach from far, and the sea to the horizon |
| `show/open_water.wesl` | The brown river that flows, the sea, its foam, the wet sand |
| `show/eddies.rs`, `show/eddies.wesl` | The water behind posts, below the mouth of the brook, and brown water in the sea |
| `play/ground/quays.rs` | The quay, its edge and the ship: what the bike touches |
| `show/town_view/quays.rs` | The pieces of the wall, and the model of the ship |
| `show/town_look/bridges.rs` | Which model a bridge has, and where its posts are |
| `show/mini_map/waters.rs` | Water and beach on the small map |

Banks and water have [their own limit](town-plan.md#limits) of triangles.

## To add a river

1. Add its points to `layout/waters.rs`, and a `River::through` to `waters`. Its last point lies in
   the sea or on another river. A river may come from the north, the west or the east: the game draws
   it for 180 m beyond the edge of the ground.
2. The map needs ground under it. Where there is none, add an area to `OPEN`. No two areas overlap.
3. A river that a bike rides through needs a gentle bank: 3.7 m wide for the brook. On a bank of
   2.6 m, the bike did not get out again.
4. Keep 1.5 m between the bank and each building. The map leaves out what stands in the water.
5. Run `cargo test -p benskin-sim`. The tests check that rivers stay on the ground, end in the sea, and
   that no street turns off on a bridge.

## The lake and its boardwalks

Pied Sec stands over a lake. Its shore and its island are rings of points in `data/towns/lake-town.toml`.

| Part | What it does | Where |
|---|---|---|
| `Lake` | Knows on a grid of 4 m how far each place is from the shore. The bank is 5 m wide, then mud, then a bed 2.3 m under the water | `water/lake.rs` |
| Walks | A lane with `life = "stilts"` is a boardwalk wherever the ground under it is lower than the land: 2.5 m wide, or as wide as its `walk` says | `water/deck.rs` |
| Streets into the lake | Any other street gets planks where it goes down the bank of the lake | `needs_planks` in `water/deck.rs` |
| Landing stages | A boardwalk that ends over the water ends in 5 m by 5 m of planks, enough to turn a bike | `water/deck.rs` |
| Yards | Each house over the water stands on its own deck, which touches its boardwalk | `water/deck.rs` |
| Boards and edges | The decks, cut so that no two pieces lie over each other. The bike rides on them, and the player sees them | `water/deck/boards.rs` |
| Boats | They lie beside the boardwalks and between the houses | `clutter/lagoon.rs` |
| People | They stand and talk on the planks before the houses, where there is room | `townsfolk/haunts.rs` |

A boardwalk has no rail. Whoever rides over its edge falls into deep water, and is back on the planks after
2.4 seconds. It costs nothing. A place on the planks is safe when they go on for 0.6 m on every side
(`play/deep_water.rs`). The lake does not rise after a rain.

A real check needs a road, so it only stands on the firm land beside the lake. In 85 of 100 of them, the
man in uniform is an impostor (`Officer::picked_in`). On the wide boardwalks stand two thieves with a
branch and a bike (`spots/planks.rs`). Nobody warns the driver about them. To see them, run
`just demo police planks`.

`play/ground/decks.rs` makes the decks solid, `show/decks_view.rs` draws them and their posts, and
`show/banks_view/lake.rs` draws the lake from far. Ask `Waters::has_a_stand` whether somebody can stand at
a place, and `Waters::carries` whether a house can.

## The great river of the country

`country::great_river` gives one river from its spring to the sea, in metres of the country. It runs from
Grand Tchop through Fond Brousse to Big Wata. The deep river of each of these maps is a part of it. A test
keeps the course and the maps together. The brook of Big Wata leaves this river north of the town.

A map also shows the water behind its gates. `Waters::and_behind` cuts each river straight across at the border,
and takes the part behind it from the next map. So ask `Map::shown` for the water that a player sees.

Between Fond Brousse and the first road, the river fills a lake. It is about 500 m long and up to 140 m wide.
It is a wider part of the river: `Reach::half_width` grows there. The lake is on the map
of the first road, south of the first village. `layout/regions/first_road.rs` cuts the river, the lake and the
brook out of the course. Few trees stand on the shore of a lake (`Waters::is_beside_a_lake`), so that a rider sees
the water. A path follows the north shore and goes down the river to the road.
