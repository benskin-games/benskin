# People of the town

Who lives beside the streets, and what they do. The rule is in `crates/sim/src/townsfolk.rs`.
`play/townsfolk.rs` moves the people, and `show/townsfolk_view.rs` draws them.

The sellers and the buyers of the markets are other people: see `show/street_people.rs`.

## What they do

People are out alone or in groups of two and three.

| They | How |
|---|---|
| Come out of a door | The nearest one to the place where they go |
| Walk to another place | 9 to 42 m away, around the walls. They like busy places and shops best |
| Buy | At the front of a shop, a kitchen or a callbox, 8 to 24 seconds |
| Meet and talk | In a circle beside the street, 15 to 60 seconds, and their hands move |
| Rest | Alone, 4 to 18 seconds |
| Sit at a table of a bar | One or two adults on its plastic chairs, until late. They talk, and stay while the player is near |
| Pick tea or coffee | One woman between two rows of a [field of tea](town-plan.md#buea) or in front of a bush of [coffee](town-plan.md#the-first-road), from 6:30 to 17:00. She moves along the row, and stays while the player is near |
| Carry a load on their head | Some women and the porter, from the `Medium` level up |
| Go home | Into a door within 32 m |

## How they keep out of the way

- They pass others on foot at 0.6 m or more. Between two walls, a group walks in a line.
- They wait at the kerb until no vehicle can reach them before they are across.
- They jump aside when a vehicle would reach them in 1.4 seconds. Grown-ups see a bike faster than 8 m/s later than
  that, and from about 12 m/s it [knocks them over](crashes.md#people-who-walk-through-the-town).
- Guests of a bar jump up when a bike comes at them, or when someone breaks their table. Then they walk on.
  Nobody sits there again until the trader has put it back overnight.
- A bike faster than about 12 m/s knocks a guest off the chair. The other guest gets up and waits, and then both walk
  on.
- They make room for a bike that hardly moves.
- They hear noises as everyone does: see [Noises](noise.md).

## How many are out

A place has people when its turn comes. A busy street has more turns than a quiet one. The hour and the rain
change the number:

| When | Share of the people |
|---|---|
| 7 in the morning, noon, 17:30 | 95% to 100% |
| 10 in the morning, 15:00 | 80% |
| 21:00 | 35%, and at least 45% on streets that stay open late |
| Rain | 40% of the others |

In front of a school, pupils meet in twos and threes from 6:30 to 8:00, from 12:00 to 13:30 and from
15:00 to 17:30. Within 32 m of the gate, every place has people then, and most of them are pupils. These
places fill before all others.

The [level](quality.md) sets the limit. A group has one to three people.

| Level | Groups at most | Up to | Kinds of people |
|---|---|---|---|
| Least | 5 | 40 m | 6 |
| Light | 7 | 45 m | 6 |
| Medium | 20 | 65 m | 13 |
| Strong | 70 | 90 m | 30 |
| Full | 120 | 110 m | 30 |

Nobody stands within 25 m of a police check, so nobody hides it.

## Who may leave

Nobody vanishes while the camera shows them. `play/in_view.rs` keeps where the camera is and which way it looks, also when
the player looks back. It does not know about walls.

| Who | In the picture | Elsewhere |
|---|---|---|
| People of the town | Stay up to 1.8 times the distance in the table above | Leave from 1.12 times, or behind the player |
| Sellers and buyers | Stay up to 1.6 times their distance, before others who are nearer | The ones farthest away leave first |
| Sellers and buyers who are new | Come from half their distance on | Come at once |
| A client whom another rider takes | Walks to the bike and rides away on it, up to 150 m | Is gone at once |

A rider with three clients or a mattress has no seat left, so they do not stop for anyone.

## Try it

`just demo people morning`, `noon`, `evening` or `night`. `noon` starts at the lycée. Add `--at bar`, `--at market` or another place.

No file has a clip for sitting. `show/sitting.rs` bends the legs of whoever sits, by the length of their own legs.

180 people take about 0.3 ms in each step of the rules on a slow server core. Far from the player, their
feet follow the ground only in one step out of eight, because the ground takes the most time.
