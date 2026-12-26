# The former minister in the river

A catfish in a suit swims in the deep rivers. He was a minister once. He makes great speeches, and whoever
listens to the end loses money. The rules are in `crates/sim/src/riverside.rs`, and his shares of the cash
in `data/tariffs.toml`. The joke is about what crooks do: no line and no look points to a real person,
party or country.

## Who sees him

Whoever rides or walks within 30 m of the bank of a river follows it. The rivers of the country remember
how far and how often, from one day to the next. After every 100 m of new bank, he may show himself:

| The player | Chance on 100 m | On a trip of 1.5 km |
|---|---|---|
| Never followed a river | 0.2% | 3% |
| Made four trips of 2 km | 2% | 26% |
| Made twenty trips of 2 km | 4.6% | 51% |

To ride to and fro on the same bank counts once. A trip of 300 m counts as one more time. He speaks at most
once a day, and never comes up in a brook that one can ride through. No screen shows these numbers.
People tell of him instead: those who fish on the banks, other riders, and clients.

## What he does

No button asks for a choice. He calls the player from the water, 32 m ahead.

| The player | What happens |
|---|---|
| Rides on, also in the middle of his speech | Nothing. He may call again another time |
| Stops beside him and listens, with cash | After 4.5 seconds he takes a random share of the cash, insults the player and dives |
| Stops beside him without cash | He has a secret, for someone who comes back with cash. There is none |
| Stops beside him after a theft, with a client who fishes | The client catches him, and cooks him at home |

The money on the phone is safe from him. His share lies between `least` and `most` under `[fish]` in
`data/tariffs.toml`. Both are guesses that nobody has calibrated. After a theft he comes back with an
excuse, and steals again from whoever listens.

After the first theft, one in four of the clients who wait beside the street is a man who fishes, except those whom
the player sees at that moment. He pays
like anyone else, and he knows where the minister hides: the chance is at least 25% on 100 m, on any day. When he catches
him, the player gets nothing back. From then on this game has no minister, and people tell of the
soup.

The simulated days have no minister, because no simulated rider follows a river.

## Files

| File | What it does |
|---|---|
| `crates/sim/src/riverside.rs` | Who follows a river, and what the rivers remember |
| `crates/sim/src/riverside/minister.rs` | A meeting from the first word to the last, and how much he takes |
| `crates/sim/src/riverside/anglers.rs` | Where people fish: about every 340 m along a deep river |
| `crates/sim/src/story/river.rs` | All lines around him |
| `crates/game/src/play/minister.rs` | He comes, robs, dives or is caught. Its folder has the talk and what is saved |
| `crates/game/src/show/minister_view.rs` | His looks, and the people who fish |

`just demo fish calls` starts in front of him. The other units are `broke`, `excuses`, `caught`, `angler` and
`cooked`.
