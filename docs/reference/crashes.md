# Crashes

What a hit does to the player's bike, and to what it hits. The rule is in `crates/sim/src/shock.rs`. How many parts break
is another rule, in `crates/sim/src/crash.rs`, and neither changes the other.

## Weights

| Thing | Kilograms |
|---|---|
| Bike with its driver | 185 |
| One client | 65 |
| Bench | 20 |
| Goat | 30 |
| Another moto-taxi | 185 |
| Loaded handcart | 250 |
| Zebu | 350 |
| Car | 1,300 |
| Wall, pole | Never moves |

These are estimates, not measures. The lighter of two things gets more of the speed.

## What the bike does

| Hit | Effect |
|---|---|
| Slower than 2 m/s | The bike stops |
| Takes 5 m/s or less from the bike | It bounces back, turns along the obstacle and wobbles for 0.4 s |
| Takes more than 5 m/s | It falls on its side, slides, and the driver is thrown off |

A bump, a pothole, a bench and a goat do not knock the bike: they have their own rules.

## What the other side does

| Hit by the bike | Effect |
|---|---|
| Another moto-taxi, when the hit takes more than 5 m/s | Both bikes fall, and everyone on the other one is thrown off and gets on again |
| Another moto-taxi, softer | Both bikes wobble |
| Car, bus or lorry | It rocks on its springs, up to 6 degrees |
| Car of the police at a check | It stands still |
| Tree, lamp | It trembles |
| Pole of the power lines | It trembles, or it [falls](#when-a-pole-falls) |
| Stall, table, goods | Each part flies off by its own weight: a chair high and far, a full sack low |

## After a fall

| Seconds after the hit | What happens |
|---|---|
| 0 to 0.1 | The front gives way, and the bike stands against the obstacle. Two bikes push each other instead. The driver leaves the seat at once |
| 0.1 to 1.5 | The bike slides on its side, and the driver rolls |
| 1.5 to 2.3 | He gets up |
| 2.3 to 3.2 | He goes back to the bike |
| 3.2 to 3.9 | He lifts it |

Time never stops or slows down for a hit. Whoever falls stretches out: from 0.4 s on, hips and knees no longer fold.
Other people who fall get up 0.2 s one after the other.

He is never hurt. During this time nobody gets on the bike, and the driver cannot get off.

## When a pole falls

A pole breaks when the weight of the bike times its speed is more than 1,700 kg m/s. Its rule is in
`crates/sim/src/fallen_pole.rs`.

| On the bike | Speed that breaks a pole |
|---|---|
| Only the driver | 9.2 m/s |
| One client | 6.8 m/s |
| Two clients | 5.4 m/s |

The pole falls across the road, and up to 40 degrees the way the bike went. It turns away from
houses and parked vehicles. Without any room, it stands. It lies after 1.2 seconds, and its torn cables close
the street from one side to the other. Cars and other riders stop before it. A driver takes another
street, or looks for a way between the houses. After three nights the power company puts the pole up.

The cables of the pole come down with it, and a low wire that it held stops nobody until it stands.
A pole turns solid only when no bike and no driver is under it.

### Pay for the repair

A driver within 5 m of the pole or its cables can pay the crew of the power company. He is on foot, or
on the bike at rest. A button shows the price. The key R does the same, but it mends a small part of the
bike first. The crew takes 12 seconds, and the street opens once the pole stands. The price is
`repair` under `[poles]` in `data/tariffs.toml`. Whoever cannot pay takes another street.

Each saved game keeps the poles that lie in the text `poles`: where each one stood, where it points, its
height and the nights left. A pole that is paid for stands at the next start.
Each map has its own part of that text. The nights pass on every map, also where the player is not.

## Where the code is

| File in `crates/game/src` | Does |
|---|---|
| `play/knock.rs` | Moves the bike |
| `bike_motion/hit.rs` | Shows the crushed front, the back that goes up, and the fall |
| `show/thrown.rs` | Shows those who are thrown off, on their way |
| `show/riders_fall.rs` | Lays down the bike of another rider |
| `show/rocks.rs` | Rocks cars and trees |
| `play/fallen_poles.rs` | Lets a pole fall, and closes the street |
| `play/fallen_poles/repair.rs` | Takes the money, and puts the pole up |
| `play/fallen_poles/memory.rs` | Keeps the poles between two starts |
| `play/fallen_poles/elsewhere.rs` | Keeps the poles of the other maps |
| `show/poles_view.rs` | Shows the torn cables |
| `show/poles_view/button.rs` | Shows the button with the price |
| `wares.rs` | Says how heavy each part of a stall is |
| `show/tumble.rs` | Bends the bones of whoever falls |
| `show/view/jolt.rs` | Shakes the camera |
