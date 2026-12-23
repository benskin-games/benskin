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

## Limits of each quality tier

The maintainer approved these values on 2026-12-23. They are in
`crates/game/src/textures.rs`. No phone has measured them yet.

| Tier | Memory for textures | Sent to the chip in a frame | Texels for each pixel | Files kept in memory |
|---|---:|---:|---:|---:|
| Low | 24 MB | 128 KB | 0.75 | 4 MB |
| Medium | 64 MB | 256 KB | 1.0 | 8 MB |
| High | 160 MB | 512 KB | 1.0 | 16 MB |

The memory for textures is part of the 400 MB of [the budgets](budgets.md).

## What is not built yet

- The game streams no texture yet: no model in the game has baked files. It uses the Low
  tier until #24 picks one.
- No workflow bakes the textures or puts them in a build: #93. The phone package stops
  at 512 px.
- The browser build counts every file in `target/web` as first load. The bigger sizes must
  stay out of that count when they join the build: #93.
- No phone has run it. The first time a size is drawn took one long frame on a software
  renderer. The reference phone of #16 must show whether a phone does the same.
