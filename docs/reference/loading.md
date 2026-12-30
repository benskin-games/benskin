# How the town loads

The game loads the files of a model when the player comes near the first thing that shows it. Nobody
writes a list for a quarter: what stands on the map says what must be there.
[Decision 0007](../decisions/0007-load-each-model-when-the-player-comes-near.md) says why.
The code is in `crates/game/src/show/town_view`.

## When a model comes and goes

| Moment | What happens |
|---|---|
| Before the player sees the map | Everything that shows within 700 m comes, and so do the plants. The picture is dark and the ride waits, for a minute at most |
| During the ride | A model comes 180 m before anybody can see it. What the player may see soon comes first, then what a crash may throw. Six load at a time |
| Later | A model goes when the last thing that shows it is 100 m farther than that |
| Behind [a gate](town-plan.md#open-gates) | What the new map does not have goes. The picture stays as it is |
| Behind a gate, when the next map was not ready | What the new map does not have goes. The picture stays dark until the first models are there |

The [level](quality.md) says how far houses show: 220 m on Least and Light, 700 m on Medium, and the whole map
from Strong up. So on Strong and Full, the rest of the map also comes during the ride.

A computer keeps every model of the map from then on, and so does a phone with 6 GB of RAM or more. The rest
comes after the start, the nearest first. Only phones with less RAM let models go. The [memory limits](budgets.md#memory)
say why.

What flies apart in a crash and the cars that drive are always there, because they can be anywhere.

## Nothing appears in front of the player

This rule holds on every level. A thing has its models before the camera can see it, and it comes little by
little over the last 15% of that distance. So do its nearer looks, and the soft dark patch under it.
`Look::last_seen` says how far each thing shows, and `town.rs` puts it on the map before that:

| Thing | Least | Light | Medium | Strong and Full |
|---|---|---|---|---|
| Street lamps | 110 m | 130 m | 200 m | 380 m |
| Poles | 90 m | 110 m | 180 m | 250 m |
| Signs, washing lines and other small things | 35 m | 45 m | 180 m | 250 m |
| Goods in front of a shop | 25 m | 35 m | 130 m | 250 m |
| Cones, pots and branches | 25 m | 35 m | 130 m | 250 m |
| Trees | 250 m | 250 m | 250 m | 250 m |
| Open gates, fences and wrecks | 220 m | 220 m | 380 m | 380 m |
| What people keep beside their houses | - | - | 85 m | 130 m |
| The goods of a market | - | - | 200 m | 200 m |

The test `nothing_appears_in_front_of_a_fast_bike` rides 250 m with the speed of the turbo and fails when
something in view has no model yet. On Strong and Full, houses and bridges more than 700 m away can still
come after the start. The haze hides nearly all of them. The test has a program of its own, `tests/ride_past`, because
the tests of one program share the threads that load.

## What the player sees meanwhile

The far houses of each part of the map, 130 m wide, are one mesh. When some of its models are not there
yet, plain houses of the same size stand in for them. The game joins the part again when they come. A
house shows its nearer looks only after that, so nobody sees a plain house through a real one.

The graphics chip draws each mesh by itself. So a computer shows four neighbouring parts as one mesh once
they are more than 300 m away. The mesh is made of the same houses, so the player sees no change.

Other threads make the models, so the ride goes on. Work of a
tenth of a second or more, such as the growth of plants, has threads of its own: a computer with four
cores has one shared thread, and all models would wait behind it.

## The next map

A thread of its own makes the next map while the player is less than 600 m from the gate. It makes the
ground, the power lines, the places of the police and everything else that takes long. The frame that
changes the map only puts them in place. `just gates` rides through a gate and prints how long its frames take.
With `--pictures <folder>` it takes pictures just before and after that frame, and counts their triangles
and draw calls. `--back` looks back, and `--phone` draws as the lowest level of a phone does.

To add such a part, give it `OfAMap`, name it with `makes_ahead`, and ask `ThisMap` for it in the system
that builds the map. A part depends on the map alone. What also depends on the game, such as the homes of
the animals, comes a little later and a few at a time.

The models that show first on the next map load while the player is less than 380 m from the gate.

The picture never goes dark at [a gate](town-plan.md#open-gates) when the next map is ready. The ground and the far houses
of the last map stay until the next map has made its own, which takes 60 frames or more. The code is in
`crates/game/src/show/lingers.rs`.

## What to do for a new model

1. Give it a `Look`, as for any other model. It then loads by itself.
2. Load no model of the town in `Startup`, and none with a system of your own.
3. Give a large landmark a few boxes in `Look::frame`. They show from far, and before its file is there.
4. Keep the picture inside the file at 512 px. A larger one streams: see [Texture streaming](texture-streaming.md).
