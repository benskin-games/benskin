# Layout

| Path | Holds | Depends on |
|---|---|---|
| `crates/sim` | Rules of encounters, the map with its streets and buildings, the shape of the ground, how a bike rides, other moto-taxis, a touch between two bikes, what a hit does to a bench, people and animals who cross, potholes, puddles, goats, weather, client comfort, money, clients who flee, purchases, simulated days, the lines of the passengers, officers, bandits and runaway clients | No engine |
| `crates/game` | App, bike, clients who get on, pay or flee, the purse and the kiosk, broken parts and the workshop, police checks, other moto-taxis, people and animals who cross, models of animals, passengers and pedestrians that walk, wait, wave, ride and run, with the things they hold, models of the houses, stalls and trees, uneven ground, the asphalt, earth, cracks and paint that it shows, the ground and the town around the bike, street with bumps, potholes, puddles and goats, the bank at the edge of the ground, wooden bench that breaks, street lamps, model of the bike and how it moves, model of the driver on it, light of each hour, sky, rain, splashes, spray and dust, the water that shines on a wet street and on puddles, cameras, input, settings and their page, marks and hints for the thumbs, signs above the clients, texture limits of each tier, frame log | Bevy, Avian, `crates/sim`, `crates/streaming` |
| `crates/game/assets` | The clean models with the other coats of the zebu, and `SOURCES.txt`: where each one comes from. `just` adds [the font](#the-settings-page) | `benskin-assets` |
| `crates/streaming` | [Texture streaming](texture-streaming.md), and what is near the viewer. Knows nothing about Benskin | Bevy |
| `crates/bake` | The tool that turns each texture into every size, with BC7 and ETC2 encoders | Bevy, for PNG and KTX2 |
| `crates/bench` | Frame time measurements of any 3D scene: see [the bench](bench.md) | Bevy |
| `crates/updater` | Desktop updates | Velopack |
| `android/` | Hand-written Gradle project for the Android APK | Android SDK, NDK, Gradle |
| `data/tariffs.toml` | Every price and duration | Nothing |
| `web`, `Trunk.toml` | The page that hosts the browser version, its loading bar and messages, and how it is built | Trunk |
| `scripts` | The checks of the size of each build and of the models' source file, the message when the browser game stops, the comparison of two bench reports, the budget check and the history of the nightly bench, the version, date and commit on its page, the test of a desktop update, the download of the font, and the Android build | Node, cargo-ndk, Gradle |
| `docs/decisions` | Architecture decisions | Nothing |

## Features of `crates/game`

| Feature | Default | Effect |
|---|---|---|
| `self-update` | Off | Adds `crates/updater`. Only GitHub desktop builds turn it on |
| `android-vulkan` | Off | Debug Android builds only: force Vulkan |
| `android-gl` | Off | Debug Android builds only: force OpenGL |
| `android-test` | Off | Optimised debug-signed Android test builds: frame logging on |
| `bench` | Off | Adds `crates/bench` and the ride of `just bench`. No store build turns it on |

## Environment variables at build time

| Variable | Effect |
|---|---|
| `BENSKIN_DAILY` | The build follows pre-releases |
| `BENSKIN_RELEASES` | Where the game looks for updates, instead of GitHub. Only `just update-test` sets it |
| `BENSKIN_COMMIT` | The commit that a bench report names. `just bench` sets it |
| `VERSION` | The version on the browser page: `local` by default, required when `CI` is set |

## Start at another hour

The day goes from 7:00 to 22:00 in 30 minutes, then the night stays. To start later, give the hour as a
number from 7 to 22:

| Where | Example |
|---|---|
| Computer, `just bench` included | `BENSKIN_HOUR=20.5 just play` |
| Browser | `?hour=20.5` at the end of the address |

## Controls

| Key | Action |
|---|---|
| Up arrow or W | Accelerate |
| Left Shift, held with the throttle | Ride slowly, at 18 km/h. A faster bike coasts down to it |
| Down arrow or S | Brake. Once the bike has stopped, hold to reverse slowly |
| Left and right arrows, or A and D | Steer |
| Move the mouse after a click | Look around. The click captures the mouse, and Escape frees it as it opens the settings |
| Middle mouse button, held | Look back behind the bike |
| Left thumb, dragged sideways | Steer |
| Right thumb, held | Accelerate |
| Right thumb, slid down | Brake. Once the bike has stopped, hold to reverse slowly |
| Gamepad left stick | Steer |
| Gamepad right trigger | Accelerate |
| Gamepad left trigger | Brake. Once the bike has stopped, hold to reverse slowly |
| Gamepad right stick | Look around |
| Gamepad right stick, pressed | Look back behind the bike |
| N, not in release builds | Skip to the next change of weather |
| H, not in release builds | Skip one hour, and go from the night back to the morning |
| Escape or P, or Start on a gamepad | Open or close [the settings page](#the-settings-page). On the large map, Escape closes the map. On the first start, Select on a gamepad opens the page |
| M, or up on the cross of a gamepad | Open or close [the large map](#the-map) |
| V, or Select on a gamepad | Go to the next [camera](#cameras). The game saves it |
| F2 | Swap what the left and right thumbs do. The game saves it |
| F3 | Change the look speed. The game saves it |
| F4 | Turn looking up and down upside down. The game saves it |
| Both thumbs, slid together until they nearly touch, when the bike has stopped | The same swap |
| Both thumbs, landed together and at rest, when the bike has stopped | The bike waits one second, or as long as the hint to swap shows, then accelerates |
| 1, 2, 3 | Pick the low, medium or high [quality tier](quality.md) |
| F1 | Go to the next quality tier |

Looking around never changes where the bike goes. The camera glides around the bike at the same
distance. Two seconds after the last look input, it comes back gently behind the moving bike.
While the bike is stopped, the camera stays where the player left it. A wall or the ground in
the way brings the camera closer instead.

## Cameras

| Camera | Where it is |
|---|---|
| Behind | 8 m behind the bike. The first start uses it |
| Close up | 4 m behind |
| Far | 14 m behind, and higher |
| 3/4 view | 7 m away, behind and to the right, so that the side of the bike shows |
| From above | 16 m above |
| Driver's eyes | Above the handlebar, with a wider picture. It leans a little with the bike |

## The settings page

It opens at any time, also on the first start, over the map and during a ride. Once a ride has started,
it goes on behind the page. Nobody holds the bike then, so a player who opens the settings in the
traffic pays for it. Before the first ride, the game waits.

The page is a rail on the left, as high as the window, and the street stays in sight beside it. When
the full screen is on, the page covers the whole screen.

The page has two tabs, the settings and the dashboard. A press, Tab, or a shoulder button of a gamepad
goes to the other one.

| Row of the settings | Values |
|---|---|
| Camera | The six cameras above |
| Picture | The three [quality tiers](quality.md) |
| Full screen | Off or on. Every start is in a window, so the game does not save this one |
| Look speed | 50% to 200% |
| Up and down | Normal or inverted |
| Thumbs | Normal or swapped |
| Language | French or English, for this page, the words of the hints and what people say. The first start uses French |

The dashboard is what lies over the street during a ride. While the player changes it, the small map
and the money show beside the page. A page that covers the screen has no room for them.

| Row of the dashboard | Values |
|---|---|
| Map | The small map: hidden, or 75% to 200%. M opens the large one in any case |
| Map position | Bottom left, bottom right or top left. Only when no thumb needs the corners, on a screen at least 361 px high |
| Money | At times (when it changes and while the bike has stopped), always, or never |
| Money size | 75% to 200% |
| Money position | Top, top left or bottom. It stays clear of the small map |
| Thumb hints | Yes or no. The marks under the thumbs stay |
| Faces | Yes or no, for the worried and the angry face above a client |

Up and down go to another row, and left and right change it. A finger or the mouse presses the
arrows of a row. The game keeps each other choice in the same place as [the quality tier](quality.md).

The row of the full screen only shows where the player has the choice, and where the screen is high
enough for it. The Android app always fills the screen, and Safari on an iPhone never does. In a
browser, Escape also leaves the full screen.

The font is Baloo 2, under the SIL Open Font License. It is not in git. `just font` downloads it, checks
its SHA-256 and puts it in `crates/game/assets/fonts` with its licence. Each recipe that builds the
game for a player runs it first. After a bare `cargo run` without it, the page and the hints have no words.

## The text

| Size | Use |
|---|---|
| 18 px | Every line, and nothing is smaller |
| 24 px | The last change of the money, and the name of the large map |
| 32 px | The name of a page |

Text is cream or yellow on charcoal, or charcoal on yellow. What a person says is charcoal on cream. The red of the bike never carries text.
A test in `crates/game/src/ui.rs` holds each pair to a contrast of 4.5, the level AA of WCAG. It
puts the plate over white, the worst street.

## The map

The small map is a circle over the street. It turns with the driver and keeps him in its middle. A
click, a touch or M opens it over the whole screen and stops the ride. There, north is at the top.

| What | When it shows |
|---|---|
| Houses, trees and the goods of the traders | Always |
| The main street and the road out, in yellow, and the heavy axis, in orange | From the first day |
| Any other street, as a shortcut: white, or brown dashes for an earth road | Once the driver was on it, 15 m from every crossing |
| The road that the driver already rode, in blue | From then on, in steps of 10 m |
| A blue tick | At each shop, bar, bank, kiosk or repair shop where he stopped, and where a client got off. The nearest 48 |
| Shops, bars and banks | Always, as many as have room. A larger map shows more |
| The kiosk | Always |
| The repair shop | Always. When it is far, its sign waits at the edge |
| Where the client on the bike goes | While a client sits there. When it is far, its sign waits at the edge |
| The point that the player picked, a red flag | Until the driver is 12 m from it. When it is far, its sign waits at the edge |
| The names of the streets | On the large map, when there is room. The team has not chosen them yet |

The game keeps the shortcuts, the ridden roads, the visited places and the picked point in the same
place as [the quality tier](quality.md).

On the large map:

| Input | What it does |
|---|---|
| A tap or a click | Pick a point. Within 30 m of a known road, the point is on the road. A tap on the flag takes it away |
| One finger or the mouse, dragged | Move the map |
| Two fingers, or the mouse wheel | Zoom |
| The buttons +, – and the arrow | Zoom, and go back to the driver |
| Arrows or WASD, + and – | Move the map, and zoom |
| Space | Pick the point under the cross in the middle |
| Gamepad left stick, triggers and South | Move the map, zoom, and pick the point under the cross |
| M, Escape, P or Enter, or Start or East on a gamepad | Go back to the ride |

On a computer the small map is at the bottom left, unless [the settings](#the-settings-page) move it.
While the thumbs need the lower corners, on a
touchscreen or for the hints of a gamepad, it is at the top left.

The map is a drawing of the streets and the buildings in `crates/sim/src/map.rs`, in the manner of a
printed street map. It uses no map data from the real world. `crates/game/src/mini_map/paper.rs` draws it at the start, at 2 pixels for each metre.

It never shows the police or the bandits. A client who plans to flee has a place to go too, so the
map gives nobody away.

A client goes to the front of a real building, 90 to 160 m away along the streets. On the road out,
it is the building whose distance comes nearest to 120 m. The first client of a game goes straight
on. Every client pays the same fare.

The client is there within 15 m, and pays when the bike stops. A driver who rides more than 40 m
past has to come back.

The nine signs in `crates/game/assets/icons` are `icons/map-*.svg` of `benskin-assets`, drawn at 96
by 96 pixels.
`money.png` is `icons/money.svg`, drawn at 64 by 64 pixels.
The three `picture-*.png` beside them are drawings for [the first start](quality.md#pick-a-tier).

## On the screen

The game draws one button, and the map.

| What | When |
|---|---|
| The button that opens the settings | At the top right, always but on the settings page. The first start has its own |
| A thin, light mark | Under each thumb that touches the screen |
| Hints for the thumbs | Follow the last device used. Touch shows them under the thumbs. A gamepad shows them at rest. The keyboard shows none. They stop once the player has steered, accelerated and braked, or has used the keyboard. They come back when the game starts again |
| The hint to swap the thumbs | Once, for three seconds, when the bike stops, the device is touch, and the player knows the other gestures |
| A word above each hint | With the hint, on touch only: a gamepad has no thumb that slides |
| A yellow worried face | Above the head of each client who is not calm |
| A red angry face with spikes | For two seconds above the empty seat, when a client gets off because of the ride |
| What someone says, in a cream bubble beside their head | For 2 to 6 seconds: see [who speaks](#who-speaks) |
| A client who leans out of the bike | For three seconds or more before they can jump off with the fare |
| A yellow coin | Beside a client who is there and pays at the next stop. Above a client who fled, while the player can still catch them |
| Cash in yellow, which a thief could take, and mobile money in cream | At the top, for two seconds when the money changes, and while the bike has stopped |
| The last change of the money, in FCFA | Under both amounts, for two seconds |

## Who speaks

One person speaks at a time. The lines are in `crates/sim/src/story.rs`. The three versions of a joke
follow each other. A line that waits for a local confirmation (`unsure`) is never said.

| Who | When |
|---|---|
| A client | As they get on, and when they are there and pay |
| A client, after a silence | After a bump, stuck behind someone, in the rain, or on a calm street |
| A client who will flee | With the clue, as they jump off, during the chase and when caught |
| An officer | 40 m before the check, then about what the driver did |

What happens now cuts small talk short. Someone who is out of the picture speaks from a box at the
top right, as clients do with the driver's eyes camera. On a narrow screen, the bubble is above the head.
