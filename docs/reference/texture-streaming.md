# Texture streaming

The game always holds the 64 px size of each texture. It loads a bigger size when the object
is large on screen, and frees it when the object is small again. The code is in
`crates/streaming`, and its [README](../../crates/streaming/README.md) lists the settings.

## Commands

| Command | Does |
|---|---|
| `just textures` | Turns each original into every size, in `target/textures` |
| `just textures <originals> <out> <recipes>` | The same, with the three folders named |
| `just textures <originals> <out> <recipes> 512` | The same for a phone package: no model goes over 512 px |
| `just large-textures` | Brings the originals of people, animals and vehicles, bakes them, and puts them in the assets of the game. `just play` runs it |
| `just desktop-textures` | Bakes the same large textures for `just package`, with those of `just originals`, to `target/textures` |
| `just originals` | Copies the originals of the bike, the driver and the bench out of a checkout of `benskin-assets`, to `target/originals` |
| `scripts/texture-proof.sh` | Bakes 67 test textures and crosses the test street, with streaming and without |

## Originals

| Rule | Value |
|---|---|
| File | `<model>.png`, in one folder |
| Size | A square of 2048 px. A smaller power of two works, and stops the sizes there |
| Colours | sRGB, 8 bits a channel, final. The tool does not correct them |
| Transparency | Kept in every format. On a phone, a model with transparency takes 8 bits a texel |
| Largest size | 512 px for a prop, 1024 px for a model whose name starts with `bike` or `sign` |
| Another largest size | `texture_px = 2048` in the recipe of the model |

## Baked files

| File | Holds |
|---|---|
| `target/textures/<format>/<model>/64.ktx2` | Every level from 64 px down to 1 px. Always loaded |
| `target/textures/<format>/<model>/<size>.ktx2` | One level. Loaded when the object is close |
| `target/textures/manifest.toml` | The largest size of each model, and `transparent = true` for a model with transparency |

| Format | For | Bits a texel |
|---|---|---:|
| `bc7` | Computers, and browsers on a computer | 8 |
| `etc2` | Phones, and browsers on a phone | 4, or 8 for a model with transparency |
| `rgba8` | A graphics chip that reads neither | 32 |

The baked files stay out of git. The same originals always give the same files. The tool
empties the folder of a format before it writes there.

## In the game and its builds

Every model whose texture the manifest names streams it, and every coat of a model does too. The name
is that of the file without `-small`: `zebu-black` for `zebu-black-small.png`. The game reads
`assets/textures/manifest.toml` at the start. A texture that it does not name keeps the small size
that its model holds. A model also shows that one until a larger size than 64 px is there.

`just play` brings 124 textures of people, animals, vehicles, ministries, earth houses and
the quarter of the mosque, at 2048 px. That is
about 385 MB, once.
[large-textures.txt](../../scripts/large-textures.txt) names the commit and the SHA-256 of each. A
model that changes needs its new line there, and a test says so. Without a network, the game plays
with the small textures.

The desktop package holds the same textures, with those of the bike and the bench. The builds for
the phone and the browser hold only the bike, the driver and the bench.

The `daily` workflow makes the originals from `benskin-assets`, at the commit that `SOURCES.txt`
names for the bike, the driver and the bench. A model and its original must come from the same commit: another
one can have another layout, and the model would show wrong colours.

| Build | Formats | Largest size |
|---|---|---:|
| `just package`, after `just desktop-textures` | `bc7` | 2048 px |
| `just web`, which nobody publishes | `bc7` and `etc2`. A browser loads one of them | 1024 px |
| `just android`, from `target/phone-textures` | `etc2` | 512 px |

Each takes the baked files that exist, and says so when there are none. For the phone, first run
`just textures target/originals target/phone-textures ../benskin-assets/recipes/meshes 512`.

## Limits of each quality tier

The maintainer approved the limits of memory on 2026-12-23. The values are in
`crates/game/src/show/textures.rs`. No phone has measured them yet.

| Tier | Memory for textures | Sent to the chip in a frame | Texels for each pixel | Files kept in memory |
|---|---:|---:|---:|---:|
| Low | 24 MB | 128 KB | 0.75 | 4 MB |
| Medium | 64 MB | 256 KB | 1.0 | 8 MB |
| High | 160 MB | 512 KB | 1.5 | 16 MB |

High also reads each texture half a level finer (`MipBias`), so that faces and seams stay crisp.

The quality that the player picks says which tier the textures use. Another choice counts from
the next frame, during a ride too.

| Quality | Browser | Phone | Computer |
|---|---|---|---|
| Low | Low | Low | Medium |
| Medium | Medium | Medium | Medium |
| High | Medium | Medium | High |

The memory for textures is part of the limit for memory in [the budgets](budgets.md#memory).

## What is not built yet

- No workflow builds the phone package. The `daily` workflow bakes its textures only to report
  their size.
- No phone has run it. The first time a size is drawn took one long frame on a software
  renderer. The reference phone of #16 must show whether a phone does the same.
