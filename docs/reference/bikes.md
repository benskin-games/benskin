# The bikes of the player

The player rides one of six vehicles: four bikes, and two tricycles, the kéké and the cargo tricycle. Every other rider has the taxi.

| What | Taxi | Trail bike | Scooter | Giant | Kéké | Cargo tricycle |
|---|---|---|---|---|---|---|
| Name in the code, and for `just demo` | `BikeKind::Taxi`, `--bike taxi` | `BikeKind::Trail`, `--bike trail` | `BikeKind::Scooter`, `--bike scooter` | `BikeKind::Giant`, `--bike giant` | `BikeKind::Keke`, `--bike keke` | `BikeKind::Cargo`, `--bike cargo` |
| Look | Low, with a yellow tank | Tall, with a cream tank, coarse tyres, long springs and a high exhaust | Green and cream, with a leg shield, a flat floor and small wheels | A blue bike of 3.2 m, with a long seat on a frame of welded tubes | A yellow tricycle of 2.6 m with a black roof, open doors and a bench | The front of a blue bike, with an open steel box behind it: 3.3 m long and 1.36 m wide |
| Model | `player-bike.glb` | `player-trail.glb` | `player-scooter.glb` | `player-giant.glb` | `player-keke.glb` | `player-cargo.glb` |
| Highest speed of the open throttle | 144 km/h. The air stops it before | 115 km/h | 101 km/h | 94 km/h | 72 km/h | 66 km/h |
| Pace in a town | 50 km/h at 72% of the throttle | The same | The same | The same | The same | The same |
| Grip in a turn on a dry road | All | 85% | All | All | All | All |
| How much it feels of grass | All | Half | 40% more of short grass, the same of high grass | All | 40% more of short grass, the same of high grass | All |
| How much it feels of wet ground | All | 55% | 30% more | All | All | All |
| How fast it starts, and how fast its handlebar turns | Usual | Usual | 20% and 40% faster | Both 40% slower, and it turns 40% less sharply | 40% and 30% slower, and it turns 25% less sharply | 50% and 40% slower, and it turns 30% less sharply |
| Springs | [Short](suspension.md#the-springs) | [Twice as long, and softer](suspension.md#the-springs) | [Short, and harder on holes](suspension.md#the-springs) | [Firm, with little room](suspension.md#the-springs) | [Firm, with little room](suspension.md#the-springs) | [Stiff, for a heavy load](suspension.md#the-springs) |

So the taxi is the fastest bike on an open road, and the trail bike is the best one beside it. The scooter is the
quickest one between the cars of a town. The kéké is slow, and the only one with a roof. The cargo tricycle is the
slowest one, and the only one that takes [heavy loads](#heavy-loads-in-the-cargo-tricycle). The bikes also show [the same things](layout.md#what-the-bike-can-carry).

All these numbers are choices for the game, not measurements.

## Six clients on the giant

The taxi, the trail bike and the scooter have [two seats](layout.md#two-clients-at-once). The giant has six, one behind the other. Each
client gets on, agrees on a price and gets off as on the other bikes.

| What | On the giant |
|---|---|
| Place | A client takes the first free place and keeps it. A student with a full bag takes the last free one |
| Patience | 85% of the usual one, as soon as two share the seat |
| Brakes | 8% less strength for each client after the first, so 60% with six |
| Bumps | Each client feels them 5% harder for each client after the first |
| Length | The rear wheel is 1.2 m further back. The driver and the front wheel stay where they are |
| Fine | An honest officer asks for `crowd_fine` for each client after the first |
| Map | The small map shows where all six want to go |

Strangers and people who move house still ride alone. The counter refuses a bike without a seat for
everybody on board. With three clients, the giant only swaps with the kéké. With more, it swaps with none.
A torn seat on the giant keeps its shape, and only the rack bends.

## Three clients in the kéké

They sit side by side on a bench. Each client agrees on a price and pays it, as on the other bikes.

| What | In the kéké |
|---|---|
| Place | The first two take the ends of the bench, and the third one the middle |
| Patience | The usual one: each client has a place of their own |
| Rain | The roof keeps everybody dry, so nobody loses patience or refuses because of it |
| Brakes | 8% less strength for each client after the first, so 84% with three |
| Bumps | Each client feels them as if they were alone |
| Fine | None for three clients. The kéké is built for them |
| Balance | It never leans, and it needs no stand and no foot on the ground |
| Width | 1.2 m, against 0.6 m for a bike. It does not fit through every gap |

People get in through the doors: they bend under the roof, step on the floor and sit down. The driver cannot
stand up under the roof. An umbrella and a luxurious finish stay with the player, but the kéké does not show
them. A driver under its roof needs no umbrella.

## Heavy loads in the cargo tricycle

One client sits on a bench at the front of the box, and their things stand behind them. Whoever moves house brings
more for a driver with a box. The [moving jobs](layout.md#moving-house-and-pigs-from-the-market) of the other bikes stay as they are.

| What | In the box |
|---|---|
| Who asks | 45 of 100 clients whom the driver knows, against 15 for a bike. Beside a market, 15 more bring a pig |
| What they bring | A whole room, six full sacks, or a whole home: a fridge, two suitcases, two bags and a mattress. Each is as likely |
| Pay | `piece` for each usual thing and `heavy` for each sack or fridge, on top of the fare |
| A thing that stays on the road | `lost` for a usual thing and `lost_heavy` for a heavy one |
| Weight | The tricycle feels 30% of it. A sack or a fridge weighs as much as two usual things |
| Jolts | The load feels half of each one, so it stays in the box much longer |
| A pig | It struggles, but it neither climbs out nor turns the handlebar |
| Seats | One. Nobody else gets in |
| Getting in | The client stands on the step and climbs over the edge. That takes 60% longer than on a bike |
| Balance | It never leans, and it needs no stand and no foot on the ground |
| Width | 1.36 m. It does not fit through every gap |

The driver sits as on the taxi, and he can stand up on the footrests. An umbrella opens over him. The red seat of the
luxurious finish does not show: the box is in its place. People who wait choose their things again when the player
swaps a bike. A load that is already on board stays, tied on the rack.

## How the player gets another bike

The [counter of the repair shop](layout.md#the-counter-of-the-repair-shop) sells the trail bike, the
scooter, the giant and the two tricycles, once each. The prices are `trail_bike`, `scooter`, `giant`, `keke` and
`cargo` in `data/tariffs.toml`.
The player leaves the shop on the new bike.

- After that, the card of a bike puts the player on it, for nothing. The card of the bike that he rides puts him back
  on the taxi. Everything on the one bike moves to the other.
- The game remembers every bike, and which one the player rides.
- After a theft, the player has only the old taxi that the owner lends. When he buys his own bike back, the other
  bikes come back too, whichever one the thief took.
- A driver who buys another bike while he rides the lent taxi has a whole bike at once: it is not slow.
- While a bike waits at the scrapyard, the shop does not sell the same one again.

## Where each thing is

- `crates/sim/src/bike_kind.rs` holds the numbers and the names.
- `Kit` in `crates/sim/src/shop.rs` says which bike the player rides. A stolen bike goes with its things, and
  comes back with them.
- `show/bike_view.rs` loads the model of the bike that the player rides. The old one shows until the new one is
  there.
- `play/second_client.rs` gives each client a place, and `play/bike/shape.rs` makes the solid body longer, and wider for
  a tricycle.
- `Frame` in `bike_motion/frame.rs` holds the lengths of each model. The trail bike and everybody on it stand 8 cm
  higher.
- `show/cabin.rs` bends the legs and the arms of everybody in the kéké: no clip shows someone on a chair.
  `show/climbing_view/cabin.rs` brings them in through the doors, and `boxed.rs` over the edge of a box.
- `Luggage::for_a_box` in `crates/sim/src/moving.rs` says who brings heavy things. `show/moving_view/packing.rs` puts
  them side by side in the box.
- `benskin-assets` builds all six models with the same parts, so everything that breaks, shines or moves on one of
  them does so on the others.
