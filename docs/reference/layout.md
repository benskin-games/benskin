# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, [the maps](town-plan.md#other-towns) and the gates between them, the map with its streets, buildings and [kinds of earth](soils.md), the shape of the ground, the [forest](forest-village.md#the-forest), how a bike rides, other moto-taxis and what their riders think of the driver, how fast the driver walks and runs, cars on the main roads, a touch between two bikes, what weight does in a [crash](crashes.md), what a hit does to a bench, the springs of each bike, a bike in the air, people and animals who cross, animals at the puddles, potholes, puddles, goats, weather, client comfort, money, clients who flee, thieves who steal a parked bike, purchases, simulated days, the lines of the passengers, officers, bandits, runaway clients and other riders | No engine |
| `crates/game` | App, bike, clients who get on, pay or flee, the purse and the kiosk, broken parts, thieves who steal a parked bike and the chase after them, people who move house with their things, the counter of the repair shop, what the game keeps between two starts, police checks, other moto-taxis, cars that drive, people who work beside the street, people and animals who cross, models of animals, passengers and pedestrians that walk, wait, wave, ride and run, with the things they hold, models of the houses, stalls and trees, uneven ground, the asphalt, earth, cracks and paint that it shows, tufts of grass and stones beside the roads, the ground and the town around the bike, speed bumps of asphalt and of rubber, street with potholes, puddles and goats, the bank at the edge of the ground, wooden bench that breaks, stalls, tables and goods that fly apart, street lamps, power poles and pylons with their cables and the low wires that stop a bike, switch of the headlamp, bulbs of shops and stalls, the glow around them, model of the bike and how it moves, model of the driver on it, the driver who gets off and walks, or whom a crash throws off, light of each hour, light that the ground sends back, sky with a pale horizon, rain, splashes, spray and dust, the water that shines on a wet street and on puddles, cameras, picture mode, input, settings and their page, marks and hints for the thumbs, signs above the clients, texture limits of each tier, frame log, the count of [what takes the memory](../how-to/track-memory.md) | Bevy, Avian, `crates/sim`, `crates/streaming` |
| `crates/game/assets` | The clean models with the other coats of the zebu, and `SOURCES.txt`: where each one comes from. `just` adds [the font](#the-settings-page) | `benskin-assets` |
| `crates/streaming` | [Texture streaming](texture-streaming.md), and what is near the viewer. Knows nothing about Benskin | Bevy |
| `crates/bake` | The tool that turns each texture into every size, with BC7 and ETC2 encoders | Bevy, for PNG and KTX2 |
| `crates/bench` | Frame time measurements of any 3D scene: see [the bench](bench.md) | Bevy |
| `crates/updater` | Desktop updates | Velopack |
| `android/` | Hand-written Gradle project for the Android APK | Android SDK, NDK, Gradle |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `site` | The public page with the downloads, and the privacy page | Nothing |
| `web`, `Trunk.toml` | The page of [the browser version, which nobody publishes](budgets.md#no-browser-version), its loading bar and messages, and how it is built | Trunk |
| `scripts` | The checks of the size of each build and of the models' source file, the message when the browser game stops, the comparison of two bench reports, [the memory of a running game](../how-to/track-memory.md), the budget check and the history of the nightly bench, the version, date and commit on its page, the length of the store texts, the test of a desktop update, the oldest Linux that the game starts on, the download of the font, the download of Blender for the daily build, and the Android build | Node, cargo-ndk, Gradle |
| `docs/stores` | Drafts of the store texts, forms and image lists | Nothing |
| `docs/decisions` | Architecture decisions | Nothing |

## Ports and adapters

Each part knows only the parts above it. [Decision 0005](../decisions/0005-give-the-game-ports-and-adapters.md)
says why.

| Part | Folder in `crates/game/src` | Holds |
|---|---|---|
| Rules | None: they are in `crates/sim` | What the game decides, without an engine |
| Ports | `ports` | What the game asks of the device, as traits: keep a text, fill the screen |
| Adapters | `adapters` | One answer for each device: a file, the storage of a browser, the memory of a test |
| Play | `play` | What moves. It calls the rules, and never what draws |
| Show | `show` | What the player sees, hears and touches |
| Root | `app.rs`, `lib.rs`, `bin` | Picks the adapters and joins the plugins |

`ports` and `adapters` hold the saved texts, `play` most of what moves, and `show` what the player sees. The
other modules are still in `crates/game/src`, and move one area at a time. `lib.rs` keeps the old name of each module that moved. `crates/streaming` already has this shape.

`just parts` fails when a file uses a part that it may not know: `play` never uses `show`, and only the
root picks an adapter. It does not check the modules that are still outside the folders, nor the tests.

The fixed step, which holds the physics and the rules, runs on one thread. So does the work before each picture. `play/one_thread.rs` says why.

Inside that step, only solid things have a fresh `GlobalTransform`: those with a body or a collider. The
others keep the one of the last frame. To know where such a thing is, read its `Transform`, or ask
`TransformHelper`. `play/places.rs` says why.

A file of code has 400 lines at most. `just lengths` fails on a longer one. The files that are still
longer are in `scripts/long-files.txt`, and none may join them. To split a file:

- cut by what each part does, never by a number of lines;
- keep the public names where they were, with `pub use`;
- put long tests in a `tests.rs` beside the code.

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |
| `android-vulkan` | Off | Debug Android builds only: force Vulkan |
| `android-gl` | Off | Debug Android builds only: force OpenGL |
| `android-test` | Off | Optimised debug-signed Android test builds: frame logging on |
| `bench` | Off | Adds `crates/bench` and the ride of `just bench`. No store build turns it on |
| `demo` | Off | Adds [`just demo`](../how-to/try-one-thing.md), with its keys N and H. No store build turns it on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |
| `BENSKIN_RELEASES` | Where the game looks for updates, instead of GitHub. Only `just update-test` sets it |
| `BENSKIN_COMMIT` | The commit that a bench report names. `just bench` sets it |
| `VERSION` | The version on the browser page: `local` by default, required when `CI` is set |

## Start at another hour

The day goes from 7:00 to 22:00 in 30 minutes, and the night from 22:00 to 7:00 in 18 minutes. To start
later, give the hour as a number from 0 to 24. An hour before 7 is in the night after the first day:

| Where | Example |
|---|---|
| Computer, `just bench` included | `BENSKIN_HOUR=20.5 just play` |
| Browser | `?hour=20.5` at the end of the address |

## Controls

These are the controls of the first start. [The player can change them](#the-overview-of-the-controls). The one
table that says which key or button does what is `crates/game/src/play/bindings.rs`.

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Left Shift, held with the throttle | Ride slowly, at 18 km/h. A faster bike coasts down to it |
| T, held | [The turbo](#the-turbo). It opens the throttle too |
| Left Ctrl or J, held | [Stand on the footrests](suspension.md#in-the-air), for jumps and landings |
| Down arrow or S | Brake. Once the bike has stopped, hold to reverse slowly |
| Left and right arrows, or A and D | Steer |
| Move the mouse after a click | Look around. The click captures the mouse, and Escape frees it as it opens the settings. The other pages free it only while they are open |
| Space | Sound the horn. Hold it for a long one |
| Middle mouse button, held | Look back behind the bike |
| Left thumb, dragged sideways | Steer |
| Left thumb, a quick tap | Sound the horn |
| Right thumb, held | Accelerate |
| Right thumb, slid down | Brake. Once the bike has stopped, hold to reverse slowly |
| Gamepad left stick | Steer |
| Gamepad right trigger | Accelerate |
| Gamepad left trigger | Brake. Once the bike has stopped, hold to reverse slowly |
| Gamepad lower button, held | The turbo |
| The flame on the screen, held | The turbo, for the thumb that accelerates |
| Gamepad left stick, down | Stand on the footrests |
| Gamepad left stick, pressed | Sound the horn. Hold it for a long one |
| Gamepad right stick | Look around |
| Gamepad right stick, pressed | Look back behind the bike |
| E, or the upper button of a gamepad | Get off the bike once it has stopped, and get back on beside it |
| Q and Z, or the upper right and upper left buttons of a gamepad | Only with [manual gears](#the-gears): the next gear and the lower one. Then right on the cross kicks, down on the cross ends the day, and the overview and the picture mode have no button |
| X, or the upper right button of a gamepad, or the button with a kicking man | [Kick an animal away](#a-kick), on foot or from the bike |
| R, or the left button of a gamepad | On foot beside the bike, [mend a small part](#repairs-at-the-roadside) |
| G, or the right button of a gamepad | On foot beside the bike, [pay someone to look after it](#a-parked-bike-can-be-stolen) |
| B, or the upper left button of a gamepad | At rest without a client: [end the day here](#the-end-of-the-day) |
| N, only in `just demo` | Skip to the next change of weather |
| H, only in `just demo` | Skip one hour, and go from the night back to the morning |
| C, or right on the cross of a gamepad, or the button with a question mark | Open or close [the overview of the controls](#the-overview-of-the-controls) |
| Escape or P, or Start on a gamepad | Open or close [the settings page](#the-settings-page). On the large map, Escape closes the map. On the first start, Select on a gamepad opens the page |
| M, or up on the cross of a gamepad | Open or close [the large map](#the-map) |
| F, or down on the cross of a gamepad | Only in the desktop game: stop the ride for [the picture mode](#the-picture-mode), or go back to it |
| V, or Select on a gamepad | Go to the next [camera](#cameras). The game saves it |
| F2 | Swap what the left and right thumbs do. The game saves it |
| F3 | Change the look speed. The game saves it |
| F4 | Turn looking up and down upside down. The game saves it |
| Both thumbs, slid together until they nearly touch, when the bike has stopped | The same swap |
| Both thumbs, landed together and at rest, when the bike has stopped | The bike waits one second, or as long as the hint to swap shows, then accelerates |
| 1, 2, 3 | Pick the low, medium or high [quality tier](quality.md) |
| F1 | Go to the next quality tier |

On foot, these controls move the driver, and nothing else changes place on the screen:

| Key | Action |
|---|---|
| Arrows, or W, A, S and D | Run that way, as seen by the camera |
| Left Shift, held with them | Walk |
| Left thumb, dragged, or the left stick | Walk that way. Further out, the driver runs |

Looking around never changes where the bike goes. The camera glides around the bike at the same
distance. Two seconds after the last look input, it comes back gently behind the moving bike.
While the bike is stopped, the camera stays where the player left it. A wall or the ground in
the way brings the camera closer instead. So does a pillar or a pole within 60 cm of the camera.

## Animals who flee, attack or make friends

Each dog, goat and hen beside a street has one nature. The same game always gives the same animal the same
nature. Two dogs who live together share it.

| Nature | Of 12 homes | What it does |
|---|---|---|
| Shy | 6 | Runs from people on foot, and from a bike that passes close. It comes home 5 seconds after they are gone |
| Cross | 3 | Attacks, as the next table says |
| With an owner | 2 | Stays beside a seller at her stall, and looks at the driver. Without a free stall near it, it is shy |
| Friendly | 1 | Lets the driver come near, then goes with him |

Someone on foot frightens a dog from 5 m, a goat from 4 m and a hen from 3 m.

To make a friend, the driver gets off within 5 m of the animal and stays near for 3 seconds without running.
It hops, and a dog barks once. Then it follows him on foot and runs beside his bike. It goes home when he is
28 m ahead, or 65 m from its home. The next time it sees him, it comes at once. A saved game does not keep
the friend: he meets it again.

| Cross animal | Attacks | Top speed | How to get away |
|---|---|---|---|
| Stray dog | Bikes, also those of other riders. People who come within 3 m | 34 km/h | On the bike: ride faster, or stop. On foot: step back when it stares |
| Goat | The same | 27 km/h | The same |
| Hen | People on foot, also the driver off his bike | 15 km/h | Run, or get back on the bike |

[A kick](#a-kick) ends the attack of each of them.

A cross dog or goat first looks at the bike, and runs once it has passed. A bite makes the bike wobble and
slow down a little, and the animal takes a scrap of trousers home. It breaks nothing, but every client on the
bike gets angry at once: they shout, show it above their heads and give no tip. A client who was already angry
gets off without paying. A chase without a bite costs nothing. A cross dog or goat stares at someone on foot for
1.2 seconds, then bites once.
It goes no farther than 8 m from its home for that. A cross hen goes for whoever comes too close, and
sometimes for someone who only stands near. Then people run across the road. No animal touches the driver
while he pays or mends.

The rule and its numbers are in `crates/sim/src/chase.rs` and its folder. The animals live beside the streets
of the neighbourhood, never on the open road. `just demo animal` shows each nature.

## A kick

The driver can kick an animal away, on foot and from the bike while it rides.

| Where he is | Whom he reaches |
|---|---|
| On foot | An animal about 1.5 m away. He turns to one that attacks him, also behind him. He leaves a calm one behind him alone |
| On the bike | An animal beside the bike, on both sides. The bike wobbles a little |

One that attacks comes first, then the nearest. The button is on the screen while a kick would hit.

| Animal | What it does |
|---|---|
| Dog, goat, hen, duck, cat, egret | Lets go, rolls over once, lies on its side for 4 to 7 seconds, gets up, and runs away |
| Pig, zebu, donkey, camel | Stays on its feet, and runs away or moves on faster |

An animal that attacked runs for 4 seconds, goes home, and rests there for 25. Nobody can kick an animal
that lies on the ground, or the same animal again within 2 seconds. No animal is hurt, and a kick earns
nothing and costs nothing. The driver never kicks people or chicks.

The rule is in `crates/sim/src/kick.rs`. An animal feels a kick as the worst of all noises, so it flees as
[the noises](noise.md) say.

## Shortcuts through yards

Four ways between two streets go through a yard, a passage or a veranda. They save time and leave
the police checks out. `crates/sim/src/shortcut.rs` has the rule. [The map](map.md#shortcuts) says where they are.

| What the driver does | What the owner does |
|---|---|
| Rides through | Shouts from beside the way |
| Knocks over a pot or a bench | Asks for its price at once |
| Rides through 3 to 5 times in a short time, or fewer times when things break | Warns him, once |
| Rides through after the warning | Closes both ends for three days: with a rope, the next time with benches, then with a rope and a dog that only barks |
| Comes in although it is closed | Keeps it closed for three days more |
| Stays away for some days | Forgets, one step each night |

A barrier never appears within 22 m of the driver. The road around always stays open. The ground shakes a client,
who gets off when the driver does not slow down.

## Animals at the puddles

| Animal | At the water |
|---|---|
| Pig | Rolls in the mud in the middle, twice, then drinks |
| Goat, dog, zebu | Drinks at the edge, for 6 to 12 seconds |

About three puddles in ten have nobody. An animal waits beside the road and goes to the water when no
bike comes for 9 seconds. It runs back before a bike is there, or before the driver on foot
is. A bike that passes 2 m away or stands
does not disturb it. Nobody rides over an animal, so these animals cost no money and break nothing.
They stay beside the road when their puddle is dry.

The rule and its numbers are in `crates/sim/src/watering.rs`.

## Animals beside the streets

| Animal | Where it lives |
|---|---|
| Cat | In front of kitchens, stalls and bars |
| Two ducks | In front of houses and rooms to rent |
| Two egrets | In the grass beside streets of houses, new quarters and quiet streets |
| Donkey | In the grass beside quiet streets and in the old quarter |
| Camel | In the grass beside the road out, 100 m from a police check. There is only one |
| Zebu, goat | In the pens of a cattle market, three zebus or six goats in each. Six more zebus are tied under its shed |

An animal stands, then strolls to another place of its own ground. It runs there when a bike comes
closer than 7 m. A cat or a duck also runs from the driver on foot at 3 m, and an egret at 8 m. A donkey and
the camel are used to people. It never goes on a road, and nobody rides over it. So these animals change nothing in
a ride, and only show from the Medium level up. The player sees a small one from 45 m and a large one
from 90 m.

The zebus and goats of a market are for sale. They do not run from a bike, and never leave their pen. They
show on every level: from 160 m, and from 45 m on Low.

The rule and its numbers are in `crates/sim/src/strays.rs` and its folder.

## Cameras

| Camera | Where it is |
|---|---|
| Behind | 8 m behind the bike. The first start uses it |
| Close up | 4 m behind |
| Far | 14 m behind, and higher |
| 3/4 view | 7 m away, behind and to the right, so that the side of the bike shows |
| From above | 16 m above |
| Driver's eyes | Above the handlebar, with a wider picture. It leans a little with the bike |

On foot, each camera follows the driver in place of the bike. The driver's eyes become the close-up.

## The picture mode

Only the desktop game has it: neither the browser version nor the Android app does. It stops the ride, and the
player flies the camera around it. The button with a camera, under the one of the headlamp, opens it. The map, the
money, the hints, the text bubbles and the faces above clients go away. When the player leaves, the ride goes on
and the camera goes back to it.

| Action | Keyboard and mouse | Gamepad |
|---|---|---|
| Turn | Drag with the left button | Right stick |
| Move | Arrows, or W, A, S and D. With Left Shift, slowly | Left stick |
| Go up or down | Space or C | Right or left trigger |
| Zoom | Wheel, or + and - | Right or left bumper |
| Take the picture | Enter | Lower button |
| Hide the buttons, or show them again | B. A click also shows them | Left button |
| Go back to the ride | F or Escape | Right button, or Start |

The camera stays within 25 m of where it was, above the ground and in front of the walls. It passes through
whatever moves, such as a rider.

The picture is a PNG in the folder `Benskin`, inside the folder of the system for pictures. No picture replaces
another.

## The speed

On flat ground, only the engine and the air limit the player's bike. Downhill, the throttle asks for
144 km/h at most. On flat tar it reaches 100 km/h after about
18 seconds of open throttle, and about 130 km/h in the end. The town slows it down: traffic, holes, bumps
and bends. The faster the bike, the wider it turns and the longer it brakes.

| What | How it changes the speed |
|---|---|
| The throttle | Half of it keeps the pace of a town, about 25 km/h. Only the last part opens the engine fully |
| Riding slowly, on Shift | 18 km/h |
| A bad engine, a hill, two clients, luggage | The engine wins less against the air, or the bike brakes longer |
| A loose mudguard, an old bike | The bike reaches only a share of the speed |

The gears shift by themselves, and the player hears it. The other riders keep to 50 km/h. The numbers are in
`crates/sim/src/riding.rs` and `crates/sim/src/gears.rs`. They are choices for the game, not measurements.

### The gears

At first the bike shifts by itself. On a computer, the player can shift: the settings have a row for it, and
a phone does not. The number of the gear is then beside the speed. It turns yellow when the next gear pulls
harder.

| Gear | Ends at | Pulls well from |
|---|---|---|
| 1 | 25 km/h | 0 km/h |
| 2 | 47 km/h | 15 km/h |
| 3 | 72 km/h | 28 km/h |
| 4 | 104 km/h | 43 km/h |
| 5 | The engine and the air | 63 km/h |

In a gear that fits, the engine wins a fifth more against the ground than it does by itself. The last gear
gives nothing extra, so the top speed stays the same. In a gear that is too high, it has as little as a quarter of its
push. A bike that is too fast for its gear slows down on its engine. There is no clutch and the engine never
stops. A bike that stands still goes back to the first gear.

## The turbo

While the player holds it, the bike gains speed two to three times as fast. The brake is stronger than the turbo.

| What | Value |
|---|---|
| A full turbo lasts | 3 seconds |
| An empty one is full again after | 9 seconds |
| It starts again from | A third of its charge, once the player has let go |

One bar beside the thumb that accelerates holds the speed and the turbo. Its light line is the speed, up
to 144 km/h, and its yellow line is what is left of the turbo. The flame is the button. It is bright when
the turbo can start or pushes. The turbo costs no money. A faster bike turns wider, brakes longer, hits
harder and shakes the client more. Only the player has one, and the numbers are in `crates/sim/src/turbo.rs`.

## The springs and jumps

[Suspension, jumps and standing](suspension.md) says what the springs of each bike take, and what a driver who
stands can do in the air.

## Grass

Grass holds a bike back, so the road is always the faster way. The bikes of other riders follow the same
rule. The thicker the grass, the stronger it is.

| What | On the road | In thick short grass | In the highest grass |
|---|---|---|---|
| Most that the throttle asks for | 144 km/h | 58 km/h | 25 km/h |
| The same for other riders | 50 km/h | 42 km/h | 25 km/h |
| Sharpest turn | 100% | 90% | 70% |
| Speed of the hands on the handlebar | 100% | 86% | 60% |

A bike also gains speed more slowly in it, and rolls out sooner. No grass stops a bike: even a tired engine
gets out of the highest one on the steepest hill. What grows between the trees of the forest counts too, but its
paths are free. The numbers are in `crates/sim/src/grass.rs`, and they are
choices for the game, not measurements.

## A slow driver

A tired or a drunk driver answers late. The bike then does what the player asked a moment ago: the
handlebar, the throttle and the brake alike. His hands also turn the handlebar more slowly.

Each cause sets its own `Reaction` in the resource `Reactions`, and the bike drives with all of them
together. The delays add up to half a second at most. Nothing makes a driver faster than a rested and
sober one. The rule is in `crates/sim/src/reaction.rs`, and `play/reaction.rs` applies it.

## Bars

The driver goes into a bar on foot. A button with a glass shows in front of it, and the key that gets him
off the bike opens the door too. He walks up the step and over the veranda while the camera watches, and
the next picture is the room. Any press goes on to the end of the walk.

At the counter there are three drinks: a large beer, a strong alcohol and a ginger juice. Their names are
invented. A glass sways in his hand, and the player lifts it when it is in front of the mouth. Too early or
too late, and he spills it, and has paid all the same. The more he has drunk, the more it sways.

Alcohol gives nothing back. This is all it does:

- [The bike answers late](#a-slow-driver).
- The police stop him more often, smell it and fine him, and he gets away from them less often.
- The picture sways. After a fine, a line on the screen says that the police smelt the alcohol.
- The landlady serves no alcohol to a man who is too drunk.

It goes away with time, and with a night of sleep. The juice costs money and time, and changes nothing else.
Everyone in a bar is an adult.

The street goes on while he is inside: the day passes, a client waits, and a thief may come for the bike.

| What | Where |
|---|---|
| What a drink costs and does | `crates/sim/src/drink.rs`, with the prices in `data/tariffs.toml` |
| The visit | `play/bar.rs`, as the component `AtTheBar` on the driver on foot |
| How drunk he is | `play/drunk.rs`, as the resource `HowDrunk`, which the savings keep |
| The room, the people and the camera | `show/bar_view.rs` and its folder |
| The drinks, the glass and the words | `show/settings_page/bar.rs` and its folder |

The room is on a layer of its own, at the place of the bar. The camera shows either the room or the street.
Try it with `just demo bar`.

## The foot on the ground

| Who | When the bike stands still |
|---|---|
| The driver | Puts his left foot on the ground. The bike leans a little on that leg |
| Other riders | Put their left foot on the ground. Their bike stays upright |

The foot goes down below 0.5 m/s, and back to its peg above 1 m/s. It follows the ground beside the bike. It is
only a look: the ride does not change.

## Getting on and off

| Who | How |
|---|---|
| The driver | Holds the handlebar, bends forward and brings one leg over the seat. With a client behind him, the leg goes over in front |
| A client | Walks to the bike, steps on the footrest, holds the shoulder of the driver and rises. Then the other leg goes over the seat, with a bent knee |
| The market trader and the businesswoman | Turn around and sit down sideways, always on the left. From the other side, they walk around the back |

To get off, they do the same backwards. It takes the driver 1.3 seconds, and a client 1.3 to 2.2 seconds, by their
hurry. A client who waits a few metres away first has to walk. The bike stands still meanwhile, and the client blames nobody
for that time. Someone who jumps off a moving bike, or is thrown off, does none of this.

The times are in `crates/sim/src/climb.rs`. No clip shows the movement.
`show/climbing_view/` bends the bones between the pose on foot and the one on the seat. A new person needs no
new clip.
The leg that goes over is given by the angles of its hip and its knee, in `moves.rs`. A test fails when a
hip or a knee goes further than in a healthy adult.

To see it: `just demo bike gets-off`, `just demo client waits` and `just demo client gets-off`.

## The headlamp

L switches the lamps of the player's bike. So does left on the cross of a gamepad, and the button
under the one of the settings. The button blinks when it rains or is dark and the lamp is off.

At nightfall the lamp turns on by itself, and in the morning it turns off. In the rain, the player must
do it.

Other riders and the cars that drive turn theirs on in the rain and in the dark. One rider in seven has a
lamp that does not work. A
rider who keeps their line flashes the lamp when it is already on.

The light starts at the glass of the model. It turns with the handlebar, leans with the bike, and hangs
down when the lamp is broken. The lamp behind the bike shines brighter while the driver brakes.

| Light | Where its place comes from | What draws it |
|---|---|---|
| Lamps of the player's bike | The parts `headlamp_glass` and `tail_lamp` of the model, or a usual place without them | `lamps/vehicles.rs` |
| Lamps of other riders | `BIKE_LAMPS` in `lamps/vehicles.rs` | `lamps/vehicles.rs` |
| Lamps of cars that drive | The parts `headlamp_glass` and `tail_lamp` of the model, which also shine by themselves | `cars_view.rs` |
| Light of all these on the road, and its streaks on a wet one | The same glass | `beams.rs` and `beams.wesl` |
| Bulbs of shops, and fires of cooks | `Look::bulbs` and `Look::fires` | `lamps.rs` and `lamps/fires.rs` |
| Street lamps | `GLASS` in `lamp_post.rs`, which makes the pole, the arm and the glass | `lamps.rs` |
| Glow around each of them, and the lit glass of headlamps and tail lamps | The same place | `glow.rs` |
| Streak of street lamps, bulbs, fires and tail lamps on a wet road | The same place | `beams/gleams.rs` |

These files are in `crates/game/src/show`. A new lamp of a vehicle needs a `Glow`, and `Throws` to light the road.

Every light has three parts: what shines, the area it lights, and its reflection on wet ground. The field
`surface` of a `Glow` says what shines: a point, a glass, or a mesh that shines by itself. Close by, a glass
or a mesh shows as a surface with a halo. Far away, it shows as a point.

## Rivals and colleagues

The other riders want the same clients. They remember how the driver treats them, also after a new start.
No screen shows it: the player hears it in a greeting or an insult.

| What the driver does | What they think of him |
|---|---|
| Leaves a client to a rider, within 25 m and with a free seat, also behind one client | Better |
| Takes a client whom a rider already bargains with | Much worse |
| Stops first and takes the client | Nothing changes |

| They call him | Before a check | When two want a client |
|---|---|---|
| Colleague | One of them always warns him | They take their time and never talk badly of him |
| Stranger, as at the start | Someone warns him 6 times out of 10 | One in ten needs half the time |
| Rival | Nobody warns him | Six in ten need half the time, and say that his bike is worth nothing |

The rule is in `crates/sim/src/colleagues.rs`. A rule that needs to know whether a rider helps calls
`Respect::helps`. It also knows riders who broke down and the queue at a bus station, which the game does
not show yet.

## Repairs at the roadside

Beside the bike, the driver mends a small part himself: the mudguard, the seat, the mirror, the chain or
the tail lamp. It is free, takes a few seconds for each part, and a client on board waits. The wheel, the
headlamp, the engine, the brakes and the springs need
[the repair shop](#the-counter-of-the-repair-shop).

A bent wheel pulls the bike to the right. A plate says so for eight seconds when the wheel bends, and
again at the next start when it is still bent. A whole bike goes straight.

## A parked bike can be stolen

A thief can come while the driver is off the bike. The player always sees or hears him first:

| Step | What the player sees or hears | How long |
|---|---|---|
| He hangs around | A man comes and stands beside the bike | 7 seconds |
| He works on it | A noise, wherever the driver is, and a red sign with a padlock | 5 seconds, or 20 with a padlock |
| He rides off | He is on the bike, with his face covered | A chase of 20 seconds at most |

A thief leaves as soon as the driver is within 4 m, unless the driver counts money. He never comes while a
client sits on the bike, and two clients guard it until the second one leaves too. Nobody new gets on during
the chase. These places and things keep the bike:

| Protection | Price | What it does |
|---|---|---|
| Colleagues at a stand of moto-taxis, beside a lit crossroads | Free, but often a walk away | A thief never touches the bike |
| Someone who works there, such as at the kiosk, a shop or a stall | A small sum each time | Nobody comes for 45 seconds |
| Padlock | Bought once | A thief gives up, unless it is dark and nobody is there |

Thieves come four times as often in the dark as under a lamp or by day. Bars see the street at night, and
shops by day.

If the thief rides off, a colleague may come by. At a stand, one always does. The player then rides the
colleague's bike, and has their own back once they are close to the thief. Without a colleague, or after a
lost chase, the owner lends an old bike, and its price is a debt. It reaches 80% of the top speed, and its engine pulls less. The
player's own bike waits at [the repair shop](#the-counter-of-the-repair-shop) until they buy it back.
Nobody is hurt.

The rule is in `crates/sim/src/theft.rs`, and the prices are in `data/tariffs.toml`. `just ride` shows what
each habit costs.

## The end of the day

The driver can end the day at any place, at rest and without a client. The game then saves everything, and
the next start goes on from there. At 22:00 the same page opens once, as soon as nobody sits on the bike
and no chase goes on. The page says how likely a theft is, and how well the driver sleeps, before the
driver decides:

| Where the bike sleeps | Price | Risk | The driver sleeps |
|---|---|---|---|
| At home, beside the row of rooms with the house sign on the map | Free, but the driver has to ride there | None | Well |
| At a house that rents a room for a night, with a pale house sign on the map | The highest | None | Well |
| Anywhere else, with a guard for the night | A sum each night | None | Badly |
| Beside colleagues at a stand of moto-taxis | Free | Low | Worse |
| Where someone works under a lamp | Free | Real | Worse |
| Any other place | Free | High | Worse |

A padlock divides the risk by four. There is one chance for the whole night. If the bike is gone in the
morning, the owner lends an old one, as after [a theft by day](#a-parked-bike-can-be-stolen).

A broken bike stays broken overnight. On this page, the driver can pay to repair it, with the cash first
and then the phone. Nobody repairs on credit: the money pays as many parts as it can. In the morning, the
page lists every cost of the night, their sum, and what the driver has or owes.

The rule is in `crates/sim/src/night.rs`. `play/theft/night.rs` applies it, and
`show/settings_page/night.rs` shows the page. The prices of the guard and of the room are in
`data/tariffs.toml`.

### Work through the night

Nobody has to sleep. The driver may ride on after 22:00, for as many days as he likes. At 7:00 the owner
takes his share, and the next day starts at once. The bike is not repaired.

### Focus

A bar beside an eye, at the bottom of the screen, shows how attentive the driver still is. It hides while
the bike answers at once and more than 70% is left:

| What happens | What it does to the bar |
|---|---|
| An hour awake | Lowers it. A whole day of work, 15 hours, takes 40% |
| Alcohol | Lowers it, by as much as it slows him down |
| Calm: four minutes without a shock | Lowers it a little, as if he had been awake for two more hours |
| A shock: a bite, a crash, a hard brake, or a shout, a bark or a crash near him | Raises it at once by up to 35%. It wears off in 90 seconds at most, and costs him up to 40 minutes awake |
| A night in a safe place | Fills it again, and costs nothing |
| A night beside the bike, or of less than 7 hours | Fills only a part |

| Color of the bar | What the player notices |
|---|---|
| Cream | The bike still answers at once |
| Yellow | The bike answers [late](#a-slow-driver) |
| Red | It answers later still. After 22 hours awake his eyes close for a moment, again and again |

After 36 hours it gets no worse. A shock keeps his eyes open, and takes up to half of a tired driver's
delay away. It never helps a drunk one. The rules are in `crates/sim/src/focus.rs` and `fatigue.rs`.
`play/tired.rs` applies them, and `show/focus_view.rs` shows them.

## What the bike can carry

| Thing | What the player sees | What it does |
|---|---|---|
| Umbrella | It opens by itself in the rain, and closes after it. It stays closed in a strong sun | [Nobody minds the rain](#rain-without-an-umbrella), and the client keeps the patience of a dry day. While it is open, a fast bike turns wider |
| Luxurious finish | A red seat with a backrest, lamps that shine, and caps on the wheels | Nothing more yet |

The game loads the model of a thing only when the bike has it.

The pole of the umbrella does not show from the driver's eyes, or from any camera closer to it than 0.75 m. It
would cover the middle of the road. The open cloth stays over his head.

## Rain without an umbrella

People who wait make up their mind once the bike is within 30 m. Their answer comes from the seed of the
game, so the same person says the same thing again.

| Answer | How many | What the player sees | What ends it |
|---|---|---|---|
| Refuses | 4 of 10 in the heaviest rain, fewer in a light one | A red sign with spikes and an umbrella. They stop waving, and shake their head at a bike that stops | The end of the rain, or an umbrella on the bike |
| Hesitates | The others | A yellow sign with an umbrella | The bike stands beside them for up to 1.8 s, depending on the person |

The rain also shows on those who are in it, less in a light rain than in a torrential one:

| What | How it works |
|---|---|
| Clothes | They get darker and shine. They are soaked after 20 s of the heaviest rain, and dry 90 s after the rain, or 40 s in a strong sun. A fall into deep water soaks at once |
| Backs and heads | The driver, his client and the people who wait duck under the drops |
| Drops on the picture | Small ones stay, and large ones run down. None is in the middle, nor on the signs for the thumbs. The lightest quality level has none, and the picture mode hides them |
| Sound | Under the umbrella, the rain is half as loud |

A client without an umbrella also loses patience sooner, as before. The rule is in
`crates/sim/src/drench.rs`. `play/drenched.rs` applies it, and `show` draws it in `wet_clothes.rs`,
`duck.rs`, `rain_sign.rs` and `lens_drops.rs`. To try it: `just demo weather refuses`, `hesitates` or
`soaked`, and `just demo bike umbrella`.

## The counter of the repair shop

[Every repair shop](map.md#the-repair-shops) has one. It opens when the driver, off his bike, has stood at the shop for one second, and it stops the ride. It
opens once for each visit. The kiosk for mobile money serves him the same way, without a screen.
After he pays, he counts the money for a few seconds before he can walk again. While the settings show, it waits until the player closes them.

| What | How it works |
|---|---|
| Repair | Shows only when a part is broken. It repairs every part that the money can pay |
| Umbrella, luxurious finish | Bought once, and [they stay on the bike](#what-the-bike-can-carry) |
| Trail bike, scooter, giant, kéké, cargo tricycle | Bought once each. After that, the card [swaps the bikes](bikes.md#how-the-player-gets-another-bike), for nothing |
| Padlock | Bought once. It [holds up a thief](#a-parked-bike-can-be-stolen) |
| Own bike | Shows only while the player rides the old bike of the owner. It comes back from the scrapyard with everything that was on it |
| Pay in cash, pay by phone | Each one uses only its own money. A debt on the phone does not stop a payment in cash |

A finger or the mouse presses a card, then a way to pay. On a keyboard or a gamepad, left and right choose
a card, and up and down a way to pay. Enter or the lower button pays, and Escape leaves. A client on
board waits for each repair and each purchase.

`check.png` and `padlock.png` in `crates/game/assets/icons` are the SVG icons of `benskin-assets`.
`umbrella.png` and `finish.png` are its images `bike-umbrella` and `bike-luxury`, without their background.
`trail.png`, `giant.png`, `keke.png` and `cargo.png` are pictures of the models of [those bikes](bikes.md).

## What the game keeps between two starts

The player can keep three games. [The settings](#the-settings-page), the controls and
[the quality tier](quality.md) belong to the player, so all the games share them.

| What belongs to one game | Name of the text |
|---|---|
| The money, a debt included, the things on the bike, its broken parts, whether it is the old bike of the owner, the number of the day and its hour, how tired the driver is | `savings` |
| How the owners of the yards feel about the driver | `yards` |
| The ridden roads, the places and the point on the map | `map` |
| What [the other riders](#rivals-and-colleagues) think of the driver | `riders` |
| Whether [the police look for the driver](crashes.md#what-people-want-for-it) after a hit | `witnesses` |
| [The seed](#the-seed-of-a-game), and how often the player started the game | `seed` |

The first game uses these names, and the others add their number: `savings-2`, `map-3`. The text `games` says
which game the player played last. All of them lie in the same place as [the quality tier](quality.md).

The game saves the `savings` when anything but the hour changes. The hour is there so
that a new start does not skip the fee of the evening.

`crates/game/src/play/games.rs` has the games. What belongs to one game takes its store from `Games::store`, and
reads it again in the schedule `OpenGame`.

## The seed of a game

Each new game draws one seed. From it, each behaviour that is left to chance gets a seed of its own, so two
games never look alike. `crates/sim/src/seeds.rs` lists the behaviours.

| Kind | Behaviours | When the player comes back to the game |
|---|---|---|
| Lasting | The weather of each day, who crosses the main street and where, the homes of the animals, the animals of each puddle, the looks of the riders, when a thief comes | The same |
| Passing | The clients, where they go, who flees and who minds the rain, the bandits, how riders and cars drive, the police, which parts break, what each animal does, dust and sounds, who shops at a market | Drawn again |

The map is the same in every game, so that players learn the town.

The seed 0 is the standard game, where each behaviour uses its own number as it is. Tests and `just bench` play
it, as nothing draws a seed without `SeedsPlugin`. To play a game again from its first start, give its seed.
The log names it at each start.

| Where | Example |
|---|---|
| Computer | `BENSKIN_SEED=7 just play` |
| Browser | `?seed=7` at the end of the address |

A new behaviour adds its name to `Behaviour`, and never keeps a number of its own. In the game, it asks
`Seeds::of`. What it puts in the street at the start must come again in `OpenGame`, after `ReadSeeds`.

## The choice of a game

It opens at each start, once there is a saved game, and the ride waits. A new player rides at once. Each card shows the day, the
money and how many parts of the bike are broken. The game played last is marked.

| Action | Keyboard | Gamepad |
|---|---|---|
| Mark another game | Left and right arrows, or A and D | Left and right on the cross |
| Go on with it, or start one in an empty place | Enter or Space | Lower button, or Start |
| Begin a new game in an empty place | N | Left button |
| Open the settings | Escape | Select |

When all three places are full, a new game replaces the marked one. The page asks first, and Enter keeps the
game.

## The settings page

It opens at any time, also on the first start, over the map and during a ride. Once a ride has started,
it goes on behind the page. Nobody holds the bike then, so a player who opens the settings in the
traffic pays for it. Before the first ride, the game waits.

The page is a rail on the left, as high as the window, and the street stays in sight beside it. When
the full screen is on, the page covers the whole screen.

The page has four tabs: the game, the graphics, the dashboard and the sound. A press, Tab, or a shoulder
button of a gamepad goes to another one.

| Row of the game | Values |
|---|---|
| Camera | The six cameras above |
| Look speed | 50% to 200% |
| Up and down | Normal or inverted |
| Thumbs | Normal or swapped |
| Gears | Automatic or manual: [the gears](#the-gears). Only on a computer |
| Controls | Opens [the overview of the controls](#the-overview-of-the-controls) |
| Language | French or English, for this page, the words of the hints and what people say. The first start uses French |

| Row of the graphics | Values |
|---|---|
| Picture | The three [quality tiers](quality.md). What each one draws depends on the platform |
| Full screen | Off or on. Every start is in a window, so the game does not save this one |
| Relief | Auto, on or off. The [relief](model-look.md) of what people built |
| Rounder shapes | Auto, on or off. More triangles on round things |
| Sharpness | 50% to 100% of [the pixels of each side](quality.md#the-pixels-of-a-phone), at first 100%. Less gives more frames per second. Text stays sharp. Only on a computer |
| Town names | As in the dashboard. Only on a screen less than 404 px high, which has no room for it there |

Auto follows [the level](quality.md) of the picture, and the page says what that gives. Relief shows from
Medium up, and rounder shapes from Strong up.

The dashboard is what lies over the street during a ride. While the player changes it, the small map,
the bike and the money show beside the page. A page that covers the screen has no room for them.

| Row of the dashboard | Values |
|---|---|
| Map | The small map: hidden, or 75% to 200%. M opens the large one in any case |
| Map position | Bottom left, bottom right or top left. Only when no thumb needs the corners, on a screen at least 361 px high |
| Bike condition | [The drawing of the bike](#the-state-of-the-bike): hidden, or 75% to 200%. Only on a screen at least 361 px high |
| Money | At times (when it changes and while the bike has stopped), always, or never |
| Money size | 75% to 200% |
| Money position | Top, top left or bottom. It stays clear of the small map and of the bike |
| Thumb hints | Yes or no. The marks under the thumbs stay. Only without a map position, so not on a computer |
| Faces | Yes or no, for the worried and the angry face above a client |
| Town names | Bottom right, bottom left or hidden. The name stays clear of the small map, the bike and the speed |

The player hears each volume while they choose it.

| Row of the sound | Values |
|---|---|
| Bike and voices | 0% to 100% |
| Street and weather | 0% to 100% |
| Bar radio | 0% to 100% |
| Gamepad vibration | On or off. [The gamepad shakes](#a-gamepad-that-shakes) at first |

Up and down go to another row, and left and right change it. A finger or the mouse presses the
arrows of a row. The game keeps each other choice in the same place as [the quality tier](quality.md).

The row of the full screen only shows where the player has the choice, and where the screen is high
enough for it. The Android app always fills the screen, and Safari on an iPhone never does. In a
browser, Escape also leaves the full screen.

The font is Baloo 2, under the SIL Open Font License. It is not in git. `just font` downloads it, checks
its SHA-256 and puts it in `crates/game/assets/fonts` with its licence. Each recipe that builds the
game for a player runs it first. After a bare `cargo run` without it, the page and the hints have no words.

## The overview of the controls

It says what each key, button or thumb does, with the player's own choices. It fills the screen, and the ride
goes on behind it. It first shows the device in use: the keyboard, the gamepad or the thumbs. Left and right show
another one.

**Change the controls**, or Enter, goes on to the page that changes them. Each action has two keys and one part of
a gamepad. The player picks a box, then presses the new key.

| The player presses | What the page does |
|---|---|
| A key that is free | Puts it in the box |
| A key of another action | Says which action has it. The same press again swaps the two |
| F1 to F4, 1, 2 or 3 | Says what the key always does |
| A stick, for something that lasts no time, such as the headlamp | Asks for a button |
| Escape, or Start on a gamepad | Stops waiting |

- **Reset all** brings the first controls back. A finger or the mouse can press it.
- Menus, the large map and the picture mode keep their own keys, so nobody can lock themselves out. Escape and
  Start always open the settings.
- The stick that steers also walks. The other stick looks around, unless the player gave it something else to do.
  Without a stick that steers, the buttons that ride also walk.
- A key has the name that the player's own keyboard gives it, once the game has seen it pressed.
- A browser keeps Ctrl and Alt for itself, so only the other builds offer them.

The game keeps the controls in the same place as [the quality tier](quality.md), under the name `controls`. A text
that it cannot read gives the first controls.

## The text

| Size | Use |
|---|---|
| 18 px | Every line, and nothing is smaller |
| 24 px | The last change of the money, and the name of the large map |
| 32 px | The name of a page |

Text is cream or yellow on charcoal, or charcoal on yellow. What a person says is charcoal on cream. The red of the bike never carries text.
A test in `crates/game/src/show/ui.rs` holds each pair to a contrast of 4.5, the level AA of WCAG. It
puts the plate over white, the worst street.

## The map

The small map is a circle over the street. It turns with the driver and keeps him in its middle. A
click, a touch or M opens it over the whole screen and stops the ride. There, north is at the top, and the
map goes on over [the whole country](#the-map-of-the-country).

| What | When it shows |
|---|---|
| Houses, trees and the goods of the traders | Always on the small map. On the large one, where the driver has been |
| The main street and the road out, in yellow, and the heavy axis, in orange | From the first day |
| Any other street, as a shortcut: white, or brown dashes for an earth road | Once the driver was on it, 15 m from every crossing |
| A [shortcut through a yard](#shortcuts-through-yards), in brown dashes | Once the driver was in the middle of the yard |
| The road that the driver already rode, in blue | From then on, in steps of 10 m |
| A blue tick | At each shop, bar, bank, kiosk or repair shop where he stopped, and where a client got off. The nearest 48 |
| Shops, bars and banks | As many as have room, where the driver has been. A larger map shows more |
| The kiosk | Always |
| The nearest repair shop | Always. When it is far, its sign waits at the edge |
| The other repair shops | Where the driver has been. The small map shows all of them |
| Where each client on the bike goes | While they sit there. When it is far, its sign waits at the edge |
| The same sign, fainter: where someone who waves wants to go | While one client is on the bike, from 45 m before the person who waves |
| The point that the player picked, a red flag | Until the driver is 12 m from it. When it is far, its sign waits at the edge |
| The bike | While the driver is on foot. When it is far, its sign waits at the edge. It goes away when a thief rides off on it |
| The names of the streets | On the large map, when there is room. The team has not chosen them yet |

The game keeps the shortcuts, the ridden roads, the visited places and the picked point in the same
place as [the quality tier](quality.md).

On the large map:

| Input | What it does |
|---|---|
| A tap or a click | Pick a point. Within 30 m of a known road, the point is on the road. A tap on the flag takes it away |
| One finger or the mouse, dragged | Move the map |
| Two fingers, or the mouse wheel | Zoom |
| The buttons +, – and the arrow | Zoom, up to the whole country, and go back to the driver |
| Arrows or WASD, + and – | Move the map, and zoom |
| Space | Pick the point under the cross in the middle |
| Gamepad left stick, triggers and South | Move the map, zoom, and pick the point under the cross |
| M, Escape, P or Enter, or Start or East on a gamepad | Go back to the ride |

On a computer the small map is at the bottom left, unless [the settings](#the-settings-page) move it.
While the thumbs need the lower corners, on a
touchscreen or for the hints of a gamepad, it is at the top left.

The map is a drawing of the streets and the buildings in `crates/sim/src/map.rs`, in the manner of a
printed street map. It uses no map data from the real world. `crates/game/src/show/mini_map/paper.rs` draws it at the start, at 2 pixels for each metre.

### The map of the country

All towns, villages and roads lie on one map, each where [the country](town-plan.md#where-a-map-lies-in-the-country)
has it. It is dark at first, and the driver uncovers it:

| What he does | What it uncovers |
|---|---|
| Rides along a road | 110 m on both sides, as far as the small map shows |
| Brings a client or a house move to its place | 250 m around it |
| Stops at a shop, a bar, a bank, the kiosk or the repair shop | 250 m around it |

A quest can uncover a place in the same way: it calls `Known::visit`. The rule is in
`crates/sim/src/known/seen.rs`. It reads the ridden roads and the visited places that the game already keeps, so
a saved game from before has its map at once.

The great river goes on where the driver never was, so that it shows the way to the next town. The map draws
it for 250 m from a place where he saw it. When he saw it on both sides of a part of up to 2,600 m, the map draws the
whole part. Only its banks show there, also around the lake. The rule is in `crates/sim/src/known/river.rs`, and
`crates/game/src/show/mini_map/river.rs` draws it.

The name of a town shows once the map is smaller than 0.45 pixels for each metre. Beside it stands the
share of its streets that the driver saw. The name of a village beside a road has smaller letters and no
share. It shows once the driver was there, on a map between 0.12 and 0.45 pixels for each metre. A question mark stands behind a gate that he saw but never took. It does not
say what is there.

The signs that he needs show in the dark too: where his clients go, his picked point and his bike. So do
his home, the kiosk and the nearest repair shop. On a map smaller than 0.3 pixels for each metre, only these signs
remain, so that the shape of the towns shows. He picks a point only on the map where he is.

Another thread draws the other maps when the large map opens, at half a pixel for each metre, one after the
other: `crates/game/src/show/mini_map/country.rs`. `just demo map everything` shows them all.
The bush around every map lies under all of them, so a road goes on from one map to the next. `just demo map gate`
shows such a place.

### What the map keeps to itself

It never shows the police or the bandits: [strangers](#strangers) look like any client on it. A client who plans to flee has a place to go too, so the
map gives nobody away.

The red line is the normal way of the client on the bike. While the bike is empty, it is the one of the
nearest person who waves. The large map also shows what each one pays: see [what a ride pays](#what-a-ride-pays).

A client goes to the front of a real building. The ride takes from 10 seconds to 3 minutes on the normal way,
and short rides are more frequent. The first client of a game goes straight on.

The client is there within 15 m, and pays when the bike stops. A driver who rides more than 40 m
past has to come back.

The signs `map-*.png` in `crates/game/assets/icons` are `icons/map-*.svg` of `benskin-assets`, drawn at 96
by 96 pixels.
`get-off.png`, `get-on.png`, `kick.png` and `flame.png` are the icons of the same names, at the same size.
`money.png` is `icons/money.svg`, drawn at 64 by 64 pixels.
`bike-parts.png` holds eleven drawings of `icons/bike*.svg` side by side, each 128 by 128 pixels, in white
instead of `wall_cream`, because the game gives the colour.
The three `picture-*.png` beside them are drawings for [the first start](quality.md#pick-a-tier).

## What a ride pays

Someone who waves shows the price and the length of the normal way over their head, from 45 m on. The price
follows the weather and the hour until they sit. Then it stays.

The normal way is the one that most riders take: quick, and around dark or bad streets when that costs
little. The price only counts that way, and never the one that the player rides. A player who knows a
shorter one is paid the same for less time.

| Part of the price | What it counts on the normal way |
|---|---|
| Start | The same for every ride |
| Distance | Each kilometre |
| Accidents | Bad surface and busy streets |
| Thieves | Streets without light. By day it is much less |
| Police | Each place where a check can stand. The map does not show them |

Then the whole price moves by 20% at most, up or down:

| It goes up | It goes down |
|---|---|
| Rain | The quiet hours after noon |
| The rush in the morning and in the evening | A client who has time |
| A client in a hurry | A client who bargains well |
| A client who bargains badly | |

A calm client adds a tip. The formula has no longest ride, so it also fits a ride between two towns.
The amounts are in `[income]` of `data/tariffs.toml`, the rule is in `crates/sim/src/fare.rs`, and the normal
way in `crates/sim/src/destination/normal.rs`. `just ride` prints the price of rides of several lengths.

### What rich quarters add

Clients who wait in three quarters look at the bike and at the name of the driver. They add a share to the
price, on top of the 20%:

| Quarter | Adds at most | From | To |
|---|---|---|---|
| Around the ministries | 60% | 7:00 | 17:00 |
| Villas | 40% | 6:00 | 21:00 |
| Beside the banks of a heavy axis | 25% | 8:00 | 16:00 |

| The player decides | The player does not decide |
|---|---|
| How clean the bike is. From 40% mud on, the bonus is gone | The hour |
| How the last clients felt. Each ride counts for a fifth | How busy the quarter is on this day |
| Where to look for clients | Who waits there |

Nobody pays less than the usual price. The tag over the client shows the bonus, or what is missing: a clean bike or happy
clients. The price follows until the client sits. A game keeps the name of the driver.

The shares are in `[income.standards]` of `data/tariffs.toml`, the rule is in `crates/sim/src/standards.rs`, and
`crates/game/src/play/good_name.rs` gives it the bike and the driver.

## The state of the bike

A small drawing of the bike lies beside the small map while a part is broken. A whole bike shows nothing. It has no words.

| The drawing | What it means |
|---|---|
| A grey part | It is whole |
| A yellow part | It is broken, and the driver mends it himself |
| A red part | It is broken, and needs the repair shop |
| A part that blinks | It broke in the last 4 seconds |
| The edge of the plate | The colour of the worst broken part |

`Part::ALL` in `crates/sim/src/parts.rs` is the list of the parts. A new part needs its cell of
`bike-parts.png` in `crates/game/src/show/bike_plate.rs`. The cells are, from 0: the whole bike, headlamp, wheel,
mudguard, seat, mirror, engine, chain, brakes, shocks and tail lamp.

## Two clients at once

A bike has two seats, and [the giant](bikes.md#six-clients-on-the-giant) has six. [The kéké](bikes.md#three-clients-in-the-kéké) has three, and the cargo tricycle one. The rule is in `crates/sim/src/pair.rs`.

| What | With two clients |
|---|---|
| How the second one gets on | The bike stands still next to someone who waves for one second. Riding on refuses them |
| Place, [price](#what-a-ride-pays) and patience | Each client has their own. The player chooses the order of the two stops |
| The first client | Waits 10 seconds more while the second one gets on |
| Patience of each client | 60% of the usual one, until one of them gets off |
| Brakes | 80% of their strength |
| Bumps | Each client feels them 15% harder |
| A crash | Breaks more parts |
| An honest officer | Fines the driver, even with valid papers. Each client after the first costs `crowd_fine` in `data/tariffs.toml` |

`just ride` compares a driver who takes everyone along, one who takes nobody and one who chooses.

## When a client gets off

Whoever got off walks beside the road to the door nearest to the place they asked for, and goes
inside. A client who got off because of the ride takes the nearest door. So does one who fled, once
they are out of breath. They walk around a car that stands in their way, and wait for one that
comes. Nobody vanishes in sight: the game only removes someone in the street more
than 45 m from the bike and behind the camera. The door of each building is in
`crates/game/src/show/town_look.rs`: a new model needs its own. A house with stairs
in front also needs `Look::stairs`, the height of each corner of that way.

## Strangers

Two men wait beside the road like clients: one in a cap, one in an open shirt. Most of them pay. A few
are bandits, and everyone on the street knows three clues. An honest stranger can show one of them.

| Clue | What the player notices |
|---|---|
| Vague | He names no clear place, and names a second one close to the first |
| Never bargains | He takes the first price |
| Followed | A second bike stays close behind |

No button asks for a choice. How the player rides is the answer:

| Answer | What the player does | With a bandit | With an honest stranger |
|---|---|---|---|
| Refuse | Rides on while he talks. He gets on after 2.5 s | Nothing happens | The fare is lost |
| Reroute | Rides through a lit crossroads | He gets off, and takes nothing | He pays as usual |
| Drop off | Stops at the side of the road, 3 m or more from its middle | He gets off, and takes nothing | He gets off angry, and does not pay |
| Go on | Stops at the place he named | He takes the cash. The picture goes black first | He pays |

A stranger rides alone: he only gets on an empty bike, and nobody gets on beside him.

A robbery costs the cash and time, never a wound, and mobile money stays. The rule and the chances are
in `crates/sim/src/bandit.rs`, the times in `data/tariffs.toml`. `Cast` in
`crates/game/src/play/strangers.rs` picks the stranger for a test or a picture.

## Moving house, and pigs from the market

Some clients take their things along: two suitcases, a mattress and a bag, or a whole room. Beside any
market, some bring a large pig home, alive. Their things stand beside them, so the player sees from the
road what the ride will be. A driver with [the cargo tricycle](bikes.md#heavy-loads-in-the-cargo-tricycle) gets
sacks and fridges too. The rule is in `crates/sim/src/moving.rs`.

| What | How it works |
|---|---|
| The way | Across the town, 350 to 2,000 m: the longest takes over three minutes. Three in ten go to the next town, about 5 km. The tag over their head says its name |
| The fare | The [price of the normal way](#what-a-ride-pays), as for everyone. Each thing adds `piece`, and a pig `animal`: see `[moving]` in `data/tariffs.toml` |
| Another town | The client names the gate, then the end of the road, then their new home. What fell before a gate is lost |
| The bike | Brakes, pulls and grips less with each thing. A pig counts as four, and sticks out on both sides |
| The ropes | Each hard jolt loosens them. The load leans first, and then the thing on top falls |
| A pig | Struggles every 14 s, pulls the bike to one side and loosens the ropes. Below 5 m/s, it does so much less |
| The client | Has three times the usual patience, never flees, and rides alone |

No button asks for a choice. How the player rides is the answer:

| Answer | What the player does | What it costs |
|---|---|---|
| Refuse | Rides on | Nothing |
| Tie the ropes | Stands still for 3 s at most | Time |
| Go back | Stands next to what fell for 1 s, up to 3.5 m away | Time |
| Leave it | Rides on | The client keeps `lost`, `lost_heavy` or `lost_animal` back from the pay |

`just ride` compares a driver who refuses, one who never looks back, one who ties the ropes all the
time and one who looks back. `Everyone` in `crates/game/src/play/moving.rs` picks the luggage for a test
or a picture.

## On the screen

The game draws these buttons, and the map.

| What | When |
|---|---|
| The button that opens the settings | At the top right, always but on the settings page and at the counter. The first start has its own |
| The button with a question mark, for [the overview of the controls](#the-overview-of-the-controls) | Beside the one of the settings, while the player rides. On a narrow screen, below the other buttons |
| The button of the headlamp | Under the one of the settings, while the player rides |
| The button that opens the picture mode | Under the one of the headlamp, in the desktop game |
| The button to get off | At the right, while the bike has stopped |
| The button to get back on | At the same place, while the driver on foot is beside the bike |
| The button to mend a small part | Under the button to get back on, while the driver can mend one |
| A thin, light mark | Under each thumb that touches the screen |
| Hints for the thumbs | Follow the last device used. Touch shows them under the thumbs. A gamepad shows them at rest. The keyboard shows none. They stop once the player has steered, accelerated and braked, or has used the keyboard. They come back when the game starts again |
| The hint to swap the thumbs | Once, for three seconds, when the bike stops, the device is touch, and the player knows the other gestures |
| A word above each hint | With the hint, on touch only: a gamepad has no thumb that slides |
| A yellow worried face | Above the head of each client who is not calm |
| An umbrella on a yellow or a red sign | Above someone who [minds the rain](#rain-without-an-umbrella) |
| A red angry face with spikes | For two seconds above the empty seat, when a client gets off because of the ride |
| What someone says, in a cream bubble beside their head | For 2 to 6 seconds: see [who speaks](#who-speaks) |
| A client who leans out of the bike | For three seconds or more before they can jump off with the fare |
| A yellow coin | Beside a client who is there and pays at the next stop. Above a client who fled, while the player can still catch them |
| Cash in yellow, which a thief could take, and mobile money in cream | At the top, for two seconds when the money changes, and while the bike has stopped |
| The name of a town or a village | In a lower corner, for five seconds after the player rides into it. A road has no name, but each village along it has one. The name of such a village comes back only after the player was 30 m outside it |
| The last change of the money, in FCFA | Under both amounts, for two seconds |

## What the player hears

Any part of the game asks for a short sound with the message `Heard`. A sound with a place is softer
when it is far. Everything goes silent while the ride is stopped or the game is in the background.
On Linux, `show/sound/loudspeaker.rs` opens the loudspeaker on a thread of its own, because PipeWire
sometimes never answers. The game starts without waiting for it.

The files are in `crates/game/assets/sounds`, where `SOURCES.txt` says where each one comes from.

| Sound | When |
|---|---|
| Engine | Always. Its pitch follows the speed and the throttle |
| Street by day, market, street at night | By the hour, and near a street of traders |
| Rain | While it rains. It is softer under the umbrella |
| Wind | With the speed, and before the rain |
| Rivers and the sea | Near the water: see [what the water sounds like](water.md#what-the-water-sounds-like) |
| Radio | Near a bar. Eight tunes follow each other, one for each style. A tune loads when the bike comes within 120 m of a bar |
| Horn | The player sounds it. Riders who hear it give way more often |
| Skid | The player brakes above 22 km/h |
| Splash | The bike enters a puddle |
| Light hit | A jolt from the road |
| Crash | The bike or a vehicle hits something. It follows from [what was hit, and how fast](noise.md#a-crash) |
| Goat, hens, zebu or pig that cries | It runs from a noise, a kick or a bike. Each kind cries once in 3.5 seconds |
| People who gasp | Two people or more react to a hard crash |
| A part that breaks | The headlamp, the mirror, the mudguard or the seat breaks |
| Theft warning | A client jumps off with the fare, or a bandit takes the cash |
| Man or woman who shouts | A client starts to complain. Also the man, when two bikes touch |
| Cry of fright | The bike scares someone who crosses |
| "Hey" | Someone who waits sees the bike with a free seat, also behind one client |
| Dog | It barks at night and when it chases someone. It growls as it bites, and at a driver who stays in the dark. It greets a new friend with a small bark |

## A gamepad that shakes

Each jolt that a client would feel shakes the gamepad once, for 0.15 seconds. A harder jolt shakes more. The
rule for the client is in `crates/sim/src/comfort.rs`, and there is no second one. After a shake, the hands rest
for 0.2 seconds, so a bad road never becomes one long shake.

Nothing shakes behind a page, when another window has the focus, or while the player uses the keyboard or the
screen. A gamepad or a browser that cannot shake does nothing.

## Who speaks

One person speaks at a time. The lines are in `crates/sim/src/story`, in one file for each person. The three versions of a joke
follow each other. A line that waits for a local confirmation (`unsure`) is never said.

| Who | When |
|---|---|
| A client | As they get on, and when they are there and pay |
| A client, after a silence | After a bump, stuck behind someone, in the rain, or on a calm street |
| A client | When an animal bites the driver |
| A client who will flee | With the clue, as they jump off, during the chase and when caught |
| A stranger | As they show a clue, and when the way changes: see [strangers](#strangers) |
| An officer | 40 m before the check, then about what the driver did |
| Another rider | While they bargain with a client whom the player could take, once one of them has the client, and before a check |
| Another rider, after a silence | As they pass a player whom they call a colleague or a rival, once a minute at most |
| The owner of a yard | When the driver rides in, breaks something, gets the warning, or comes to the closed way |
| Someone who [moves house](#moving-house-and-pigs-from-the-market) | As they get on, when the load leans, when something falls or is back, and when the pig struggles |

What happens now cuts small talk short. Someone who is out of the picture speaks from a box at the
top right, as clients do with the driver's eyes camera. On a narrow screen, the bubble is above the head.
