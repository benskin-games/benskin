# Track the memory of the running game

To see how much memory the game takes while you play, run `just memory` in a second terminal. It works
beside any version of the game: an installed one, or that of `just play`. You can start it first: it then waits for the game.

```
  4:12   3,120 MB  [########------------] 39% of 8,000 MB (high)  peak 3,340 MB  graphics 2,210 MB
```

| Part | What it says |
|---|---|
| `3,120 MB` | The RAM of the game now |
| `39% of 8,000 MB (high)` | The [limit](../reference/budgets.md#memory) of the quality you picked |
| `peak` | The most RAM since the start of the command |
| `graphics` | The memory on the graphics card. It is apart from the RAM and has no limit |

The command ends with the game, or with Ctrl+C. It then says the peak, and how much the memory changed
in a minute. Every number goes into a file in `target/memory`, which a spreadsheet opens.

## Find a leak

1. Ride the same streets again and again, for 10 minutes or more. New streets load new models, and that is no leak.
2. Stop the command, and read the change in a minute.
3. When it stays well over zero, look in the file for the moment when the memory starts to grow.

## Options

| Option | Effect |
|---|---|
| `--program demo` | Follows `just demo`. It also takes `bench` and `showroom` |
| `--phone` | Follows the game on an Android phone, over `adb`. Turn on USB debugging first |
| `--every 5` | Reads every 5 seconds. Without it: 1 second, or 5 for a phone |
| `--out ride.csv` | Writes the numbers there |

On a phone, the RAM of the phone decides the limit.

## Where the number of the graphics card is missing

macOS does not say it. On Linux, it needs an open driver or `nvidia-smi`. On Windows, it needs Windows 10 or newer.

The command sees the game from outside, so it cannot say which textures or models take the memory.
