# The map

`Map::first` in `crates/sim/src/map.rs` lists the places and the streets. The ground, the
buildings, the holes and the edge of the world all come from this list and one seed. The same
seed always gives the same map. `x` goes to the right and `z` goes back. The bike starts at 0, 0.

## The quarters

The town is one map without any loading screen. Every street of the large town is drawn: see
[how to draw a town](../how-to/draw-a-town.md). `data/towns/large-town.toml` holds the streets, and
`crates/sim/src/layout/large_town.rs` holds the places, the ground and the speed bumps. The large roads
bend and follow the rivers. Small crooked streets grew between them, and the quarters touch each other.
Other maps lie behind the toll, one of them [a village in the forest](forest-village.md).

| Quarter | Around | Its [ground](soils.md) | Its streets |
|---|---|---|---|
| Centre | 0, 0 | Gravelly red laterite | One straight worn main street, with lanes on both sides |
| Old quarter | -330, -20 | Grey valley clay | Bare earth between houses that stand close together |
| New quarter | 380, 0 | Red clay, freshly cut | New houses, most of them on earth |
| Market | 60, 430 | Gravelly red laterite | Traders on both sides of a good avenue, houses behind |
| Bus station | -7, -1030 | Gravelly red laterite | Many minibuses and taxis |
| Housing estate | 760, -470 | Red clay, freshly cut | [Paving stones](roads.md) with lamps, between villas |
| Lowland | -640, 350 | Grey valley clay | Houses on stilts |
| Factories | 420, -760 | Red clay, freshly cut | Warehouses, factories and parked trucks around a loop for the trucks, and one dark lane in a bad state through the middle |

[The town plan](town-plan.md) lists the other quarters.

## Around the town

Two avenues cross the town from west to east, and others leave the centre like the arms of a star. Each
quarter has two ways or more to leave it.

| Quarter | Its landmark |
|---|---|
| Centre | The monument |
| Market | The round market hall, east of the crossroads |
| Bus station | The painted gate. A bike can ride through it |
| Housing estate | The water tower |
| Lowland | The hall of the chief, where the track from the north arrives |
| Fishing village | The lighthouse, above the beach |
| University | The faculty, with its arches. Its gate stands beside the avenue, and a bike can ride through it to the lawn |
| Factories | The power station: its two towers of pipes, 29 metres high, stand on a lane of their own, with a yard of transformers and fuel tanks |
| Ministries | The tower beside the roundabout, 58 m high |
| Port | The blue crane on the quay, 38 m high |
| Stadium | The four masts, 22 m high, and the yellow roof of the stand |
| Mosque | The green dome and the two minarets of the large mosque, 24 m high, at the end of their street |
| Scrapyards | The red car on top of each gate, over the words CASSE AUTO |

Each street has random numbers of its own. So a new street changes only houses near it: less than 3 % of the
town, and none farther than 400 m. They compete for the ground, so one house that moves can push the next one.

Three rivers cross the town and end in the sea in the south: see
[rivers, the sea and bridges](water.md).

## The university

It lies in the north-west, north of the road to the university. Its paths are in
`data/towns/large-town.toml`, with the lives `campus` and `students`. Its gate and its faculty are in
`crates/sim/src/layout/quarters/campus.rs`.

| Street | Quality | What stands there |
|---|---|---|
| Avenue | 0.87 | The gate, lecture halls and round roofs with benches, far from each other |
| Path from the avenue to the faculty | 0.5 | Lawns, trees and a lecture hall |
| West side of the ring | 0.5 | Lecture halls between lawns |
| East side of the ring | 0.4 | Student rooms, copy shops, kitchens and bars, close to each other |
| Earth path across the lawns | 0.1 | Almost nobody. It is shorter than both sides of the ring |
| Earth path to the west | 0.15 | Student rooms and copy shops. It is a second way to the avenue |

## The centre

