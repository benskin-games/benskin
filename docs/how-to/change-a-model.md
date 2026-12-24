# Add or change a model

Nobody edits a model here by hand. The clean models in `crates/game/assets/models/` come from
[benskin-assets](https://github.com/benskin-games/benskin-assets). To change one, you need that
repository and its tools, which include Blender.

1. In `benskin-assets`, change the source of the model, its recipe or the script, and merge it.
2. On its `main`, run `just meshes`.
3. Copy the file from `models/clean/` to `crates/game/assets/models/`.
   When a `-light.glb` file is beside it, copy that one too: the lowest quality tier shows it.
   A person or an animal also has a `-small.png` file: it is the texture that both show.
4. Write its line in `SOURCES.txt`, in the same folder: the file, the commit of `benskin-assets`,
   the licence and the SHA-256.
   The bike, the driver and the bench stream their texture, so all three must name the same commit:
   copy all three.
5. When the walk or the run of an animal or a passenger changed, write its new speed in `crates/game/src/show/walking/model.rs`.
   At that speed, its feet do not slide.
6. Run `just test`. It fails when a file and its line do not match.
7. Run `just showroom --only <name>` and look at the pictures in `target/showroom`: see
   [the look of a model](../reference/model-look.md).
