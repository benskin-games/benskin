# Noises

Who hears what in the street, and what they do. The rule is in `crates/sim/src/noise.rs`.

Loudness is in decibels (dB), one metre from the noise. It falls by 6 dB each time the distance
doubles. Nobody further than 90 m reacts.

## What makes a noise

Each kind of noise means something else, so people answer each one in their own way. A louder noise of
the same kind makes a stronger and longer reaction.

| Noise | Loudness | People on foot |
|---|---|---|
| Crash | From the weight and the speed, see below | Want to see, understand and help |
| Someone calls for help: a client ran off with the fare, a bandit took the cash, or a thief rides off on the bike | 100 | Want to see and help |
| Dog that barks | 100 | Run away |
| Engine that roars after a calm moment | 92 | Turn their head |
| Someone who calls a moto-taxi | 88 | Turn their head |
| Horn | 104 for a quick press, 110 for a long one | Are annoyed: they shake their head and throw an arm up |
| Wheel in a puddle | 72 at 3 m/s, 85 at 14 m/s | Are annoyed when it is near |
| Tyres that slide | 90 at 6 m/s, 97 at 14 m/s | Get a fright |
| Glass or a part of the bike that breaks | 95 | Get a fright |
| Someone who had to make room for a bike, or was hit, and shouts | 94 | Get a fright |

The rain, the wind, the radio of a bar and an engine that runs evenly are part of the street: nobody
reacts to them.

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

The file that plays follows from the kind and from what was hit:

| What was hit | Scrape | Knock | Crunch | Smash |
|---|---|---|---|---|
| Metal or a wall | `crash-scrape` | `hit-light` | `crash-crunch` | `crash-smash` with `hit-hard` |
| Wood: a stall, a bench, a handcart | `crash-scrape` | `crash-wood` | `crash-wood` | `crash-wood` |
| A person or an animal | `crash-thud` | `crash-thud` | `crash-thud` | `crash-thud` |

A crash of 129 dB or more plays at full strength: a car at 19 m/s. Each 12 dB less plays half as strong.

## What everyone does

A noise must be 8 dB louder than the street. The street has 62 dB by day, 45 dB at night and 66 dB in
the rain, so everyone hears further at night.

| Who | Hears | Does | From |
|---|---|---|---|
| Grown-up on foot | Crash | Comes | 84 dB |
| | Call for help | Comes | 74 |
| | Dog | Flees | 82 |
| | Horn | Grumbles | 84 |
| | Puddle | Grumbles | 70 |
| | Skid, breaking part, shout | Starts | 84 |
| | Engine, call for a moto-taxi | Only looks | |
| Child | Dog | Flees | 76 |
| | Puddle | Grumbles | 70 |
| | Horn | Starts | 88 |
| | Engine, call for a moto-taxi | Only looks | |
| | Anything else | Starts, and stays back | 82 |
| Rider, car driver | Crash, skid | Starts | 90 |

A weaker noise only makes them look. Animals do not ask what a noise means. Only its loudness counts:

| Animal | Starts from | Flees from |
|---|---|---|
| Dog | 84 dB | 100 dB |
| Goat | 80 | 92 |
| Zebu | 86 | 98 |
| Hen, chick, duck | 76 | 86 |
| Cat | 76 | 84 |
| Egret | 72 | 80 |
| Donkey | 84 | 96 |
| Camel | 88 | 102 |
| Pig | 82 | 92 |

| Who | When they start, or come | When they flee |
|---|---|---|
| Anyone on foot | Ducks | Looks back once |
| With free hands, after a crash | Puts both hands on the head for some seconds | |
| About to cross | Waits beside the road and looks | Runs away from the dog |
| On the road | Stands still for 0.7 s | Hurries to the other side, or back when the dog is there |
| With a handcart on the road | Stands still for 0.7 s | The same: it is too heavy |
| On the way home | Stands still for 0.7 s, then walks slowly and looks | Runs to the door |
| Stall owner, after a crash | Throws her arms up | |
| Other rider, car driver, after a crash or a skid | Goes at half speed for some seconds | |
| Dog, goat or hen beside a street | A dog barks | Gives up what it does and runs away |
| Animal that drinks | Stops and leaves | Leaves |
| Cat, duck, egret, donkey, camel | Stops and looks | Runs to its furthest place |
| Zebu or goat in a pen of a market | Stops and looks | Runs to the other side of its pen |
| Goat on the road | Stands still for 0.7 s | Runs from the noise |