| Street | Quality | What stands there |
|---|---|---|
| Main street, `x` = 0, `z` from -330 to 230 | 0.4 | Houses, with a shop or a bar here and there |
| Avenues to the east and the west | 0.85 to 0.95 | Tall buildings, glass offices, banks and old trading houses next to small shops |
| North road, from `z` = -330 to the bus station | 0.85 to 0.95 | Houses, and the hut of the police |
| Small streets | 0.05 to 0.35 | Houses, shops, bars and goods |

The kiosk stands beside the crossroads, across from a monument that shows from far away: the
landmark of the centre. The workshop stands beside the main street at `z` = -240. Both
are off the road. A client who runs away stays in the street where they jumped off.

## The repair shops

Besides the workshop on its main street, each town has two to ten more repair shops, and each road between two
towns has three. The village in the forest has none. In the large town, the next one is about 210 m away on
average and never more than 550 m, in a straight line. All of them have the same counter, prices and hours, and a
mechanic. A shop counts as someone who looks after a parked bike.

`crates/sim/src/layout/repair_shops.rs` lists them. To add one, add a line: the middle of its ground, and which
way it looks. Nobody builds in front of it. The tests in `map/tests/repair_shops.rs` fail when a pole, a vehicle or
a house closes the way from the road to the counter. `just demo place garage` starts in front of one.

## The fishing village

It lies in the south-east, on pale sand, around `x` = 530 and `z` = 640. Its look comes from photos of
Londji near Kribi, and of Limbe: long low houses of old boards, some of cement blocks, with ribbed sheets.

| Way | What stands there |
|---|---|
| The coast road | Homes, the lighthouse, the bar, the fish shelter and a smoking shed |
| The path between that road and the beach | Homes close together. It is full of holes |
| The lanes north of the road | More homes |

Its streets have the life `Life::Fishers`. They are in `data/towns/large-town.toml`, like all others.

`crates/sim/src/clutter/shore.rs` puts the boats and the nets along the shore. A boat on the beach has
its stern at the water, and lies along the slope. Others float in front of it. Boats are the only things
beside the houses that the light levels show.

## The port

It lies in the south-east. `Life::Port` puts containers side by side along its streets, with trucks, bars
for the dockers and heaps of goods between them.

| Way | Quality | What stands there |
|---|---|---|
| Coast road, from 908, 638 to 1185, 655 | 0.33 | The queue of trucks, the gate and the customs house, containers, bars and food stands |
| Way to the west side of the quay, from 908, 638 to 897, 691 | 0.21 | Containers and trucks |
| Way behind the yard, from 1104, 654 to 1118, 539 | 0.31 | Containers, and heaps of goods |

A bike rides through the open lane of the gate, into the yard. It also gets under both cranes. The list
`STANDING` in `crates/sim/src/layout/quarters/port.rs` says what stands in the yard and on the quay.

