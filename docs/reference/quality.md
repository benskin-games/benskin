# Quality

The player picks one of three quality tiers. What a tier draws depends on the platform.
On `low`, a phone draws less than the graphics card of a computer, and a browser draws the least.
[Nobody publishes the browser version](budgets.md#no-browser-version) any more.

| Tier | Browser | Phone | Computer, chip in the processor | Computer, graphics card |
|---|---|---|---|---|
| `low` | Least | Light | Light | Medium |
| `medium` | Medium | Medium | Medium | Strong |
| `high` | Strong | Strong | Full | Full |

At the start, the game asks the driver of the graphics chip whether it is a part of the processor, as in
most laptops. Those chips share the memory and the heat of the processor. Apple's chips count as graphics
cards, because they are as strong. To see what the other kind of computer draws, use
`just demo place garage --platform built-in-chip`, or `--platform computer`.

A browser on a computer counts as a browser. The code asks for the level, never for the tier:
`QualityChoice::level` in `crates/game/src/show/quality.rs`.

Another level closes the veil of `show/town_view/veil.rs`, and the ride waits behind it. It opens once the
things are there and the graphics chip is ready to draw them. The chip gets 30 seconds at most.

| Level | Anti-aliasing | Shadows | Shadow map | Cascades | Shadows reach | Street lamps lit at once | Bulbs of shops and stalls lit at once | Lamps of vehicles that light the road at once | Drops in each block of rain | Splashes and puffs of dust at once | Steps through the clouds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Least | off | off | 1024 | 1 | - | 1 | 1 | 1 | 60 | 80 | 4 |
| Light | off | off | 1024 | 1 | - | 2 | 2 | 2 | 100 | 150 | 4 |
| Medium | 2 samples | under a strong sun, and in the evening | 2048 | 2 | 25 m | 4 | 6 | 5 | 170 | 250 | 8 |
| Strong | 4 samples | on every dry day | 4096 | 4, or 2 without a strong sun | 50 m | 6 | 10 | 7 | 260 | 400 | 14 |
| Full | 4 samples | on every dry day | 4096 | 4, or 2 without a strong sun | 150 m, or 60 m without a strong sun | 10 | 16 | 8 | 380 | 600 | 24 |

The `high` tier of a phone draws Strong with the anti-aliasing and the sharp shadows of Medium.

Some graphics chips do not offer 2 samples: Medium then turns
anti-aliasing off. Where a chip does not offer 8, Full takes 4.

## The pixels of a phone

A phone has more pixels than its graphics chip can paint sixty times a second. So the street of a phone is
a smaller picture, which the game stretches over the screen: `show/smaller_picture.rs`. Signs, text and buttons
keep all pixels of the screen.

| Tier of a phone | The short side of the picture |
|---|---|
| `low`, `medium` | 720 pixels at most |
| `high` | 900 pixels at most |

A computer paints every pixel at first. The player can lower the [sharpness](layout.md#the-settings-page) on the
settings page: to 85%, 75%, 67% or 50% of the width and of the height. The graphics card then paints fewer
pixels in each frame, at every level.

## The sides of the far houses

A far house has about 30 triangles, on every level. It still shows its doors, its windows, its goods and
its rust, for it wears pictures of its own model. When a model loads, another thread paints its four
walls and its roof from it: `show/soup/facade.rs`. All pictures share one sheet: two layers
of 2,048 by 2,048 texels, in `show/town_view/facades.rs`. The look at half distance wears the same
pictures, so the house keeps its face when the player comes. When the sheet is full, the next models keep plain colours.

## The shade of the sun

By day, everything that people built and every tree casts a shade on every level, also on Light. No
level draws the street a second time for it. Another thread works out how high the shade reaches over
each place around the player: `show/sun_map.rs`. It makes one picture, which the materials of the
ground, the town and the plants read. The picture is made again when the sun turned by half a degree, or when the
player went 40 m.

| Level | Texels | Width | Memory |
|---|---|---|---|
| Least, Light | 640 x 640 | 384 m | 3.3 MB |
| Medium and up | 1024 x 1024 | 614 m | 8.4 MB |

It holds what stands still. People, vehicles that drive and the bike cast no shade in it, and take none.
White clouds make the shade paler, and the clouds of the rain leave none.

The column "Shadows" above is about the sharp shadows of the engine, near the player. On Strong and Full they fall on
every dry day, also from people, vehicles and cables. The soft shade steps back for them near the player,
and takes over again near the end of their reach.

## The soft shade where things meet

Little light reaches the ground under a table, the corner of two walls, or the earth around a foot. The
levels Strong and Full of a computer darken such places: `show/folds.rs`. It reads how far away each pixel is, so it draws nothing a second
time and costs the processor nothing. The lower levels have
no time for it, because they must run on weak computers. A phone does not have it either.

| Level | Directions for each pixel | Steps in each | Fades out between |
|---|---|---|---|
| Strong | 2 | 3 | 35 m and 70 m |
| Full | 3 | 5 | 70 m and 140 m |

The engine joins the 4 edge samples of each pixel after every pass. `show/folds/opaque.rs` paints what hides
things behind it, and leaves this join to the last pass. The picture stays the same.

## The shade of the clouds

On `medium` and `high` on a computer with a graphics card, the shade of the low clouds goes over the land by
day. It moves as fast as the clouds in the sky. It is larger when the sky has more clouds, and a storm has none.
It takes up to 50% of the sunlight and 15% of all the light that is left. Water does not show it.

`show/cloud_shade.rs` says where the shade lies, and `sun_map.wesl` draws it. No picture and no draw call comes
with it. The numbers travel in the colour settings of the camera that this game does not use.

## Bright things shine over their edges

On the levels Strong and Full of a computer, bright things spread some of their light over what is beside them:
`show/bloom.rs`. Such things are a lit window, a lamp on a wet road, or the sun on chrome. It takes what is
nearly white in the finished picture, and blurs it in 5 steps. By day it is weak, because the eye is used to
the light. It adds no triangle.

## The light on leaves and grass

Blades of high grass lie over each other, so one pixel there is worked out about 25 times. On a computer, leaves and grass have a light of their own: `leaf_light` in `show/dull_light.wesl`. It keeps
the sun with its shadows and its shine, the sky, the ground and the lamps. It leaves out the shine of lamps and the
picture of the street, which nobody sees on a leaf.

On Full, on a computer, the game draws groves, high grass and the forest near the player twice: `show/flora/hidden.rs`.
The first drawing only leaves their shapes. The second one gives light to what shows, so a hidden blade costs little.

## The cheaper light and ground of a phone

On Light and Least, a cheaper light falls on the ground, the town and the plants: `show/dull_light.wesl`. It
knows the sun, the sky, the ground and the lamps. Smooth things there no longer shine. The ground reads 6 pictures for each
pixel in place of 12 or more, and leaves out small stones, moss and patches of tar: `show/plain_ground.wesl`.

People, bikes, small things, water and mud have the same cheaper light. What is smooth there still shows a bright spot
from the sun and a little of the sky. `show/engine_paint.rs` puts `engine_paint.wesl` in the place of the shader of the engine for that.

The `medium` and `high` tiers of a phone have this light too, but keep the whole ground. So does `medium` on a
computer whose chip is in the processor. There, the light also reads the sharp
shadows of the sun, once for each pixel. The engine reads them nine times or more. On a Pixel 10, a frame
took 35 ms with the light of the engine. It took 23 ms with the light, the ground and the missing shadows of
`low`. A graphics card that draws Medium keeps the light of the engine.

## The finest ground

On Full, the ground has more than on the other levels. [The kind of earth](soils.md#stones-moss-and-lawn) decides
what lies on it.

- Small stones of several colours lie around the player, up to 30 m away: `show/pebbles.rs`.
- Moss and short lawn grow where nobody rides.
- The grains of the photos throw a shade on each other, away from the sun.
- Large stains are paler, so that the grain shows.

The evening casts these shadows from 16:00 until the sun sets at 18:30. When the weather or the hour
changes, all shadows get darker or paler together, and they always reach equally far.
The moon and the lamps cast none. The browser draws one cascade at most.

Each frame, `show/needless_shadows.rs` follows the light from every thing down to the lowest ground around.
A thing whose shadow cannot fall into the picture is not drawn into the shadow map.

The level also sets how many cars drive around the player. It is 3 on Least, 4 on Light,
8 on Medium, 12 on Strong and 16 on Full. Every level has the same parked vehicles.

On Least and Light, a crash throws at most 4 fragments of the bike at a time. The levels above throw all of them.

Everything also has a soft dark patch under it. It fades out with the distance: on Strong and Full
twice as far away as on the levels below.

Every level shows the light that the ground sends back to walls, and the pale horizon.

Every level shows the same sky: soft clouds that open and close, a sunset, the moon, the stars, and
lightning far away in the rain. More steps give the clouds more volume.

The lowest level of a graphics card shows the town up to 700 m away. The levels above it show it to the edge
of the map.

Each level also decides how much [detail the models show](model-look.md).

Every level shows a soft glow around each lamp, each bulb and each cooking fire, also around those that light
nothing. The headlamp of the player always comes first among the lamps that light the road.

Every level shows the same water: muddy puddles, water in the ruts of a wet street, and rings of rain.
The wheels of bikes and cars, hooves and the feet of everyone who walks push it, and their waves run out and meet each other. At a
shore they turn back, so a wave only reaches another puddle through water. Before the rain and in its first
half minute, gusts of wind run over the water and wrinkle it.

About half of all rains are torrential, by chance. The others are lighter: fewer drops fall, one sees
further, and the drops leave single rings. In a downpour, drops hit the water everywhere: it boils, turns
brown and mirrors little. From Medium up, drops of four sizes hit it, and two on the levels below. Water
never stands on a speed bump. The rules of the weather are the same on all levels, and in every rain.
On a dry day, the ground has a shader without water, which costs the graphics chip less and looks the same.

| Level | Moving water around the player | What the water mirrors |
|---|---|---|
| Least and Light | 64 by 64 cells of 20 cm | The sky. In a puddle, also the dark shape of a rider |
| Medium and up | 256 by 256 cells of 6 cm | The real street and its riders, up to 32 m away |

For the real mirror, the game draws the street a second time, from below. It does so while a puddle is
close or the street is flooded. That picture has no ground, no grass and no shadows.
It leaves out what looks small from the camera: a person beyond 20 metres, a house beyond 100. On
Medium, and on the `high` tier of a phone, it shows simple copies of the houses and the cars. People and animals wear the copies that they
wear far away. The handcart and the bikes of other riders have light copies there.

Smooth things, such as new paint, chrome and window glass, mirror what is around them in their own
colour. Rough things, such as earth and cloth, mirror nothing. The roughness of the material decides.

| Level | What smooth things mirror |
|---|---|
| Least, Light and Medium | A painted picture: the sky of the hour, houses, the ground and, at night, lamps |
| Strong and Full, on a computer | The real street around the player. A small camera draws one of six sides in each frame, and at most 60 in a second |

The real picture has no shadows, and leaves out the player and what looks small. All things
share it, so a car far away mirrors the street of the player. A chip that cannot draw such a picture
keeps the painted one. The code is in `crates/game/src/show/bounce/`.

From the eyes of the driver, the two mirrors of the bike show the real street behind it. Each mirror shows
its own side, and both show what is right behind.

| Level | What the mirrors show from the eyes of the driver | From the other cameras |
|---|---|---|
| Least and Light | The painted picture of smooth things | Nothing: too small to see |
| Medium | The real street, 256 pixels high | What smooth things mirror |
| Strong and Full | The real street, 400 pixels high | What smooth things mirror |

For the real street, the game draws it a second time while a mirror is close to the camera. The picture
has no shadows, and leaves out the player and what looks small: a rider beyond 45 metres, or 30
on Medium. A smashed mirror shows nothing.

The game never draws the street three times. So, on Medium and on a phone, the water mirrors only
the sky while the mirrors show the real street. The code is in `crates/game/src/show/bike_mirrors.rs`. Try it with
`just demo bike mirrors`.

To make something stir the water, send `Stirs`, or give it `Wades` when it walks. Both are in
`crates/game/src/play/stir.rs`.

Water and mud stick to a tyre. The wheel lifts them at its back and throws them up and backwards, for about
10 metres after a puddle. However fast the wheel turns, nothing it throws rises above the seat of a bike, so the view
stays clear. On a wet earth road it also throws lumps of mud. On a dry one, bikes and
cars leave a cloud of dust that hangs in the air until the wind takes it. All of it is one mesh, and each level limits how many
drops and clouds live at once. The code is in `crates/game/src/show/puffs/wheels.rs`. Try it with
`just demo weather mud --speed 40` and `just demo weather dust --speed 40`.

The bike of the player has 40 parts and about 40,000 triangles. Least and Light show a copy with the same
parts and about 6,000 triangles. The game loads only the one that it shows.

On Least and Light, another rider has no skeleton beyond 28 metres, or 18 with a goat. A still copy shows the
same bike, the same people and the same load in one mesh: `rider_models/afar.rs`. It has about 1,900 triangles.
Beyond 55 metres it has about 1,100: `soup/coarse.rs` leaves out every detail under 10 centimetres, which is about a
pixel there.
With three clients, the still copy stands in for the models up close too. Until the models are loaded, `figure.rs`
makes plain shapes: round people and bikes.

The people, the animals and the handcart that cross the street are plain shapes
beyond 40 metres, and those that chase or drink beyond 18. `walking/far_look.rs` makes the shape from their own
model, in their own coat: at most 450 triangles on a computer. On a phone it has at most 160, and only
animals have it; people are plain boxes there. Nearer, light copies with about half the triangles show everyone but the goats and
the cart. The officers and the bandit are models from 50 metres, before they ask the player to stop.
The other levels draw the whole models of people and animals: up to 120 metres on Medium, 200 on Strong and
350 on Full. Beyond that, a person is a plain shape a few pixels high.

Sellers, grill cooks, night guards, a bike owner, the mechanic and those who wash bikes work beside the street. Each level
shows only the nearest of them:

| Level | People at work at once | Up to |
|---|---|---|
| Least and Light | 2 | 24 m |
| Medium | 14 | 60 m |
| Strong | 24 | 90 m |
| Full | 36 | 120 m |

At the goods of the markets, people shop. Of these too, each level shows only the nearest:

| Level | People who shop at once | Up to |
|---|---|---|
| Least and Light | 2 | 20 m |
| Medium | 14 | 50 m |
| Strong | 28 | 80 m |
| Full | 44 | 110 m |

Each building, tree and pole has three looks: its whole model, its main parts, and its largest parts.
The level says from how far each one shows:

| Level | Whole building | Main parts of a building | Whole goods, tree or pole | Main parts of them |
|---|---|---|---|---|
| Least | up to 20 m | up to 42 m | up to 8 m | up to 25 m |
| Light | up to 22 m | up to 48 m | up to 10 m | up to 35 m |
| Medium | up to 42 m | up to 130 m | up to 20 m | up to 85 m |
| Strong | up to 140 m | up to 440 m | up to 80 m | up to 250 m |
| Full | up to 280 m | up to 880 m | up to 160 m | up to 500 m |

A house with two floors shows its whole model up to 15 m on Least and 16 m on Light. A shop or a bar
does so up to 11 m and 12 m. An unfinished house and a stall do so up to 11 m and 12 m.
The open roof of a market and the gate of the station do the same. On Medium, a stall shows its whole model up to 20 m, and a pole
up to 30 m. The main parts keep the doors and the windows.

Food at the stalls has many triangles. It wears a picture of real skins as long as the goods show their
whole model:

| Level | Whole food | Light copy of the food | A plain body with a heap |
|---|---|---|---|
| Least | Never | up to 4 m | farther |
| Light | Never | up to 5 m | farther |
| Medium | up to 5 m | up to 12 m | farther |
| Strong | up to 20 m | up to 40 m | farther |
| Full | up to 30 m | up to 60 m | farther |

The pitches of a market stand side by side. There the whole food shows up to 4 m on Medium, 12 m on
Strong and 20 m on Full. On Medium, its light copy shows up to 9 m.

On Medium, houses on stilts and houses of boards change to their far look at 90 m, not 130 m. On a lake,
nothing hides them. The whole model of a house on stilts shows up to 30 m.

On Full, some buildings show a detailed model with a picture 4096 pixels wide. They do so at every distance, so
nobody sees one change while they come closer. The model holds a picture 1024 pixels wide, which shows at once. The
large one is in `<model>.jpg`. `show/town_view/large.rs` loads one to four of them at a time, the nearest
first. So the memory to unpack them does not grow with the number of buildings. The whole model shows up to 45 m, and up to 36 m on Medium. It has up to 75,000 triangles.
A villa with the wall of its yard has up to 100,000, and so has a building longer or higher than 20 m. The tests of
`benskin-assets` check these limits. Its light copy has 20,000, wears the same picture and shows
up to 260 m. From there up to 880 m, `<model>-afar.glb` shows, with about 3,000 triangles and a small picture of its
own. Most houses that a player sees stand that far away. `show/town_view/afar.rs` puts it there. The graphics card gets the picture squeezed to an eighth of its size. The lists are `DETAILED` and
`TOGETHER` in `show/town_look/detailed/tables.rs`, and the package of
a phone leaves these files out.

The hospital, the lycée, the ministries, the mosque and the port have detailed models as well. Their plain models
already wear a picture, so the detailed one stands in the same place, and the houses' shader stays off it. Its light
copy shows up to 260 m and the copy for afar as far as the plain one, up to 880 m. The low things of the port show up to 500 m.

What people keep beside their houses has detailed models too, such as `beside-sand-fine.glb`. One model and one
picture of 2048 pixels hold the whole group. The list is `BESIDE` in the same file.

The signs, the poles, the cones and the other things of the street have them as well, such as
`prop-sign-menu-fine.glb`. The list is `STREET`. A cone that flies off a bike keeps its look.

The buildings of the university also have a light copy, which Least and Light show as their whole model.

The buildings of the quarter of the mosque have a picture of their own, and a light copy that shows the
same picture. The small ones have 900 triangles in that copy, and the large ones 3,000:

| Level | Whole small building | Its light copy | Whole mosque or gate | Its light copy |
|---|---|---|---|---|
| Least | never | up to 28 m | never | up to 80 m |
| Light | never | up to 38 m | never | up to 95 m |
| Medium | up to 22 m | up to 110 m | up to 45 m | up to 220 m |
| Strong | up to 50 m | up to 250 m | up to 90 m | up to 440 m |
| Full | up to 90 m | up to 500 m | up to 160 m | up to 880 m |

People, animals, the handcart, the police car and the bikes of other riders also have a light copy.
Least and Light always show it. Medium shows it more than 10 m from the camera, Strong more than
40 m, and Full never does.

On a computer, people near the camera wear a fine copy with all their fingers, their ears and the coils of
their hair. Animals wear one with their folds, claws and feathers. Strong shows it nearer than 25 m, and Full nearer than 30 m. The driver always wears it there.

Farther away still, people and animals keep only about half of the triangles of their light copy. The
game joins the points that lie within about 6 cm. This starts at 11 m on Least and Light, at 22 m on
Medium and at 70 m on Strong.

On Medium too, people who cross hold the light copy of their bag or box.

The road looks the same from far as from near, up to this distance. Farther away, it has its colours and its
paint, but no ruts and no holes.

| Level | Ruts and holes of a road up to |
|---|---|
| Least and Light | 40 m |
| Medium | 80 m |
| Strong | 140 m |
| Full | 200 m |

Tufts of grass stand around the camera, closer to each other on the higher levels. Least and Light
show no stones beside the roads. They come and go little by little.

| Level | Tufts up to |
|---|---|
| Least | 18 m |
| Light | 22 m |
| Medium | 22 m |
| Strong | 48 m |
| Full | 65 m |

On Least and Light, a part of the map shows no buildings when its middle is more than 170 m away. The
rows of houses hide most of it. Bushes
show up to 90 m on Least and up to 110 m on Light. A vehicle shows its plain model
up to 6 m on Least and 6.5 m on Light. Trucks, tankers and buses have too many triangles for that, and
always show their light copy on these two levels. The light copy goes up to 28 m and 30 m. Farther
away, a vehicle is plain boxes.

The plain model of a vehicle has 5,000 to 10,500 triangles, and its light copy at most 1,000. Every
vehicle also has a fine model, with each wheel nut and the bars of its grille: 25,000 to 42,000
triangles. Strong shows it up to 12 m, and Full up to 30 m. The other levels never load those files.
The handcart has the same three files. Least and Light always show its light copy, and Strong and Full
its fine model.
The other riders sit on the light copy of the player's bike. On Full, the bike of a rider within 14 m
is the whole one.

On Least and Light, small things stop where nobody makes them out. A football goes at 40 m, a hen at 65 m,
and a speed bump at 120 m. A goat, a dog or a pig goes at 100 to 125 m. Luggage on the ground goes at 112 m, also on
Medium. Each kind of thing in a picture is a draw call: `crates/game/src/show/small.rs`.

Up to Medium, the parts of the player's bike that share a material are drawn at once. Each part
still moves, bends and breaks by itself: `crates/game/src/show/bike_joined.rs`. On Medium, the water shows the
light copy of the bike, with 6,000 triangles in place of 39,000.

`low` is the tier that must hold 60 frames per second on the lowest device of each platform. No
phone and no computer with integrated graphics has measured it yet.

## Pick a tier

The first start asks the player for a tier, before the first ride. It suggests `medium` on a
computer with a graphics card and `low` elsewhere, so one touch on the button to play is enough. A button there changes the
language, and another opens [all the settings](layout.md#the-settings-page). The next starts do not ask.

Later, the player picks another tier on [the settings page](layout.md#the-settings-page) or with a
key.

| Key | Action |
|---|---|
| 1 | Pick `low` |
| 2 | Pick `medium` |
| 3 | Pick `high` |
| F1 | Go to the next tier |

The game keeps the choice between starts, in `quality.txt`:

| Where | Folder |
|---|---|
| Windows | `%APPDATA%\Benskin` |
| Linux and macOS | `$XDG_CONFIG_HOME/benskin` or `~/.config/benskin` |
| Android | The app's own folder |
| Browser | No file: the browser's own storage |