- A louder noise makes the reaction longer. Two people never react at the same moment.
- A stronger reaction goes on when a weaker noise comes.
- A horn seems 4 dB weaker to an animal, and a voice or an engine 6 dB. A bark seems 14 dB weaker, but
  only 6 dB to a dog.
- Animals get used to horns, barks and engines: each one seems 4 dB weaker, down to 16 dB. It takes
  8 s to forget one. Nobody gets used to a crash.
- Riders answer a horn in their own way.

## Who cries out

- A goat, a hen, a duck, a zebu or a pig cries as it starts to run. The player hears the nearest one of each
  kind, once in 3.5 s at most.
- People gasp together, when at least two of them react to a crunch or a smash.
- Nobody reacts to these cries.

## Who comes out to see

People run out of the nearest doors, within 34 m. The rule is in `crates/sim/src/onlookers.rs`.

| What happened | How many come |
|---|---|
| Scrape or knock | Nobody |
| Crunch, or a call for help | Half of the most |
| Smash | The most |
| The player [knocked someone over](crashes.md#what-people-want-for-it), and stops | Twice the most, also at night. They stay until the player pays or goes |

| Level of quality | The most by day | At night |
|---|---|---|
| Least, light | 2 | 1 |
| Medium | 3 | 2 |
| Strong, full | 5 | 3 |

- The first one comes right up to it and bends down to help. The others stand beside the road, 3 to 7 m
  away. After a hit on someone, they stand all around the bike, also on the road.
- They stay for 9 to 17 s, and go back to their own door.
- They leave sooner when the player rides on, and at once when a dog barks near them.

## Noises that the game does not have yet

| Noise | Loudness | What people would do |
|---|---|---|
| Thunder | Up to 120 close by | Start, and look for a roof |
| Horns of cars and other riders | 104 to 110 | Be annoyed |
| Whistle of the police | Not measured | Look, and riders stop |
| Megaphone, or music that starts | Not measured | Look, and some come |
| Generator that starts | Not measured | Look once |
| Goat, hen or zebu that cries out: the player hears it, the street does not | Not measured | Look |
| Burst tyre | Not measured | Start, as for a shot |

## Where the numbers come from

| Fact | Source |
|---|---|
| Mammals react above about 90 dB, and get used to a noise that comes back | [Penn State](https://noisequest.vmhost.psu.edu/noiseeffects-domesticanimals.html) |
| The startle needs a sudden noise of about 80 dB or more | [Startle response](https://en.wikipedia.org/wiki/Startle_response) |
| People turn to a noise that is new, start at one that is sudden and loud, and prepare to flee from one that means danger | [Orienting response](https://en.wikipedia.org/wiki/Orienting_response) |
| In Cameroon, few of the injured get care where the accident happened, and those whom people there helped lived more often | [BMC Emergency Medicine, 2024](https://doaj.org/article/1f1926cd347b49558f3ac74dbe49d007) |
| Horns add 2 to 5 dB to the noise of a city street | [Study in Nagpur](https://pmc.ncbi.nlm.nih.gov/articles/PMC4334595) |
| The horn of a motorbike has about 90 dB, and a busy street in Dhaka 95 dB | [The Daily Star](https://www.thedailystar.net/opinion/views/news/how-quiet-dhakas-horn-habit-3927661) |

These are estimates, not measures:

- the loudness of a crash: we found no measure of it for each speed
- the limits of each animal, and of each kind of noise for people
- how many people come, and how long they stay
- the loudness of a street in Douala or Yaoundé. The game takes a quieter one than Dhaka, or nobody
  would hear anything

## Where the code is

| File in `crates/game/src` | Does |
|---|---|
| `play/noise.rs`, `play/noise/bike_noises.rs` | Collect the noises and let everyone hear them |
| `play/onlookers.rs`, `show/onlookers_view.rs` | Bring people out of the houses, and show them |
| `play/crossing.rs`, `play/chase.rs`, `play/hazard.rs` and others | Move whoever reacts |
| `show/startle.rs` | Turns heads, puts hands on them, and throws an arm up at a horn |
| `show/sound/ride.rs` | Plays each crash |

Anything new that hits something writes a `Clash`: where, what, and how fast. The rest follows.
