# Crashes

What a hit does to the player's bike, and to what it hits. The rule is in `crates/sim/src/shock.rs`, and that for
people and animals who cross in `crates/sim/src/crossing/down.rs`. People elsewhere follow the same numbers, in
`crates/sim/src/bystander.rs`. How many parts break is another rule, in `crates/sim/src/crash.rs`, and neither changes the other.

## Weights

| Thing | Kilograms |
|---|---|
| Bike with its driver | 185 |
| One client | 65 |
| Bench | 20 |
| Goat | 30 |
| Someone on foot | 60 |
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
| Someone on foot, faster than 8 m/s (29 km/h) | It falls in the same way |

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

## People and animals

A bike faster than 2 m/s (7 km/h) knocks over every person it touches. Nobody jumps away from it: whoever stands in
its way stays there with fright. They still look before they step on the road. A slower bike only pushes people aside.

A hen gets away from a bike slower than 8 m/s (29 km/h). Above that, she jumps later.

| Hit by the bike | Effect |
|---|---|
| Anyone on foot, children included | Is thrown aside, rolls, lies there, gets up, complains and walks on |
| Hen | Rolls over once, lies on her side, gets up and runs off |
| Goat | The same. A softer hit than 3 m/s only makes it run |
| Zebu | Stops the bike, sways and stays on its feet. The herd hurries away |
| Handcart | Stops the bike and sways |

An animal that falls takes 0.8 m/s from the bike, and its handlebars shake. It breaks nothing. Everyone near hears it.

A person costs the driver more:

| Speed of the bike | What it does to the bike |
|---|---|
| 2 to 8 m/s (7 to 29 km/h) | It loses about a third of its speed and wobbles. From 7.2 m/s on, or 5.8 m/s with a client, a part can break |
| More than 8 m/s | It falls, everyone on it is thrown off, and parts can break. The faster and the heavier, the more. The client can walk away |

Each broken part costs its price under `[repairs]` in `data/tariffs.toml`. Other riders who hit someone fall too, but
their bikes do not break.

### What people want for it

Whoever saw the player knock someone over comes to the bike once it stops, day and night. They stay there until this ends.
However many people fell at one place, they ask once.

| The driver | What it costs |
|---|---|
| Pays with the button, or with the key R, at rest or on foot | `crowd` under `[hits]` in `data/tariffs.toml`, in cash first |
| Goes 25 m away, or makes them wait for 60 s | Nothing now. The police look for him |
| Leaves the game, or takes the way to another map | The same as riding away |
| Does not have the money | He cannot pay, so he can only go |

The next check takes `fled` under `[hits]`, on top of what the check costs. Then it is forgotten. A thief in uniform knows
nothing about it. When the driver gets away from a corrupt officer or rides around the check, the officer after that one
takes it.

A line under the money says what people want, that the police look for the driver, and what the check took. Until the
driver pays or goes, the key R does nothing else. Hens, goats and hits by other riders cost nothing. Each saved
game keeps whether the police look for the driver, in the text `witnesses`.

### People at the markets

The sellers behind the goods and the people who shop fall in the same way. So do clients who wait or walk home, people who
come to look at a crash, and the owners of [yards](layout.md#shortcuts-through-yards). A guard on his chair does not, and neither
do the owner of the bike and the mechanic at their work.

Whoever made room or fell walks back to their place, around whatever stands in the way. While a bike stands there, they
wait beside it. Try it with `just demo crash market`.

### People who walk through the town

They follow the same rule. They still jump away from cars. The others of the group wait until whoever fell is back with them. See [People of the town](townsfolk.md).

### Who lies there

| Who | Slides for 1.5 s, then lies there for | Gets up in |
|---|---|---|
| Person | 6 to 10 s | 0.8 s |
| Animal | 4 to 7 s | 0.8 s |

They stir a little while they lie there. Nobody has a wound. Whoever is in the way of the next bike rolls aside, and a
goat gets up sooner. The driver, the other riders and a client who stays are back on their bikes after 3.9 s, or the
ride would stop.

## The shock wave

A hit that makes the bike fall sends a ball of pressed air out from it, at 18 m/s for 0.4 s. The air has no colour.
It only bends the street behind the edge of the ball for a moment. The softest fall bends it by 10 cm, and a hit that
takes 14 m/s by 22 cm. The signs for the thumbs stay straight. It pushes nothing.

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

A client who has had enough falls with the bike, [lies there](#who-lies-there) like the others in the street, and
walks home. One who stays comes back to the seat. Nobody bleeds or has a wound. During this time nobody gets on the
bike, and the driver cannot get off.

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
on the bike at rest. A button shows the price. The key R does the same, but [people who want money](#what-people-want-for-it) and a small part of the
bike go first. The crew takes 12 seconds, and the street opens once the pole stands. The price is
`repair` under `[poles]` in `data/tariffs.toml`. Whoever cannot pay takes another street.

Each saved game keeps the poles that lie in the text `poles`: where each one stood, where it points, its
height and the nights left. A pole that is paid for stands at the next start.
Each map has its own part of that text. The nights pass on every map, also where the player is not.

## When others hit the player

- A driver of a car needs 0.8 seconds to react to someone who cuts in right before the car. So it hits a player who
  crosses too late. A driver who sees the player in time stops.
- A moto-taxi or a car also knocks over the driver on foot. He slides, gets up and walks on after about four seconds.
  Meanwhile he can do nothing else. It costs no money. In a bar, or while he pays or works, nothing hits him.

## Where the code is

| File in `crates/game/src` | Does |
|---|---|
| `play/knock.rs` | Moves the bike |
| `bike_motion/hit.rs` | Shows the crushed front, the back that goes up, and the fall |
| `play/floored.rs` | Says who is not on their feet after a hit |
| `play/bystanders.rs` | Lets people beside the street fall and walk back |
| `play/run_over.rs` | Lets others run over the driver on foot |
| `play/witnesses.rs`, `show/witnesses_view.rs` | Ask for money after a hit, and show the line and the button |
| `witnesses.rs` in `crates/sim/src` | Says who has to pay, and when |
| `lying.rs` in `crates/sim/src` | Says how long they lie there |
| `show/floored_view.rs` | Shows people and animals who fall, and clients who fall off for good |
| `show/thrown.rs` | Shows those who are thrown off, on their way |
| `show/riders_fall.rs` | Lays down the bike of another rider |
| `show/air_wave.rs`, `air_wave.wesl` | Bends the picture for the shock wave |
| `show/rocks.rs` | Rocks cars, trees, zebus and handcarts |
| `play/fallen_poles.rs` | Lets a pole fall, and closes the street |
| `play/fallen_poles/repair.rs` | Takes the money, and puts the pole up |
| `play/fallen_poles/memory.rs` | Keeps the poles between two starts |
| `play/fallen_poles/elsewhere.rs` | Keeps the poles of the other maps |
| `show/poles_view.rs` | Shows the torn cables |
| `show/poles_view/button.rs`, `show/pay_button.rs` | Show the button with the price |
| `wares.rs` | Says how heavy each part of a stall is |
| `show/tumble.rs` | Bends the bones of whoever falls |
| `show/view/jolt.rs` | Shakes the camera |
