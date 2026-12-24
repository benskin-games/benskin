# benskin-streaming

Texture streaming for [Bevy](https://bevy.org) 0.20. The smallest size of each texture is
always loaded. A bigger size loads in the background when the object is large on screen, and
is freed when the object is small again.

The crate knows nothing about the game that uses it.

## What it promises

- An object never loses its texture. The size on screen changes only once the new size is
  whole on the graphics chip.
- The size comes from the pixels the object covers, not from its distance alone.
- A size does not switch back and forth at a limit.
- Textures never take more than the memory budget, even while one changes size.
- The graphics chip receives a set number of bytes in each frame, and no more than one row
  of blocks over it.
- A file that is missing or broken leaves the size under it on screen. A small file that
  fails never takes a bigger size off the screen. Nothing stops the game.

## Use it

Bake the files with `benskin-bake`, then:

```rust,no_run
use benskin_streaming::plugin::{
    StreamedTexture, StreamingConfig, StreamingPlugin, StreamingViewer, TextureStreams,
};
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(StreamingPlugin::<StandardMaterial>::new(StreamingConfig::default()))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut streams: ResMut<TextureStreams>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // The files are in assets/textures/<format>/prop-bench/<size>.ktx2, up to 512 px.
    let texture = streams.add("prop-bench", 512);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.5, 0.5, 0.5))),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        // The texture covers 1.5 m of the bench, which fits in a ball of 0.8 m.
        StreamedTexture { texture, span: 1.5, radius: 0.8 },
    ));
    // Sizes follow this camera, and what it reaches within one second.
    commands.spawn((Camera3d::default(), StreamingViewer::new(1.0)));
}
```

Show a loading screen until `TextureStreams::is_ready()` is true. From then on every object
has at least its smallest size, unless its 64 px file cannot load. `shown` is 0 for such a
texture, and the file is tried again every 30 seconds.

A material may arrive after its object, or change later: each frame points the materials
that are behind at the size shown now. A folder added twice is one texture, which stays until
it is removed twice.

## The files

| File | Holds | Loaded |
|---|---|---|
| `<root>/<format>/<name>/64.ktx2` | Every level from 64 px down to 1 px | Always |
| `<root>/<format>/<name>/<size>.ktx2` | The one level of that size: 128, 256, and so on | When the object is close |

`<format>` is `bc7` on a chip that reads BC, `etc2` on a chip that reads ETC2, and `rgba8`
on any other. The plugin asks Bevy which one the chip reads. A texture with
transparency has files of another kind in `etc2`, at 8 bits a texel and not 4. Add it with
`add_transparent`, and set the `alpha_mode` of its material. The manifest of `benskin-bake`
says which textures these are.

In a browser, set `AssetMetaCheck::Never` on Bevy's `AssetPlugin`, so that it does not ask
the server for a `.meta` file beside each texture.

## The limits of a quality tier

`StreamingConfig` holds them. A game makes one for each tier.

| Field | Meaning | Default |
|---|---|---|
| `settings.memory_budget` | The most bytes of texture on the graphics chip | 64 MB |
| `settings.texels_per_pixel` | 1.0 is sharp. A lower value saves memory | 1.0 |
| `settings.shrink_margin` | How far the need falls under a limit before a size shrinks | 0.25 |
| `settings.retry_after` | Seconds before a failed size is tried again | 30 |
| `upload_bytes_per_frame` | The most bytes sent to the chip in a frame | 256 KB |
| `file_cache_bytes` | Bytes of dropped files kept for the next ask | 8 MB |
| `root` | The folder of the files, under Bevy's asset folder | `textures` |

When the player picks another quality, call `TextureStreams::set_limits` with the limits of the
new tier. Textures grow or shrink to them from the next frame on. A size that is already on its
way to the chip still arrives, so memory can stay over a smaller budget for a few frames. The
smallest size, the folder and the format stay as they were at the start.

## How it is built

The crate has ports and adapters. Each ring knows only the rings before it.

| Ring | Module | Holds |
|---|---|---|
| Domain | `domain` | The rules, with no file, clock or graphics chip |
| Ports | `ports` | `Files` and `Chip`, and the tests every adapter passes |
| Use case | `usecase` | One frame of streaming, written against the ports |
| Facade | `cache` | A cache of dropped files, in front of any `Files` adapter |
| Adapters | `adapters` | `Files` through Bevy's asset server, `Chip` through its render world |
| Plugin | `plugin` | Puts the adapters behind the ports. Only a game's `main` adds it |

The rules are pure functions and one state machine:

| Rule | Function |
|---|---|
| The size a texture needs | `domain::choose::choose_size` |
| Who gets its size when memory is short | `domain::budget::plan` |
| What to load, send and show next | `domain::streams::Streams` |
| The pieces sent in one frame | `domain::upload::Cursor` |
| How near something is | `domain::near::Viewpoint` and `Band` |

To write another adapter, implement a port and run `ports::testkit` on it. The `testkit`
feature gives the tests and two adapters that keep everything in memory.

## Use the viewer for something else

`Viewpoints` holds the place, the speed and the lens of each `StreamingViewer` in every
frame. Anything that loads by distance can read it:

```rust,no_run
use benskin_streaming::{domain::near::Band, plugin::Viewpoints};
use bevy::prelude::*;

const STREET: Band = Band { enter: 120.0, leave: 150.0 };

fn is_street_near(viewpoints: &Viewpoints, centre: Vec3, radius: f32, was_near: bool) -> bool {
    viewpoints.0.iter().any(|(viewpoint, lookahead)| {
        STREET.is_near(was_near, viewpoint.distance(centre, radius, *lookahead))
    })
}
```

## What it does not do

- It streams one texture of a material. `TextureSlot` says which one. For `StandardMaterial`
  it is the base colour.
- It does not stream meshes or sounds.
- After the graphics chip is lost and found again, textures over the smallest size are empty
  until they change size.
- It reads square textures whose side is a power of two.

## Try it

```sh
scripts/texture-proof.sh
```

bakes 67 test textures and crosses a test street with streaming and without. It needs a
screen and a graphics chip that reads BC7.
