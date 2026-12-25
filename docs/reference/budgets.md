# Budgets

60 frames per second is the minimum on every platform the game promises. A change that breaks
a budget does not merge.

| Budget | Computer | Phone | Browser | Measured by |
|---|---|---|---|---|
| Frame time | 16.7 ms | 16.7 ms | 16.7 ms | `just bench`, which has no chase yet: its bike never stops, so no client flees |
| Physics and rules | 3 ms | 3 ms | 3 ms | `just bench` |
| Triangles on screen | 375,000 | 90,000 | 90,000 | `just bench` |
| Draw calls | 250 | 100 | 100 | `just bench` |
| Memory | 4,000 MB | 800 MB | 400 MB | `just bench` |
| Memory on `medium` | 6,000 MB | - | - | `just bench` |
| Memory on `high` | 8,000 MB | - | - | `just bench` |
| Memory with 6 GB of RAM | - | 1,500 MB | - | `just bench` |
| Memory with 12 GB of RAM | - | 3,000 MB | - | `just bench` |

99% of the frames of a two-minute ride with a chase hold the frame time. Physics and rules are part
of each frame. Triangles and draw calls are for the lowest [quality tier](quality.md) of the platform.

The `bench` workflow checks physics, triangles, draw calls and the browser size every night and on
pull requests that are ready for review. [Frame time and memory need a real graphics chip](bench.md#every-night).

## Memory

The maintainer set these limits on 2026-12-25. Only the 6 GB for `medium` is still proposed. No real
device has measured them yet. The first row counts where no other row fits.

- **On a computer, the tier decides.** The limits say what the game holds, so a computer needs more RAM than that.
- **On a phone, its RAM decides.** 800 MB is for the weakest phones, with 3 to 4 GB. A phone of 8 GB counts as one of 6.

A phone reports less RAM than its box says. The bench takes the borders that Android takes: 4,800 MiB
for a phone of 6 GB, and 9,216 MiB for one of 12 GB.

Android 17 stops an app that takes too much. Phone makers may change
[Android's own limits](https://source.android.com/docs/core/perf/memory-limiter), read on 2026-12-25:

| RAM of the phone | Limit of the game | Android's limit on screen | Android's limit in the background |
|---|---|---|---|
| 4 GB | 800 MB | 2,048 MiB | 1,024 MiB |
| 6 GB | 1,500 MB | 4,096 MiB | 2,048 MiB |
| 8 GB | 1,500 MB | 5,120 MiB | 3,072 MiB |
| 12 GB | 3,000 MB | 8,192 MiB | 4,096 MiB |
| 16 GB | 3,000 MB | 10,240 MiB | 5,120 MiB |

## Sizes

The maintainer set these limits on 2026-12-24. 1 MB is 1,000,000 bytes.

| Download | Limit | Measured by |
|---|---|---|
| Computer, first download | 2 GB | `just package`, so also the `daily` workflow |
| Computer, in all | 12 GB | Nothing yet: no build loads files after the install |
| Phone, first download | 200 MB | `just android`, `just android-test` and `just android-release` |
| Browser, first load | 50 MB, compressed | `just size`, in the `daily` and `bench` workflows |
| Browser, in all | 250 MB, compressed | `just size`, in the `daily` and `bench` workflows |

"First load" is what the game asks for to open the street. "In all" adds what it loads during a
ride: the larger textures, and each animal or person when they first appear.
A phone may load more after the first download, but it asks the player before a big one. Mobile data
is expensive.

Some hosts allow less than these limits:

| Host | Its own limit |
|---|---|
| [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases), where players get the installer | Each file under 2 GiB |
| [Google Play](https://support.google.com/googleplay/android-developer/answer/9859372) | 500 MB for the base of the app, 1.5 GB for an asset pack, and 30 GB for the packs that load later |
| [GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits), where the browser version is | 1 GB for the site, and about 100 GB of traffic a month |

## Limits still proposed

The limits for triangles, draw calls and physics are proposed. Gate 1 measures them on the
reference phone and on a computer with integrated graphics.

On 2026-12-25 the maintainer asked for about half as many triangles again in every model, because the
models did not look real enough. The limit for triangles went up by half with them. No phone has
measured it.

## Triangles of one model

The town may take 21,000 of the triangles on screen on the lowest tier of a phone and a browser.
These limits are for one file. The level decides [which copy shows](quality.md).

| Model | Detailed file | Light copy |
|---|---|---|
| Person | 6,000 | 2,800 |
| Large animal, from a goat to a zebu | 3,000 | 1,050 |
| Small animal, such as a hen or a cat | 1,500 | 450 |
| House or public building | 12,000 | 3,000 |
| Vehicle or boat | 12,000 | 1,000 |
| Stall, shop or craft goods | 6,000 | 1,500 |
| Heap of goods or food | 4,500 | 1,200 |
| Lamp, pole, sign, furniture or other small thing | 1,500 | 300 |

A very large building is made of several parts. The player's bike keeps its 40,000, and the game
grows the plants itself.

## Where 60 frames per second holds

| Platform | Lowest device |
|---|---|
| Phone | Android 10, 64-bit ARM, 3 GB of RAM. The reference phone is not chosen yet |
| Computer | A 64-bit processor with integrated graphics |
| Browser | WebGL2 on either of the two devices above |

A device under this line may start the game, without a promise. The game must lower its resolution
and quality before it drops a frame. The rules run at a fixed rate, so a slow device never
changes them.
