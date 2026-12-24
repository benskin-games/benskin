# Budgets

60 frames per second is the minimum on every platform the game promises. A change that breaks
a budget does not merge.

| Budget | Computer | Phone | Browser | Measured by |
|---|---|---|---|---|
| Frame time | 16.7 ms | 16.7 ms | 16.7 ms | `just bench`, which has no chase yet: its bike never stops, so no client flees |
| Physics and rules | 3 ms | 3 ms | 3 ms | `just bench` |
| Triangles on screen | 250,000 | 60,000 | 50,000 | `just bench` |
| Draw calls | 250 | 100 | 100 | `just bench` |
| Memory | 1,000 MB | 400 MB | 400 MB | `just bench` |

99% of the frames of a two-minute ride with a chase hold the frame time. Physics and rules are part
of each frame. Triangles and draw calls are for the lowest [quality tier](quality.md) of the platform.

| Size of a download | Limit | Measured by |
|---|---|---|
| Android | 60 MB | The `daily` workflow |
| Browser, first load | 25 MB, compressed | The `daily` and `bench` workflows |

The `bench` workflow checks physics, triangles, draw calls and the browser size every night and on
pull requests. [Frame time and memory need a real graphics chip](bench.md#every-night).

The limits for triangles, draw calls and physics are proposed until gate 1 measures them on
the reference phone and on a computer with integrated graphics.

## Where 60 frames per second holds

| Platform | Lowest device |
|---|---|
| Phone | Android 10, 64-bit ARM, 3 GB of RAM. The reference phone is not chosen yet |
| Computer | A 64-bit processor with integrated graphics |
| Browser | WebGL2 on either of the two devices above |

A device under this line may start the game, without a promise. The game must lower its resolution
and quality before it drops a frame. The rules run at a fixed rate, so a slow device never
changes them.
