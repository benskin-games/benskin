# Measure frame times

To know what a change costs, ride the street before it and after it, on the same computer.

1. Close every other program. Plug a laptop in.
2. On the version before the change, run `just bench --out target/bench/before.json`. A window
   opens, the bike rides alone for two minutes, and the program stops.
3. Read the first lines of the table. When one says `NOT A RESULT`, use the numbers only to check
   the tool.
4. On the version after the change, run `just bench --out target/bench/after.json`.
5. Run `just bench-compare target/bench/before.json target/bench/after.json`.

Before you trust a small difference, find how much this computer moves by itself:

1. Measure the same version five times.
2. Take the lowest and the highest 99th percentile of the five.
3. Ignore any difference smaller than the gap between them.

To check that the tool sees a slower game, compare a run with `--slow-ms 5` to one without it. The
processor waits 5 ms in each frame. A slow graphics chip hides that wait. If you see no difference, add
`--size 320x180` to both runs, so that the chip has little to draw.

To see whether a computer rides faster when the engine splits less work between its cores, start a
demo build with few threads: `BENSKIN_THREADS=few just demo place start`. Compare the numbers on the screen with
those of a start without it.

To measure another town, put its key before the command: `BENSKIN_MAP=mountain-town just bench`.

To measure another scene, or the Android build, see
[what the report holds and how a scene calls it](../reference/bench.md).
