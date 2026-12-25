# Noises

Who hears what in the street, and what they do. The rule is in `crates/sim/src/noise.rs`.

Loudness is in decibels (dB), one metre from the noise. It falls by 6 dB each time the distance
doubles. Nobody further than 90 m reacts.

## What makes a noise

| Noise | Loudness |
|---|---|
| Quick press on the horn | 104 |
| Long press on the horn | 110 |
| Tyres that slide | 90 at 6 m/s, 97 at 14 m/s |
| Dog that barks | 100 |
| Someone who shouts: they jumped away from the bike, a client ran off with the fare, or a bandit took the cash | 94 |
| Crash | From the weight and the speed, see below |

The rain, the wind, the radio of a bar and the engine are part of the street: nobody reacts to them.

## A crash

`65 + 10 × log(weight) + 30 × log(speed) + sound of the two things`

- The speed is how fast the two came together, so it holds the speed of each one. A bike at 8 m/s that
  meets a bike at 8 m/s hits at 16 m/s.
- The weight comes from `crates/sim/src/shock.rs`, as for the push of the [crash](crashes.md). The
  lighter of the two counts most.
- Thin steel rings (4 dB more), flying goods too. An animal is soft (14 dB less).

| The player's bike hits | 2 m/s | 5 m/s | 10 m/s | 14 m/s |
|---|---|---|---|---|
| A goat | 74, scrape | 86, scrape | 95, scrape | 100, knock |
| A stall or a bench | 91, scrape | 103, knock | 112, crunch | 116, crunch |
| A zebu | 81, scrape | 93, scrape | 102, knock | 106, knock |
| A loaded handcart | 92, scrape | 104, knock | 113, crunch | 118, smash |
| Another moto-taxi | 94, scrape | 106, knock | 115, crunch | 119, smash |
| A wall or a pole | 97, scrape | 109, crunch | 118, smash | 122, smash |
| A car | 100, knock | 112, crunch | 121, smash | 125, smash |

| Loudness | Kind | Sounds like |
|---|---|---|
| Under 98 | Scrape | Paint against paint, high |
| 98 to 108 | Knock | Something bends |
| 108 to 116 | Crunch | Metal folds |
| Over 116 | Smash | Metal, glass and sheet steel at once, deep |

A heavy crash sounds deeper than a light one.

## What everyone does

A noise must be 8 dB louder than the street. The street has 62 dB by day, 45 dB at night and 66 dB in
the rain, so everyone hears further at night.

| Who | Looks | Starts from | Flees from |
|---|---|---|---|
| Grown-up on foot | Turns the head and the back | 84 dB | 104 dB |
| Child | The same | 82 | 98 |
| Rider, car driver | A rider turns the head | 90 | 106 |
| Dog | Turns to it | 84 | 100 |
| Goat | Turns to it | 80 | 92 |
| Zebu | Turns the head | 86 | 98 |
| Hen, chick, duck | Turns the head | 76 | 86 |
| Cat | Turns to it | 76 | 84 |
| Egret | Turns to it | 72 | 80 |
| Donkey | Turns to it | 84 | 96 |
| Camel | Turns to it | 88 | 102 |
| Pig | Turns the head | 82 | 92 |

| Who | When they start | When they flee |
|---|---|---|
| Anyone on foot | Ducks | Looks back once |
| With free hands, after a crash | Puts both hands on the head | |
| About to cross | Waits beside the road | Waits longer |
| On the road | Stands still for 0.7 s | Hurries to the other side |
| With a handcart on the road | Stands still for 0.7 s | The same: it is too heavy |
| On the way home | Stands still for 0.7 s | Runs to the door |
| Stall owner, after a crash | Throws her arms up | The same |
| Other rider, car driver, after a crash or a skid | Goes at half speed for some seconds | The same |
| Dog, goat or hen with a temper | A dog barks | Gives up the chase and runs away |
| Animal that drinks | Stops and leaves | Leaves |
| Cat, duck, egret, donkey, camel | Stops and looks | Runs to its furthest place |
| Goat on the road | Stands still for 0.7 s | Runs from the noise |

- A louder noise makes the reaction longer. Two people never react at the same moment.
- A stronger reaction goes on when a weaker noise comes.
- Everyone gets used to horns and barks: each one seems 4 dB weaker, down to 16 dB. It takes 8 s to
  forget one. Nobody gets used to a crash.
- A horn is nothing special for a grown-up: it seems 10 dB weaker. Riders answer it in their own way.

## Where the numbers come from

| Fact | Source |
|---|---|
| Mammals react above about 90 dB, and get used to a noise that comes back | [Penn State](https://noisequest.vmhost.psu.edu/noiseeffects-domesticanimals.html) |
| The startle needs a sudden noise of about 80 dB or more | [Startle response](https://en.wikipedia.org/wiki/Startle_response) |
| The horn of a motorbike has about 90 dB, and a busy street in Dhaka 95 dB | [The Daily Star](https://www.thedailystar.net/opinion/views/news/how-quiet-dhakas-horn-habit-3927661) |

These are estimates, not measures:

- the loudness of a crash: we found no measure of it for each speed
- the limits of each animal
- the loudness of a street in Douala or Yaoundé. The game takes a quieter one than Dhaka, or nobody
  would hear anything

## Where the code is

| File in `crates/game/src` | Does |
|---|---|
| `play/noise.rs` | Collects the noises and lets everyone hear them |
| `play/crossing.rs`, `play/chase.rs`, `play/hazard.rs` and others | Move whoever reacts |
| `show/startle.rs` | Turns heads, and puts hands on them |
| `show/sound/ride.rs` | Plays each crash |

Anything new that hits something writes a `Clash`: where, what, and how fast. The rest follows.
