# The bikes of the player

The player rides one of two bikes. Every other rider has the taxi.

| What | Taxi | Trail bike |
|---|---|---|
| Name in the code, and for `just demo` | `BikeKind::Taxi`, `--bike taxi` | `BikeKind::Trail`, `--bike trail` |
| Look | Low, with a yellow tank | Tall, with a cream tank, coarse tyres, long springs and a high exhaust |
| Model | `player-bike.glb` | `player-trail.glb` |
| Highest speed of the open throttle | 144 km/h. The air stops it before | 115 km/h |
| Pace in a town | 50 km/h at 72% of the throttle | The same |
| Grip in a turn on a dry road | All | 85% |
| How much it feels of high grass | All | Half |
| How much it feels of wet ground | All | 55% |
| Springs | [Short](suspension.md#the-springs) | [Twice as long, and softer](suspension.md#the-springs) |

So the taxi is the faster bike on a road, and the trail bike is the better one beside it. Both carry the same
clients, the same loads and [the same things](layout.md#what-the-bike-can-carry).

All these numbers are choices for the game, not measurements.

## How the player gets the trail bike

The [counter of the repair shop](layout.md#the-counter-of-the-repair-shop) sells it once, for the price `trail_bike` in `data/tariffs.toml`. The price
is a proposal. The player leaves the shop on the new bike.

- After that, the same card swaps the two bikes, for nothing. Everything on the one bike moves to the other.
- The game remembers both bikes, and which one the player rides.
- After a theft, the player has only the old taxi that the owner lends. When he buys his own bike back, the trail
  bike comes back too, even if the thief took the other one.
- A driver who buys the trail bike while he rides the lent taxi has a whole bike at once: it is not slow.
- While the trail bike waits at the scrapyard, the shop does not sell another one.

## Where each thing is

- `crates/sim/src/bike_kind.rs` holds the numbers and the names.
- `Kit` in `crates/sim/src/shop.rs` says which bike the player rides. A stolen trail bike goes with its things, and
  comes back with them.
- `show/bike_view.rs` loads the model of the bike that the player rides. The old one shows until the new one is
  there.
- `Frame` in `bike_motion/frame.rs` holds the lengths of each model. The trail bike and everybody on it stand 8 cm
  higher.
- `benskin-assets` builds both models with the same parts, so everything that breaks, shines or moves on one of
  them does so on the other.
