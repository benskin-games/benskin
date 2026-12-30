# The bench

`crates/bench` measures any 3D scene of Bevy and knows nothing about Benskin. `just bench` uses it on
the street.

## Options

| Option | Effect | Default |
|---|---|---|
| `--refresh-limit` | Keeps the refresh limit of the screen on | Off. Always on in a browser |
| `--slow-ms N` | The processor waits N ms in each frame, on purpose | 0 |
| `--seconds N` | Measures N seconds of the scene | 120 |
| `--size WxH` | Pixels of the window. A phone and a browser ignore it | 1280x720 |
| `--riders N` | Puts N other moto-taxis on the street of `just bench`, half in each direction | 0 |
| `--crossings N` | Lets N parties of people and animals cross the street of `just bench` | 0 |
| `--market` | Rides in the street of the large market, between its goods and its people, in place of the main street | Off |
| `--tier NAME` | Applies the [quality tier](quality.md) `low`, `medium` or `high` | None. The table then does not judge triangles and draw calls |
| `--platform NAME` | Draws what the tier draws on a `phone`, on a `computer` with a graphics card, or on one with a `built-in-chip`, and judges by its budgets. A `browser` has none, so the bench refuses it. Needs `--tier` | The platform it runs on |
| `--camera NAME` | Rides with this camera: `behind`, `close-up`, `far`, `three-quarter`, `above` or `driver`. From `driver`, the mirrors of the bike draw the street a second time | `behind` |
| `--no-picture` | Opens no window. Only the physics and the rules run | Off |
| `--out FILE` | Writes the JSON there | A new file in `target/bench` |

## A run

| Stage | Ends when | In the report |
|---|---|---|
| Loading | A mesh is drawn, no shader is missing for 5 frames, and no `StillLoading` resource exists | `loading_s`, from the start of the program |
| Warm-up | 5 seconds of the scene passed | Only its length |
| Measuring | The asked time of the scene passed | Everything else |

The time of the scene stands still while it loads. The rider steers in the fixed step, so the path is the
same at any frame rate. The camera follows in each frame, so the picture can differ a little.

A scene that loads for 120 seconds, or a window closed early, ends with an error and no report.

## Numbers

A number that the system cannot give is the text `not measured`.

| Field | Meaning | Where it is measured |
|---|---|---|
| `frame_ms` | From one frame handed to the screen to the next | Everywhere |
| `over_limit_percent` | Share of frames over the frame budget | Everywhere |
| `physics_ms` | The whole fixed step: physics and rules. Only frames that ran one count | Everywhere |
| `triangles` | Triangles of each mesh in view of a 3D camera, without shadow maps | Everywhere |
| `draw_calls` | Draws of meshes, shadows included. A multi-draw counts as every draw in it | Everywhere |
| `memory_mb` | The most memory the program held since it started | Everywhere but in a browser |
| `path` | A digest of every place the scene passed through | Scenes that report it |

`median`, `p99` and `worst` are the middle, the 99th percentile and the largest. `p99` is always a
number that was measured. The limits come from [the budgets](budgets.md), and nowhere else.

Linux and Android keep the peak of `memory_mb` themselves. On Windows and macOS it is the largest of one
sample each second, so a shorter peak can be missing.

`quality_tier` is `none` until the scene sets one in `Scene`. The limits for triangles and draw calls
belong to the lowest tier, so the table judges them only there.

Final passes over the whole picture, such as tone mapping, are not in `draw_calls`.

The processor and the graphics chip work at the same time, so `frame_ms` follows the slower one. A change
that costs the faster one time does not show. A run at a small `--size` shows the cost to the processor.

## When a run is not a result

`is_result` is `false` and `doubts` says why when:

- the graphics chip is software, unknown or missing;
- the build is not optimised;
- each frame was slowed down on purpose;
- the frames keep the pace of the screen although the refresh limit is off.

## Every night

The `bench` workflow runs `just bench-gate` at 03:00 Douala time. It also runs on each pull request that can change the game, once it is no longer a draft. Its computer has
no graphics chip.

| Budget | How the workflow judges it |
|---|---|
| Triangles, draw calls | Two rides on the `low` tier of each platform: alone for 60 seconds, and for 40 seconds with 8 other riders and 40 parties who cross. Both must hold. The counts are the same on every chip |
| Physics and rules | The best of three rides without a picture. A busy computer only adds time |
| Frame time, memory | Not judged. The processor draws the picture, which costs time and memory that a player does not pay |

The run is red when a judged budget is broken, or when a judged number is missing.

The summary of each nightly run shows the last 30 nights, with the frame time and the memory too. The
artifact `bench-trend` holds up to one year, one line of JSON for each night. It is lost when no run
succeeds in saving it for 90 days.

## Call it from another scene

1. Depend on `benskin-bench`: as a dev-dependency for an example, or as an optional dependency
   behind a feature that is off by default.
2. Add `BenchPlugin::new(options)?` to the app, and `options.window("title")` to `DefaultPlugins`.
3. Insert `Scene` with a name and the notes a reader needs. Set `quality_tier` when there is one.
4. Insert `StillLoading` while assets load, and remove it when they are ready.
5. In a fixed step, call `Scene::passes_through` with the place of the camera or the bike.

`BenchOptions::from_args` reads the options above. Where there is no command line, as on Android and in a
browser, use `BenchOptions::default()`: it writes no file.

The log always gets the JSON, on one line after the word `BENCH_JSON`. On Android:

```sh
adb logcat -d | sed -n 's/.*BENCH_JSON //p' > target/bench/phone.json
```
