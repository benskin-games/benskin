# Budgets

60 frames per second is the minimum on every platform the game promises. A change that breaks
a budget does not merge.

| Budget | Limit | Measured by |
|---|---|---|
| Frame time | 16.7 ms or less for 99% of frames, over a two-minute ride with a chase | `just bench`, without a chase until the game has one |
| Physics and rules | 3 ms of each frame | `just bench` |
| Triangles on screen | 60,000 on the lowest tier | `just bench` |
| Draw calls | 100 on the lowest tier | `just bench` |
| Memory | 400 MB | `just bench` |
| Android download | 60 MB | The `daily` workflow |
| Browser, first load | 25 MB, compressed | The `daily` and `bench` workflows |

The `bench` workflow checks physics, triangles, draw calls and the browser size every night and on
pull requests. [Frame time and memory need a real graphics chip](bench.md#every-night).

The limits for triangles, draw calls and physics are proposed until gate 1 measures them on
the reference phone.

## Where 60 frames per second holds

| Platform | Lowest device |
|---|---|
| Phone | Android 10, 64-bit ARM, 3 GB of RAM. The reference phone is not chosen yet |
| Computer | A 64-bit processor with integrated graphics |
| Browser | WebGPU on the computer above, or on a phone with Android 12 or iOS 26. Chrome does not offer it on every graphics chip |

A device under this line may start the game, without a promise. The game must lower its resolution
and quality before it drops a frame. The rules run at a fixed rate, so a slow device never
changes them.
