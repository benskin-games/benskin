# The look of a model

The game gives every model the same light and the same finish. A new model gets them without any
work, as long as its file follows the rules below. The code is in `finish.rs`, `soup/finish.rs`,
`smooth.rs`, `round.rs`, `shade.rs` and `patch.rs`, in `crates/game/src/show`. The detail of the
houses is in `soup/dress` and `town_look/dress.rs`.

## What the game adds

The [level](quality.md) decides which details show.

| Detail | Shows on | Models |
|---|---|---|
| Soft light over round shapes, and sharp edges on boxes | Every level | All |
| Shade in corners, under roofs and at the foot of walls | Every level. Finer from Medium up | Buildings, stalls, poles |
| A dark patch on the ground under it | Every level | All that stand on the street |
| Relief: rust on sheets, grain in wood, joints between bricks, blocks and tiles, stains and lost plaster on walls | Light and up | Buildings, stalls, poles |
| Moss on some roofs: see [Moss on the roofs](#moss-on-the-roofs) | Light and up | Homes, shops, sheds |
| Ferns, mushrooms and grass in that moss | Medium and up | Homes, shops, sheds |
| Glass that shows the sky or the street | Every level | Buildings |
| Houses up close: see below | Medium and up | Buildings |
| Rounder shapes: more triangles, on round parts only | Strong and up | All |

The resource `ModelDetail` turns the relief and the rounder shapes on or off, whatever the level. The game draws the
relief with numbers. Only the houses also use photos: see [Photos of real walls](#photos-of-real-walls).

## From far

The simple copy of a building is always drawn, also behind the full one. `soup/inner.rs` moves its
sides up to 2 cm inside, because two faces at the same place flicker. A round part becomes a box, which
goes in up to 4 cm. The choice of what shows from far comes first, so moving a part never drops one.

A detailed building has windows and galleries that lie deeper than that, so its simple copy would hide them.
On high on a computer, `town_view/far_near.rs` leaves out the simple copies of near houses. It does so for each
part of the map within 280 m of the player, once the models of all houses there are ready.

## Houses up close

The files of the houses are simple, so that phones can draw them. From Medium up, the game adds the
detail when it loads a house. It finds the places by the shape and the colour of the boxes.

| The file has | The game adds |
|---|---|
| Thin grey or rusty boxes that slope | Ribs, a board and the ends of the beams under the edge, a board at each end |
| A dark upright box as large as a window | A frame, a sill, glass, and for some houses bars and a small concrete roof |
| A dark upright box as large as a door | A frame, a step, and for some houses a curtain or sliding glass |
| A painted upright box as large as a door | A frame, a handle and hinges |
| A narrow painted upright box | The slats of a shutter |
| Two long slopes of a closed roof | Round caps over their edge, and a round lip along the lower edges |
| A sheet folded into sharp waves | A sheet with soft waves, as wide and as long |
| A long pointed stain on a wall | Nothing: the game leaves it out, because the photo has softer stains |

A light level has no triangles left for this, so there the game only paints it. `Soup::painted` finds the
same windows, doors and shutters. It leaves out the old bars and the pointed stains, and adds nothing. `pane.wesl` paints
the frames, the glass, the bars and the slats. A house seen from afar shows them on every level, in its pictures.

From Strong up, `Soup::softer` also turns the sharp edges of each box into curves. The curve is
4.5 cm wide at most. A post becomes nearly round and keeps its flat ends.

`dress_of` in `town_look/dress.rs` says what each house gets: the kind of glass, bars, a curtain, a
meter, pipes, coolers, a dish. A house that it does not name gets only the detail of its roof.

## Moss on the roofs

Some roofs are damp, and moss grows on them. Where it grows depends only on the place in the country, so a
roof looks the same from near and from far. `moss.wesl` paints it with numbers, without a picture.
`roof_garden/moss.rs` has the same rule, and a test compares the two.

`has_an_old_roof` in `roof_garden.rs` says which buildings may have moss. `Soup::weathered` marks their
roofs: faces that look up, higher than 1.9 m, with the sky above them. Where plain boxes stand in for a
house from far, `Soup::weathered_like` marks the boxes that lie at the real roof.

A detailed building wears a picture, so it has a material of its own with the same shader. `soup::weather`
finds its roof from the places on the roof of the plain model. A strong graphics chip gets the pictures of
all these buildings in one list, so that it draws them together: `finish_parts.wesl`.

Where the moss is thick, `roof_garden.rs` plants ferns, mushrooms and grass (`flora/roof.rs`). All plants
in a square of 48 m are one mesh, so a street costs few more draw calls. Another thread makes each mesh
45 m before its first plant shows. The shader then brings the plants in little by little.

| Level | Ferns and grass reach | Mushrooms reach |
|---|---|---|
| Least, Light | none | none |
| Medium | 34 m | 15 m |
| Strong | 90 m | 40 m |
| Full | 150 m | 67 m |

## Street lamps

The game makes the street lamps itself, whole and broken, in `lamp_post.rs`. They have no file, so each
level gets the number of sides that it has room for.

| Copy | Shows | Triangles, at most |
|---|---|---|
| With bolts, door and collar | From Medium up, near the player | 1,500 before the rounder shapes |
| Light | On the two lowest levels, near the player | 300 |
| Far | On every level, from some way off | 170 |

The glass is a mesh of its own, so that it can shine. Its middle is `GLASS` in `lamp_post.rs`, and
`lamps.rs` starts the light there.

## Rust and dirt

The game draws the marks of the years with numbers, in `aged.wesl`. No model and no picture holds them.
They show where the relief shows. The levels for phones leave out the finest lines.

| On | What shows |
|---|---|
| Metal sheets | Rust in patches, more at the nails and where two sheets meet, and thin lines below it. Each sheet has its own age |
| Painted iron | Rust that lifts the paint, most of it near the ground |
| Painted walls | Lines where rain ran down, a dark wet foot, earth that the rain threw up, marks of hands |
| Painted wood | Places where the paint came off along the grain |
| Vehicles | Dust of the roads, all of it low on the body |

Neighbours differ, because a slow pattern over the whole town says how old each house is. The simple
copy of a house has its marks at the same places as the full one, so nothing moves when the player
comes closer. For that, `Soup::stand` remembers where each house has its origin.

`iron_of` in `town_look/dress.rs` names the models with iron parts, and the paints of those
parts. A vehicle carries its dust in the colours of its corners: see `town_view/dusty.rs`.

## Photos of real walls

The colours are those of the model. The photo gives the grain: the light, the height and the lean of
the surface. All photos are CC0, from ambientCG.

| Photo | Where it shows |
|---|---|
| `plaster` | Painted walls |
| `concrete` | Slabs, posts and blocks |
| `bricks` | Walls of burnt earth |
| `tiles` | Red roofs |
| `wood` | Boards, doors, shutters and posts |
| `metal` | Sheets, with their rust |

The computer version loads 1,024 pixels for each side, phones and browsers 512. Only
the lowest level loads none.

## What a model file needs

[How the town loads](loading.md) says when the game loads it, and what a large one needs.

| Rule | Why |
|---|---|
| Neighbours share the place of their corners | The game finds round shapes there. A gap stays a sharp edge |
| No side of a round part turns more than 50 degrees from the next one | A sharper turn stays an edge |
| A part with smooth normals in its file keeps them | The file may round what turns further, such as a fruit |
| Each part of a building is a closed shape of its own | The game finds out what each part is made of |
| Sheets are grey, or grey with some blue. Boards are brown and narrower than 60 cm. Narrow green parts are leaves. Bricks and tiles are the red of burnt earth. Glass is the blue grey of `#7796a8` | The colour picks the relief |
| A sheet whose file has ribs gets rust, but no second set of ribs | The game counts its narrow sides |
| A window or a door is one box, not more than 15 cm thick, that stands out of the wall | The game finds it by its size |
| No light and no shade in the texture | The game adds both, and they move with the sun |

## Plants

No file holds a plant. The game grows each tree, palm, bush and garden plant when it starts, from a
few numbers. The code is in `flora.rs` and `crates/game/src/show/flora`.

| Part | Where | What it holds |
|---|---|---|
| The picture of the leaves | `sheet.rs`, `leaves.rs`, `bark.rs` | One picture with 23 parts: twigs, whole leaves, grass and bark. 2048 pixels wide on a computer, 1024 elsewhere |
| Trees and bushes with a crown | `trees.rs`, `crown.rs` | The trunk, the clouds of twigs, their thickness and their colour |
| Palms and plants with long leaves | `palms.rs` | The number of leaves, their length, and how they bend |
| The material | `leafy.rs`, `leafy.wesl` | One for all plants and for the grass. It moves them in the wind |
| Mould, moss and missing bark | `wood.wesl` | On some trees only. It depends on the place in the world, so no two trees are the same |
| The relief of the bark | `wood.wesl`, `carve` in `leafy.rs` | Only on a computer, from the Strong level up |
| What the player touches | `touch.rs`, `leafy.wesl` | Grass and leaves bend away from the front wheel or the feet, and rise again within about 3 seconds |
| Leaves before the camera | `clear.rs`, `leafy.wesl` | What covers the player goes little by little, up to 2.6 m beside the camera. Its shadow stays |
| The corners in fewer bytes | `packed.rs`, `breeze.wesl` | 32 bytes for each corner of a forest or a grove instead of 56, so new plants reach the graphics chip sooner |
| Whole plants from far | `portrait.rs`, `portrait.wesl` | One picture that holds each plant from six sides, and the material that turns it to the camera |

Each plant grows in four steps of detail. A light level never shows the first two. `Best` and `Good` hold
the branches and the outer leaves of `Some`, at the same places, and more leaves between them. So a tree
gains no branch and keeps its outline when the player comes near.

| Detail | Shows |
|---|---|
| `Best` | Up close, from the Strong level up |
| `Good` | Up close, on the Medium level |
| `Some` | From some way off, and up close on the light levels |
| `Far` | From far, only for tea and for a plant along a wall. They cannot turn to the camera |

From far, any other plant is a picture of its own `Some` step: a portrait. Another thread paints the
portraits at the start, from the same branches and leaves. A portrait shows the side that the camera sees,
and has four triangles. To show them, call `flora::portrait` and `PlantPaint::put_on`.

To add a plant, write how it grows and name it in `way_to_grow`. A test checks its size, that it
stands on the ground, and its triangles at each step.

`weeds.rs` puts the tufts of grass, the weeds and the flowers beside the roads. They use the same
picture and the same material. From the Medium level up, a second layer of thick short grass stands
around the camera. It reaches 11 m on Medium, 25 m on Strong and 33 m on Full.

`groves_view.rs` draws [the groves](map.md#groves). Each draw costs a phone more than the triangles in
it, so all plants around the camera are a few large meshes. While the camera moves, another thread
makes the next ones (`groves_view/grown.rs`). `flora/copse.rs` copies the same plants into them. A
plant far away is its portrait. The portraits have meshes of their own, because they have another material.

On Least and Light, the plants are one mesh. A mesh outside the picture costs nothing. So
Medium cuts the plants into nine squares around the camera, and Strong and Full cut them into slices
(`groves_view/cut.rs`). The table counts all nine squares, but only half of the slices.

The slices also lie in rings: two on Strong, three on Full. What is far away changes slowly, so the
outer rings come again less often. Small slices go to the graphics chip together, up to 2 MiB in one frame,
because each makes that frame longer. A larger one goes alone, and a test stops at 7 MiB. More slices make
each mesh smaller. A device with fewer frames sends more in each, or the plants would come too late.

In each mesh, the plants near the camera come first. `draw_order.rs` draws all plants after the houses and
before the ground. So the graphics chip skips most of what is hidden. In a picture
of leaves, the shader stops at the empty parts before it works out the light. With several samples in a
pixel, the engine does not do that itself.

| Level | Trees reach | Bushes reach | High grass reaches | Triangles in view with their shadows, most |
|---|---|---|---|---|
| Least | 150 m | 51 m | 51 m | 15,500 |
| Light | 174 m | 62 m | 62 m | 22,500 |
| Medium | 276 m | 78 m | 85 m | 74,000 |
| Strong | 441 m | 199 m | 199 m | 360,000 |
| Full | 793 m | 309 m | 309 m | 1,250,000 |

A tuft of high grass near the camera opens to all sides. It is as full from above as from the side.
Each of its pictures has a foot of its own, and the blades in it start narrow and arch out. The low
grass and the lawns are built the same way: no two pictures cross, or they would be an X from above.
Farther away it is one flat picture. The ground under it is green too, without any
triangles: `weeds::planted` tells the ground where short grass grows, and that includes all high grass.

Nothing appears at once. The mesh holds a copy of each plant for each step of detail, and each copy says
between which distances it shows. The shader brings it in and out little by little, as the camera
moves. All of the next copy is there before the last one begins to go, or the sky would shine through
both. The next plants grow ahead of
the camera (`groves_view/middle.rs`), so they are there before anybody sees them.

Only trees throw a shadow, because each step of the shadows draws its plants once more. The simple
computer tier uses Medium, and its whole picture has 375,000 triangles.

Where more grows than that, the game shortens all three distances until it fits. A test keeps them above
70 percent.

A lawn is grass that gardeners look after, as around the ministries: `Verge::tended`. Its blades are
12 to 27 cm high, always green, and differ in shade, so that it has volume.

`room.rs` keeps plants out of other things. A tree turns, or stays smaller, where a branch would go
through a wall. Grass leaves out the ground of buildings, vehicles and other solid things.
`view/seen_ground.rs` gives the height of the ground that the camera sees. Use it for anything that
stands on the ground beside a road.

## How things stand

Nothing sinks into the ground, hangs in the air or goes through something else. `standing.rs` in
`crates/game/src/play` decides where each thing stands, and a test of the town measures all of them.

| What | How it stands |
|---|---|
| Parked vehicles | On their tyres, and none of them in the ground. On a hump, one tyre may hang over it. `VehicleKind::tyres` says where the tyres are. When you move an axle of a model, change it there too |
| Driving vehicles | The same, and each wheel goes up and down to stay on the road or on a speed bump |
| People who walk | On the ground, or on the veranda, step or hall that is there. Ask `floor::Floor` for the height, not `Shape`. `Look::floor` says where each model has a floor. When you change it in a model, change it there too |
| Tables, goods, barriers, and what people keep beside a house | They lean with the ground |
| Houses, poles and signs | Upright. The ground is level where houses stand |
| Parts of one stall | Next to each other. Only the pole of a parasol may go through the middle of a table |

For what moves, `town_view/tests/moving.rs` drives a car along every lane and walks through every door. A
wheel may be 5 cm from the road that is drawn, because the ground is made of flat pieces.

The test allows 10 cm between a foot and the ground, because the ground has bumps that a table cannot
follow. Plants are free: roots go into the earth, and leaves reach over fences.

## What is solid

A rider stops at what the player sees, and at nothing else. Whoever sees a way into a yard, under a
roof or between two pillars can take it, on the bike and on foot.

`crates/game/src/town/solids/plans.rs` lists the walls, posts, floors and things of each building. The
numbers are metres in the model. A building without a plan is one solid box. Two tests of the town
compare each plan with its model:

| Test | It fails when |
|---|---|
| Nothing stops a rider in the air | A rider stops more than 60 cm from anything they see |
| Nobody rides through things | Something they see is more than 35 cm from anything solid |

Tables and goods of traders have no plan: a bike breaks them. The edge of a floor is a gentle slope,
because a steep one stops a slow bike.

## The test scene

`just showroom` photographs every model on one stage, and writes the pictures to `target/showroom`.

| Option | Effect |
|---|---|
| `--only bike,shop-0` | Only the models whose name holds one of these words |
| `--tier low` | The quality tier: `low`, `medium` or `high` |
| `--platform phone` | The platform whose tier it shows: `browser`, `phone`, `built-in-chip` or `computer` |
| `--hours 12,18.3,21` | The hours of the day. When the last one is 19 or later, it adds a picture under a bulb |
| `--relief on`, `--relief off` | The relief, whatever the level |
| `--round on`, `--round off` | The rounder shapes, whatever the level |
| `--out <folder>` | Another folder for the pictures |

Before a model goes into the game, look at it at noon, at dusk, at night and under a bulb, with
`--tier low --platform browser` and with `--tier high`.
