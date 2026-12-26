# Track the memory of the running game

To see how much memory the game takes while you play, run `just memory` in a second terminal. It works
beside any version of the game: an installed one, or that of `just play`. You can start it first: it then waits for the game.

```
  4:12   3,120 MB  [########------------] 39% of 8,000 MB (high)  peak 3,340 MB  graphics 2,210 MB  window 1920x1080
        RAM: textures 90 MB, models 410 MB, sounds 17 MB, program and libraries 384 MB, shared with the graphics driver 148 MB, other 2,071 MB
        Graphics: textures 1,020 MB, models 380 MB, screen, shadows and other 610 MB, reserved but empty 200 MB
```

| Part | What it says |
|---|---|
| `3,120 MB` | The RAM of the game now |
| `39% of 8,000 MB (high)` | The [limit](../reference/budgets.md#memory) of the quality you picked |
| `peak` | The most RAM since the start of the command |
| `graphics` | The memory on the graphics card. It is apart from the RAM and has no limit |
| `window` | The size of the game's window in pixels. A larger one takes more graphics memory |
| `RAM:` | What the game keeps in its RAM. Most models are on the graphics chip only. `program and libraries` are the files that the game runs, with those of the graphics driver: only Linux and Android say them. `shared with the graphics driver` is missing with an NVIDIA card, where `program and libraries` contains it. `other` is what nobody can count: the engine, the map, the physics, the animations, and memory that the game freed but the system has not taken back |
| `Graphics:` | What the game holds for the graphics chip. A part of it may be in RAM. `reserved but empty` is room between the used parts |

The command ends with the game, or with Ctrl+C. It then says the peak, how far the memory moved after the
first minute, and which parts grew in a minute. After 10 minutes or more, only the last 5 minutes count for
that, because the town that loads at first is no leak. Every number, with the size of the window, goes into a
file in `target/memory`, which a spreadsheet opens.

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

## Where other tools show more RAM

With an NVIDIA card on Linux, tools such as `top` count the memory of the graphics driver twice. This
command counts it once, so its number is lower. It also counted it twice before 26 December 2026: do not
compare its numbers with older ones.

## Where the parts and the window are missing

Only a computer shows them, and only a game that is new enough. The command and the game talk through
two small files in the settings folder of the game. The command removes them at its end.

On a chip that uses OpenGL, the game cannot count everything. The `Graphics:` line then has the textures and the models only.
