# Budgets

60 frames per second is the minimum on every platform the game promises. A change that breaks
a budget does not merge.

| Budget | Computer | Phone | Measured by |
|---|---|---|---|
| Frame time | 16.7 ms | 16.7 ms | `just bench`, which has no chase yet: its bike never stops, so no client flees |
| Physics and rules | 3 ms | 3 ms | `just bench` |
| Triangles on screen | 375,000 | 90,000 | `just bench` |
| Draw calls | 250 | 100 | `just bench` |
| Memory | 4,000 MB | 800 MB | `just bench` |
| Memory on `medium` | 6,000 MB | - | `just bench` |
| Memory on `high` | 8,000 MB | - | `just bench` |
| Memory with 6 GB of RAM | - | 1,500 MB | `just bench` |
| Memory with 12 GB of RAM | - | 3,000 MB | `just bench` |

99% of the frames of a two-minute ride with a chase hold the frame time. Physics and rules are part
of each frame. Triangles and draw calls are for the lowest [quality tier](quality.md) of the platform.

The `bench` workflow checks physics, triangles and draw calls every night and on pull requests that
are ready for review. [Frame time and memory need a real graphics chip](bench.md#every-night).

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

On Linux, the game starts itself again at once, with the variables `MALLOC_MMAP_THRESHOLD_` and
`MALLOC_ARENA_MAX`. The C library then gives large pieces of freed memory back, and all threads share two stores
of memory. Without them, the library keeps hundreds of megabytes that the
game used to load its models. `adapters/freed_memory.rs` says how. A value of your own wins.

## No browser version

On 2026-12-25 the maintainer dropped the browser version. No workflow builds, measures or publishes it, and it
has no budget. The public page offers the downloads. The game still holds the code for a browser, and `just web`
still builds it, but nothing checks that it works.

## Sizes

The maintainer set these limits on 2026-12-24. 1 MB is 1,000,000 bytes.

| Download | Limit | Measured by |
|---|---|---|
| Computer, first download | 2 GB | `just package`, so also the `daily` workflow |
| Computer, in all | 12 GB | Nothing yet: no build loads files after the install |
| Phone, first download | 200 MB | `just android`, `just android-test` and `just android-release` |
| Phone, files of the game | 150 MB | `just test-scripts`, so also `just quick` and each pull request |

The files of the game are the models, pictures and sounds, as the package holds them. Their limit is a part of
the 200 MB: it leaves 50 MB for the code. The package holds the code compressed, and the phone unpacks it once,
when it installs the game.

The package of a phone holds copies of the models that pack smaller: `scripts/pack-models.mjs` rounds each
corner by less than a tenth of a millimetre. It leaves out the files that a phone never opens, such as
the photos of ground and walls in 1024 px. It also leaves out a whole model where a phone shows only its
light copy.

A phone may load more after the first download, but it asks the player before a big one. Mobile data
is expensive.

Some hosts allow less than these limits:

| Host | Its own limit |
|---|---|
| [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases), where players get the installer | Each file under 2 GiB |
| [Google Play](https://support.google.com/googleplay/android-developer/answer/9859372) | 500 MB for the base of the app, 1.5 GB for an asset pack, and 30 GB for the packs that load later |

## Limits still proposed

The limits for triangles, draw calls and physics are proposed. Gate 1 measures them on the
reference phone and on a computer with integrated graphics.

On 2026-12-25 the maintainer asked for about half as many triangles again in every model, because the
models did not look real enough. The limit for triangles went up by half with them. No phone has
measured it.

## Triangles of one model

The town may take 21,000 of the triangles on screen on the lowest tier of a phone.
These limits are for one file. The level decides [which copy shows](quality.md).

| Model | Detailed file | Light copy |
|---|---|---|
| Person | 6,000 | 2,800 |
| Large animal, from a goat to a zebu | 4,500 | 1,050 |
| Cat | 2,100 | None: only the levels from Medium up show it |
| Bird, such as a hen | 1,500 | 450 |
| House or public building | 12,000 | 3,000 |
| Vehicle or boat | 12,000 | 1,000 |
| Stall, shop or craft goods | 6,000 | 1,500 |
| Heap of goods | 4,500 | 1,200 |
| Food at a stall, with its crate, basket or table | 8,500 | 1,350 |
| Lamp, pole, sign, furniture or other small thing | 1,500 | 300 |

A person also has a fine copy, with 24,000 triangles and up to 15,000 more for the coils of the hair. The
driver has 29,000, because he is always near. The fine copy of a zebu, goat, pig, dog, donkey or camel has
30,000, that of a cat 20,000 and that of a bird 16,000. [Only a strong computer](quality.md) shows these copies,
and the package of a phone leaves them out.

A very large building is made of several parts. Each [bike of the player](bikes.md) has 42,000, and the game
grows the plants itself.

## Where 60 frames per second holds

| Platform | Lowest device |
|---|---|
| Phone | Android 10, 64-bit ARM, 3 GB of RAM. The reference phone is not chosen yet |
| Computer | A 64-bit processor with integrated graphics |

A device under this line may start the game, without a promise. The game must lower its resolution
and quality before it drops a frame. The rules run at a fixed rate, so a slow device never
changes them.
