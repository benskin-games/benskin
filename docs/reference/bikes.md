# The bikes of the player

The player rides one of three bikes. Every other rider has the taxi.

| What | Taxi | Trail bike | Scooter |
|---|---|---|---|
| Name in the code, and for `just demo` | `BikeKind::Taxi`, `--bike taxi` | `BikeKind::Trail`, `--bike trail` | `BikeKind::Scooter`, `--bike scooter` |
| Look | Low, with a yellow tank | Tall, with a cream tank, coarse tyres, long springs and a high exhaust | Green and cream, with a leg shield, a flat floor and small wheels |
| Model | `player-bike.glb` | `player-trail.glb` | `player-scooter.glb` |
| Highest speed of the open throttle | 144 km/h. The air stops it before | 115 km/h | 101 km/h |
| Pace in a town | 50 km/h at 72% of the throttle | The same | The same |
| Grip in a turn on a dry road | All | 85% | All |
| How much it feels of grass | All | Half | 40% more of short grass, the same of high grass |
| How much it feels of wet ground | All | 55% | 30% more |
| How fast it starts, and how fast its handlebar turns | Usual | Usual | 20% and 40% faster |
| Springs | [Short](suspension.md#the-springs) | [Twice as long, and softer](suspension.md#the-springs) | [Short, and harder on holes](suspension.md#the-springs) |

So the taxi is the fastest bike on an open road, and the trail bike is the best one beside it. The scooter is the
quickest one between the cars of a town. All of them carry the same clients, the same loads and [the same things](layout.md#what-the-bike-can-carry).

All these numbers are choices for the game, not measurements.

## How the player gets another bike

The [counter of the repair shop](layout.md#the-counter-of-the-repair-shop) sells the trail bike and
the scooter once each, for the prices `trail_bike` and `scooter` in `data/tariffs.toml`. The player leaves the shop
on the new bike.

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
- `Frame` in `bike_motion/frame.rs` holds the lengths of each model. The trail bike and everybody on it stand 8 cm
  higher.
- `benskin-assets` builds all three models with the same parts, so everything that breaks, shines or moves on one of
  them does so on the others.
