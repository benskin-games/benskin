# benskin-bake

Turns each texture into every size the game streams, compressed for the graphics chip.

```sh
benskin-bake bake <originals> <out> [--formats bc7,etc2,rgba8] [--recipes <folder>] [--largest <size>]
```

| Input | Meaning |
|---|---|
| `<originals>/<model>.png` | A square PNG with 8 bits a channel, in sRGB. Its side is a power of two, 2048 px for a game model |
| `<recipes>/<model>.toml` | Optional. `texture_px = 2048` sets the largest size of the model |

| Output | Holds |
|---|---|
| `<out>/<format>/<model>/64.ktx2` | Every level from 64 px down to 1 px |
| `<out>/<format>/<model>/<size>.ktx2` | The one level of each bigger size, up to the largest size of the model |
| `<out>/manifest.toml` | The largest size of each model, and `transparent = true` for a model with transparency |

Without a recipe, a model whose name starts with `bike` or `sign` goes up to 1024 px, and
any other model up to 512 px. With `--largest 512`, no model goes over 512 px, whatever it
asks for: the phone package uses that.

The same input gives the same bytes on every computer. The output is a build product: keep
it out of git. The tool empties `<out>/<format>` before it writes, so that no size or model of
an earlier bake stays in a package.

## The formats

| Format | For | Bits a texel | What the encoder writes |
|---|---|---:|---|
| `bc7` | Computers | 8 | One kind of block, mode 6 |
| `etc2`, solid model | Phones | 4 | The two kinds of block ETC2 shares with ETC1 |
| `etc2`, model with transparency | Phones | 8 | The same block for colour, and an EAC block for opacity |
| `rgba8` | Any other chip | 32 | No compression |

The tool picks the kind of `etc2` for each model: one texel that is not solid is enough for
8 bits. Opacity comes back exactly where a block of 4 by 4 texels has one opacity, or only
clear and solid texels. On a soft edge the largest error is
21 steps of 255 on the test textures. Random opacity, the worst case, gives 29.

The encoders are plain Rust and use no other crate. They are simpler than a full encoder:
edges between two very different colours are softer. `benskin-bake sample <folder> <count>`
writes test textures to try them on.
