# How the town loads

The game loads the files of a model when the player comes near the first thing that shows it. Nobody
writes a list for a quarter: what stands on the map says what must be there.
[Decision 0007](../decisions/0007-load-each-model-when-the-player-comes-near.md) says why.
The code is in `crates/game/src/show/town_view`.

## When a model comes and goes

| Moment | What happens |
|---|---|
| Before the player sees the map | Everything within 220 m comes. The picture is dark and the ride waits, for a minute at most |
| During the ride | A model comes 150 m before anybody can see it. The nearest comes first, and six load at a time |
| Later | A model goes when the last thing that shows it is 100 m farther than that |
| Behind a gate | What the new map does not have goes. The picture stays dark until the first models are there |

The [level](quality.md) says how far houses show: 220 m on Least and Light, 700 m on Medium, and the whole map
from Strong up. So on Strong and Full, the rest of the map also comes during the ride.

What flies apart in a crash and the cars that drive are always there, because they can be anywhere.

## What the player sees meanwhile

The far houses of each part of the map, 130 m wide, are one mesh. When some of its models are not there
yet, plain houses of the same size stand in for them. The game joins the part again when they come. A
house shows its nearer looks only after that, so nobody sees a plain house through a real one.

A browser has one thread for all of this. The game works on the models for 3 ms of a fast frame. That
is a little longer when frames are slow, and 60 ms or more while the picture is dark. A step that takes
longer than that makes the ride stop: put `work::pause().await` into long work.

The browser version needs SIMD, which works on four numbers at once: `.cargo/config.toml` turns it on. The
models are ready in half the time with it. Safari has it since version 16.4, from March 2023.

The models that show first on the next map load while the player is less than 300 m from the gate. The picture
is dark for a shorter time then.

## What to do for a new model

1. Give it a `Look`, as for any other model. It then loads by itself.
2. Load no model of the town in `Startup`, and none with a system of your own.
3. Give a large landmark a few boxes in `Look::frame`. They show from far, and before its file is there.
4. Keep the picture inside the file at 512 px. A larger one streams: see [Texture streaming](texture-streaming.md).
5. When it stands less than 220 m from the start of the large town, run `just first-models` and commit the list.
   A test fails when the list is wrong.

`just size` counts the models of that list as first load, and the others as loaded later.