The high crane stands on [the quay](water.md#the-quay), at 956, 746. Its arm reaches over the ship. Two bars stand on
the beach beside it, at 1058 and 1090, 714. No client asks for a ride to them.

## The ministries

The avenue leads to a roundabout around the carved poles, at 400, -470. The large buildings stand along both:

| Building | Kind | What a bike can do there |
|---|---|---|
| Tower | `MinistryTower` | Nothing. Its walls are solid |
| Long block, with two looks | `MinistrySlab` | Nothing |
| Office with a yard, with two looks | `MinistryOffice` | Ride into the yard through the open gate. A night guard sits there |
| Council hall | `CouncilHall` | Nothing |

The town keeps the quarter clean. Its streets have the life `Life::Ministries`: a mown lawn and a row
of palms on both sides, a swept road, and no rubbish. A ministry that stands alone in another street
is as dirty as that street.

`crates/game/src/town/solids.rs` says which parts of each are solid. `show/ministry_look.rs` names
the models and says from how far each one shows.

## The quarter of the mosque

Tailors, embroiderers, butchers and men who grill soya work here, between small old houses. The large
mosque closes the view along a street from the west, behind the road to the port. The washing place and
the gate of the court stand beside it.

| Building | Kind | What a bike can do there |
|---|---|---|
| Large mosque | `Mosque` | Nothing. Its walls are solid |
| Gate of the court | `MosqueGate` | Ride through the middle arch, 4.4 m wide |
| Washing place | `MosqueWash` | Ride in between two posts, up to the basin |
| Old mosque | `OldMosque` | Nothing. It closes the view along a lane |
| Two homes under one roof | `PassageHouse` | Ride through the passage, 2.2 m wide |

The streets have the life `Life::Crafts`. Its houses are the closest of the town. They
start 7.2 m from the middle of the lane, and elsewhere 8 m. Some craftsmen put goods on the road.
`crates/game/src/town/solids/plans/mosque.rs` says what is solid. `show/mosque_look.rs` names the models
and says from how far each one shows.

`just demo place mosque` starts in front of the mosque, and `just demo place tailors` in the lanes.

## Where police checks stand

`crates/sim/src/spots.rs` finds every place where a check can stand. A check never blocks the only
way: it needs one of these two things.

| Way around | Rule |
|---|---|
| Another street | The last crossing is 50 to 138 m before the line, and another way leads past the check. That way takes a careful driver 20 to 80 seconds longer |
| Open land | Beside an open road, the officers look 20 m to each side, and the ground reaches 30 m |

On a ride over a road of quality 1, the chance of a check is 35%. It is 5% on a road of quality 0.
The colleague who warns the driver stands 90 m before the line. The driver has three seconds or more
between the warning and the last crossing.

A check can stand behind a bend. The road is open to the eye between the colleague and the place where
the driver first has to see them.

On 10 km of rides from one place to the next, a driver meets about 6 checks. A person chose that number.
`Places::apart` holds
how far a driver rides on each map before the next check can appear, and a test counts them.

Six times out of ten, a second officer waits on the way around, on the fastest way between the two
crossings. No colleague warns about them. They leave once the driver has answered the first check.
Beside an open road there is no second officer.

In the rain, a driver whose headlamp is off or broken meets 20% more checks, and an honest officer
fines them. The officers judge the light once, 40 m before the line.

Most small streets have no place for a first check. Their blocks are too short, or the goods of the traders
take the room.

Other riders only use the main street. A client can wait anywhere: while the player rides through the
lanes, the next one waits beside a lane, 60 to 150 metres away.

## How a town changes

A town changes each night. `crates/sim/src/map/days.rs` has the rule. The seed of the game decides, so each
game has a town of its own, and the same game finds it again. The player has no influence on it.

Every lane gets a turn of 10 nights, and the lanes do not change in step:

| Turn | Its road | The buildings beside it |
|---|---|---|
| It gets better | Workers come in one night. The quality goes up by 0.25 to 0.4 | 35% take a step up, 5% a step down |
| It stays | It wears a little | 10% take a step up, 10% a step down |
| It gets worse | The quality goes down by 0.025 to 0.045 each night | 5% take a step up, 35% a step down |

A road that is better than it was drawn is more likely to get worse, and the other way round. So a town never
becomes all mud or all asphalt. After 365 nights it stays as it is. Paths, paving stones, the ministries, the hamlet and the forest keep their
roads.

A building takes one step on one of these ladders:

- **Homes:** planks, bricks of earth, plaster, a house with an unfinished upper floor, two floors.
- **Trade:** a stand, a kitchen, a shop of planks or in a container, a shop with walls.

A house with an unfinished floor first decays to a bare frame. Later somebody builds a house of planks there.

Its front stays in line. A larger building may take the ground of a stand, a booth or a yard wall. It stays
as it is when it has no room, or when a bike would get caught beside it.

The town changes when the driver sleeps. Who rides through the whole night stays in the old town, and finds
the new one after the next sleep or behind the next gate.

The picture is dark while the new town takes the place of the old one. A bike that slept where a house grew
stands on the nearest street in the morning. `crates/game/src/play/travel/nights.rs` does this.

## What the streets are made of

`BuildingKind` and `ObjectKind`, in `crates/sim/src/map/`, list what may stand there. `size` gives
the ground of each building: that of its model. A lot is as wide as its building. Every building looks
at its street.

Houses fill about three quarters of the two sides of a street where people live or trade. `Life`, in
`crates/sim/src/map/life.rs`, has the numbers of each kind of street:

| Number | What it decides |
|---|---|
| `density` | How many of the lots have a building. Quiet lanes and open roads stay almost empty |
| `closeness` | How many houses stand against the next one, 30 to 60 cm apart |
| `goods` | How many of the lots have goods on the road in front of them |
| `gap` | The way beside all others: 2.5 m or more, so a bike gets through |
| `smaller` | What people build where a large house has no room |
| `fills` | How often something fills the ground that is left: a stand, a booth, a small shop or a yard wall. One street has at most three kinds of small ones. 0 keeps a place open, such as a lawn |
| `fillers` | Which small buildings do so. Walls need no line here |

No way between two houses of a row is 0.7 to 2.5 m wide, because a bike would get caught there. The rows
are in `crates/sim/src/map/row.rs`. `filling.rs` beside it fills the gaps on every map, at corners and
beside landmarks too. It leaves the shortcuts and the stadium free, and 2.5 m around whatever a quarter put at one spot.

| Thing | Where |
|---|---|
| Tables and chairs, or goods | On the ground of a bar or a shop, right in front of it |
| Booths that sell phone credit | Between the houses and the shops of the main street, the axis and the streets of the traders |
| Market stands | Beside the streets of the traders, not on the road |
| Goods of traders | On the road of every street of traders, on both sides, and here and there in the quarter of the mosque |
| Pitches: vegetables, fruit, roots, fish, pots, food, leaves, smoked fish, medicine, papayas, sacks, plantains, tomatoes, sugar cane or cocoa | On every street of traders, from the medium level up. One street sells nine of these kinds, because each kind in view costs a draw call. They fill the road between those goods, and the ground where no house stands. After 13 metres at most, a way of 3 metres stays free. The rule is in `crates/sim/src/market.rs` |
| People who shop | In front of the goods and the pitches. Each has a part of the front to themselves. Fewer come after 19:30, and very few after 21:30. The rule is in `crates/sim/src/market_day.rs` |
| Power poles | On the right side of each street but the avenues and the housing estate, about every 38 metres, at least 3 metres from the goods of a trader |
| Broken lamps | Opposite some poles, where traders sell |
| Taxis, cars, hatchbacks, station wagons, pickups, minibuses, tricycles for goods, yellow tricycles for people, trucks, dump trucks, tankers | Beside the roads, never on them, and never within 14 metres of a crossing. Most stand on the avenues. None stands in the streets of the traders, where the goods leave no room |
| Trees, palms, banana plants, bushes | Behind and between the houses, most of them on the quiet street. From the medium level up, twelve kinds stand among the plain ones: mango, almond, flamboyant, ashoka, papaya, eucalyptus, coconut, traveller's palm, bamboo, maize, raffia and cocoyam |
| Clutter: sand, blocks, a mixer or a scaffold of a builder, furniture, gates, pots, a sewing machine, rubbish, a full container, broken machines, ashes, bins, flowers, thorn fences, the water of someone who [washes bikes](water.md#pay-for-a-wash) | Beside a wall of the building that it belongs to, from the medium level up; the water shows on every level. It keeps off every road, shortcut and police check, and leaves a passage free. The rule is in `crates/sim/src/clutter.rs` |
| Rows of rooms to rent | Among the houses, most of them in the old quarter |
| Scrapyards | On the quiet streets and beside the open roads |
| Houses on stilts | In the lowland |
| Lecture halls, boards with notices, round roofs with benches | At the university, far from each other |
| Student rooms, copy shops | In the east of the university, close to each other |
| Stores with a loading dock, blue stores, factories of bricks | Between the factories |
| Washing on a line, pots on a fire | Beside one house in three, and in front of one kitchen in two |
| Painted signs | Beside the front of what they speak of: the rows of rooms to rent, the scrapyards, one kitchen in two, and one unfinished house in two. An arrow shows where each street of the traders begins. None takes the ground of a police check |
| Stones that count the way | Beside the open roads, every 60 metres |
| Large signs | Beside the open roads, where each part of it begins |
| A large bus with a broken engine | Beside the north road, near the bus station. A branch lies 13 metres behind it, to warn the other drivers |
| Road works | Beside the avenue to the east: two parts of a concrete wall between two barriers of planks, with two cones, two oil drums and a sign before them. All but the wall and the sign fly off when a bike hits them |
| Warning sign | On the avenue to the ministries, before its worst part |

`crates/game/src/show/town_look/` says which models each of them is made of, and where its light bulbs
hang.

Some kinds have several looks on the same ground. The `variant` of the building picks one:

| Kind | Looks |
|---|---|
| `House` | Tin house, two plank houses, two earth brick houses |
| `Villa` | Villa, or one of two brick houses with a veranda, always behind a wall with a gate. Two of the four looks have barbed wire, and one has a guard booth |
| `TwoStorey` | House of two floors, or one of two wooden houses with a balcony |
| `Rooms` | Two rows of rooms |
| `StiltHouse` | Two wooden houses on stilts |
| `EarthHouse` | Two houses of earth under a roof of raffia, in the [forest village](forest-village.md#the-houses) |
| `TradingHouse` | Two old trading houses |
| `LectureHall` | Two lecture halls with a gallery |
| `Unfinished` | Empty frame, or one of two unfinished houses where people live on the ground floor |

A parked vehicle has the paint of its model or one of its coats: another texture for the same mesh.
The `variant` of the vehicle picks it, from the list in `crates/game/src/show/coats.rs`. Taxis are yellow.

`VehicleKind::instead` chooses the load of a parked tricycle: nothing, sand or goods. It also puts a yellow tricycle,
the kéké, in the place of one parked taxi in five. Neither takes more ground, so nothing else on the map moves.

`crates/sim/src/map/beside/parking.rs` places the parked vehicles in two rounds. The first round puts one here and
there along every street. The second one fills the streets where people live and trade with short rows, three
vehicles at most. `Life::fills_its_kerbs` says how full each kind of street gets. Quiet streets have rows on
one side only, and the main street has few, so police checks, crossing people and animals always find room.

## Electric network

`Network::of` in `crates/sim/src/power.rs` finds the poles of the map and hangs the cables. It
follows the streets, so a new street brings its own poles and cables.

| Cable | From where to where | Height |
|---|---|---|
| Line | From each pole to the next one of its lane, up to 62 m. Where a lane ends, to the nearest pole of another one | Leaves a pole at 7.2 m |
| Service | From a pole to the front of a house or a shop, up to 24 m. A pole feeds four of them at most | 3.2 m or more over a road |
| Low | Over a lane, where somebody pulled a wire without asking. They are at least 130 m apart | Down to 1.35 m |

A low wire closes the side of the road across from its pole. The way beside the pole stays free. None hangs
where cars drive, near a crossing, or beside the goods of a trader.

No cable touches another house, a tree, a lamp or a parked vehicle. Large buildings of glass, the
avenues and the housing estate have their cables under the ground.

A `Cable` keeps its length when an end moves. `hang` gives its points for any two ends, so the cable of a
pole that fell comes down too.

`crates/game/src/play/power.rs` numbers the poles and puts a solid part under each low wire, which only
the player's bike meets. `crates/game/src/show/cables.rs` draws all cables as one mesh, so they cost one
draw call. It follows the poles when they move, and hangs red and white rags on the low wires.

### High voltage

A line of lattice pylons, 32 m high, brings the power from far away to the large town. It comes in beside the
road to the other towns, passes north of the factories and leaves in the west. `WAY` in
`crates/sim/src/power/high.rs` has its bends.

A branch of two pylons leaves the line at the factories. Three wires come down from its last pylon to the
steel frame of the transformer yard, beside the power station. `crates/sim/src/power/branch.rs` has its places.

Each pylon looks for the nearest free place by itself, 135 m from the last one at most. It keeps off
roads, houses, trees, shortcuts and parked vehicles. The wires hang over every roof, tree and street pole. A
test checks this, so a tall new building under the line makes it fail. On a hill the pylons and their wires
stand higher. `crates/game/src/show/pylons.rs` draws them: up to 700 m away on a light level.

## Shortcuts

`Map::first` ends with a search for ways between two streets that go straight between the houses. No
house moves for them. The code is in `crates/sim/src/shortcut/places.rs`.

| Rule | Value |
|---|---|
| Length, from one road to the other | 36 to 135 m |
| Saves, for a careful driver | 5 seconds or more |
| Free on each side of the middle | 1.6 m |
| Between two shortcuts | 60 m or more |
| From a crossing | 14 m or more |

An owner closes the ground beside the way with a wall up to the next house, and leaves an opening on
each street. The first shortcut goes over the veranda of a house, between its wall and its posts. The second one is the
narrowest: a passage with a bench. The others are yards, with a pot on its fire, a bench and the washing over the way.

## Cars that drive

Taxis, minibuses, cars, a pickup, a truck and tricycles drive slowly on the main roads. These are the main
street, the avenues, and the open roads that go on from them. The [quality level](quality.md) sets
how many. Cars also drive on the road between two towns, through its villages.

No car turns around in the middle of a road. Each road of the cars leads on at both ends:

1. Into another large road.
2. Else through the wide streets of the quarter, up to the next large road.
3. At a gate, onto the road of the next map. A car goes away there once the player is far enough.

Where no such way exists, the cars turn off at the last crossing before the end. They never take a path, a bridge of
planks or a street of traders or craftsmen. `crates/sim/src/cars/lane/dead_ends.rs` finds the ways.

No car drives through a market street, because its stalls stand on the road. In a village on the road between two
towns, the stalls stand beside the road. On a stone bridge, the cars go nearer
to the middle, so that a truck passes the rails. A driver stops only for what stands on the way of the car. When
two cars block each other for 4 seconds, one of them goes on through the other one.

The player never sees a car come or go. A car appears 155 metres from the bike and goes away at 180
metres, but only behind a house or something else that hides it. In the open, it appears at 255
metres and goes away at 265 metres. The picture shows no car beyond 250 metres. At the start of a
game, and after a jump to another place, cars appear from 45 metres on. So the road is never empty.
The picture shows nothing on its way between two such places: `show/view/leaps.rs` sees to it.

Cars keep to the right and never overtake. A driver stops for anything solid in front of the car,
and for people and animals on the road. A car of an avenue lets the main street go first. The rule is
in `crates/sim/src/cars.rs`.

`DRIVES` in the same file lists what drives. The light levels show its first three or four, so tricycles drive from the
medium level up. Beside the road, they stand on every level. One sees who sits on a tricycle:
`crates/game/src/show/tricycle_drivers.rs` puts a driver on each one that drives, and two passengers in each kéké.
On the medium level, the bench of a kéké is empty: three people have as many triangles as four cars. The benches
follow at once when the player picks another quality.
There, a parked tricycle also shows its light copy from 14 metres on, and a car from 25 metres on.
`just demo traffic tricycles` brings them in front of the bike.

## The stadium

The stadium stands east of the road at `x` = 385, between the gate at `z` = 374 and the track behind
the terraces. `crates/sim/src/arena.rs` places its parts.

| Way, from the gate to the lane in the east | State |
|---|---|
| Around, on the good road in the north | Good asphalt, the longest |
| The track behind the terraces | Bare earth with ruts, shorter |
| Through the gate, over the pitch, and out where the wall fell | Level ground, the shortest. No map shows it |

No house, tree or vehicle stands in the last way. The ground gives the pitch short grass, bare in front of the goals.
`crates/game/src/show/pitch_view.rs` draws its white lines. Opposite the terraces, west of the road, the
shed of the small market stands at `z` = 445. Traders sell on both sides of the road.

## The scrapyards

Two yards stand beside the crossing at 890, -900. `crates/sim/src/scrapyards.rs` places their parts.

| Way out of a yard | What it is |
|---|---|
| The gate | 5.4 m wide, on the lane from west to east |
| The gap | A piece of the fence is missing towards the lane from north to south. A rider cuts the corner through it |

Each yard holds a shop of cheap parts, the open shed of a mechanic, wrecks, engines and scrap. A bike
can ride into the shed. No house, tree or vehicle stands in the yard or in its two ways, and no grass
grows there. The shop sells nothing yet.

## Quality of a street

One number from 0 to 1 says how good a road is. The ground reads it. A low number gives deeper
ruts, rougher earth, less asphalt and more holes. Between two streets that follow each other, it
changes over 40 metres.

## Highways

The roads from one town to the next are smooth tar from side to side, without a hole or a rut. A bike at
its top speed keeps its wheels on the ground there. `crates/sim/src/map/highway.rs` has the rule: each lane
with asphalt that goes through a gate is a highway, from its start to its end. So a road gets better 40 metres
before it leaves a town. The lanes in the villages, the old tracks over the hills and the path into the forest stay as bad as they were.

The `quality` of a highway still changes with the nights. It decides what a client pays and how often the police
check, as on every street. The ground does not read it.

## Speed bumps

`Map::first` lists them. Both kinds go from one side of the road to the other.

| Kind | Height | Length along the road | Where |
|---|---|---|---|
| Built, in asphalt, with worn white teeth | 10 cm | 2 m | Main street at `z` = -34 and -105 |
| Laid, blocks of black and yellow rubber with bolts and reflectors | 5 cm | 60 cm | The avenue to the east, and the north road before and after the police |

The ground around a bump is level, and a built one has asphalt around it. A bike feels a slope of
90 cm on the rubber, because its tyres and springs round a short block off. `crates/game/src/play/bumps.rs`
makes both, and `crates/game/src/show/bumps_view.rs` draws them.

## Hills

A `Hill` in `Map::hills` is round, with a middle, a radius and a height. It lifts the streets with
their bumps and holes, the land between them, and whoever stands or rides there.
The large town has one, 12 m high, with a radius of 165 m around -281, -386: the hill quarter, in
`crates/sim/src/layout/quarters/hill.rs`. Its plateaus are [land](#land).

- It is steepest half way up: 1.5 times its height divided by its radius. No hill is steeper than
  `Hill::STEEPEST`, which is 12%.
- Uphill, a bike pulls harder in a lower gear, and wins back 60% of what the slope takes. So a tired
  engine still starts there. The bank of a brook counts as a slope, so high grass
  on it stops nobody. The bumps of a road do not count as a hill.
- Water on a hill runs down with it, and so do its banks and bridges. In the large town, a hill at the edge
  of the ground would leave a step: the bank there is level.
- A building on a hill stands as high as the ground at its front, so its door is free. A base of stones
  fills what is open under its lower side, and the hill covers the foot of its upper side.
- In the large town, the hill of the hill quarter is the roundest. On a rounder one, the pieces of the
  roads would not meet within 3 cm. So a high hill has to be wide, and the ground of a phone has few
  triangles left for that.
- Nobody lays goods beside the road where a hill is steep.
- Where the ground of the large town falls more than 10 cm under a house, only a `HillHouse` stands. Its
  model has a base and stairs of its own, and stands by the first step of those.

## Land

The mountain town, the market town and the village in the forest have a `Land` in `Map::land`. It is the
ridges and valleys under the whole map. The brooks of the map shape them.
[Shape the land of a map](../how-to/shape-the-land.md) says how to make one.

The large town stands in the plain at the sea. Its land in `data/relief/large-town.toml` has five low plateaus of
3 to 6 m between the rivers, with level tops. The market place, the main street and the edge of the ground stay in
the plain.

- The houses of a town stand up to about 70 m above each other. No street climbs by more than about 10%.
- It is a grid of heights 20 m apart. Between them the ground is round everywhere, so the pieces of the roads
  meet.
- Each map counts heights from its own zero, and `Region::zero` says how high that is above the sea. Whoever
  rides through a gate keeps the same height above the ground.

## Grass

`crates/sim/src/verge.rs` says how thick the grass is at each place. No grass grows on a road, under a
building, or where people sweep the ground around their walls. The rest depends on who comes by:
little beside shops, more beside houses, most on the quiet street and on the open roads.

The ground shows it as green patches, up to the horizon. It does the same under the high grass of the
groves. `crates/game/src/show/weeds.rs` grows tufts on
them and small stones beside the roads, around the camera only. [Quality](quality.md) says how far.

## Groves

`crates/sim/src/grove.rs` fills the ground that nobody uses with trees, bushes and banana plants. There
are about 38,000 trees in the large town, so no list holds them. Each part of the map finds its own from
the seed, in squares of 5 metres. A `Village` has none, because it can stand in a forest of its own.

| Where | How many |
|---|---|
| Up to 13 metres from the edge of the ground | Nearly every square has a tree. They hide the edge |
| Beside an open road, a quiet street or in the lowland | Many, with clearings between them |
| Behind the houses | Groves, and more plants that people eat |
| Beside shops, stations and wide avenues | Few |

These places stay free:

- Every street, with room for the poles and the cables beside it.
- The way of a shortcut, and 14 metres in front of each door.
- 22 metres around the middle of a market or a bus station, and 12 metres around the kiosk and the
  workshop.
- The stadium. To keep another open place free, such as a lawn, add its ground to `free` in
  `Groves::of`.

A tree keeps so far from walls, vehicles and cables that no leaf touches them. A new building or street
needs no change here: the trees leave its ground by themselves.

High grass, up to 1.5 metres, covers the rest: every gap between two houses, and the ground behind them.
It leaves the same places free, and the first 7 metres from the middle of a street. More buildings mean
less grass, without any change here.

A trunk stops a bike. `crates/game/src/play/groves.rs` makes the trunks solid up to 25 metres from the
player. A bush, a banana plant and grass stop nobody.

## Street lamps

Lamps stand every 45 metres along the main street and the avenues, and on two corners of the lit
crossroads. No lamp stands near another crossing. The other streets have none, so they are dark
at night.

## What exists around the bike

| Thing | Appears at | Goes away at |
|---|---|---|
| Ground of the main street that the bike touches | 100 m | 130 m |
| Ground of the other streets that the bike touches | 40 m | 70 m |
| Holes | 150 m | 180 m |
| Buildings and lamps | 400 m | 440 m |
| Trees, poles, goods and vehicles | 220 m | 250 m |

Other riders only use the main street, so its ground reaches further. Another thread prepares the ground before it is needed. The browser has one thread, so it does
the work when the ground appears. The far look of the ground and of the buildings
always exists.

## To add a street

A `Street` is a straight line that can lie in any direction. A lane that bends is a list of streets
with the same number. A `Lot` is the ground of a building, turned like its street. Never compare
`x` or `z` with a street: ask `Street::locate`.

- For the centre or the grid, add a line to `layout.rs`. For an outer quarter or the ring, add it to
  `layout/outskirts.rs`. For one of the newer quarters, use its own file in `layout/quarters/`.
- Give a street a made-up `name` once the team has chosen one: the large map writes it.
- For another quarter, add a `Zone` with its `Layout`, its streets, its place and its landmark in
  `layout/outskirts.rs`. Two areas of open land must not overlap, or the edge between them is drawn
  twice.
- The map stays under 2,000 metres on each side. The picture of the ground has one texel for each
  metre, and some phones take no picture over 2,048 texels.

The tests of `map.rs` check that every street can be reached and that the crossroads have two ways
to them. The tests of `view.rs` check the triangles at each place in their list `PLACES`: add the
new crossing there.
