# Questions for the maintainer

Open decisions of #61, texture streaming. Delete this file when they are answered.

| # | Question | What I did meanwhile |
|---|---|---|
| 1 | Do you approve the limits of each tier: 24, 64 and 160 MB of textures, and 128, 256 and 512 KB sent in a frame? | They are in `crates/game/src/textures.rs`, marked as proposed |
| 2 | Do you approve the KPI targets in the change record of #61? | They are marked as proposed |
| 3 | The phone package holds every size of every model. Do phones stop at 512 px, do bigger sizes come as a later download, or is the larger package accepted? | Nothing. The tool bakes every size up to the largest of each model |
| 4 | The first time a size is drawn, the software renderer here takes one long frame. Who measures this on a phone? | The test scene reports the first crossing and the second one apart |
| 5 | Does any model need transparency on a phone? The ETC2 encoder writes none. | BC7 keeps transparency. ETC2 drops it |
| 6 | Do you accept ADR 0004? | It is proposed |
| 7 | May a mesh recipe in `benskin-assets` hold `texture_px`? `check_recipes.py` must allow the key. | The tool reads the key when it is there. I changed nothing in `benskin-assets` |
| 8 | Should every crate name its ring, so that `rings.mjs` can run in `just check`? | The two new crates name theirs. The check is not wired, because `crates/sim` is not mine to change |
| 9 | Should a ticket cover the workflows: bake in the daily build, and keep the bigger sizes out of the browser's first-load count? | Nothing. A workflow change is high tier |
| 10 | The game uses the Low tier until #24 picks one. Is that right? | `ViewPlugin` adds the plugin with `TextureTier::Low` |
