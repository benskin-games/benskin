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
   The driver and the bench stream their texture, so both must name the same commit: copy both.
5. When the walk or the run of an animal or a passenger changed, write its new speed in `crates/game/src/show/walking/model.rs`.
   At that speed, its feet do not slide.
6. Run `just test`. It fails when a file and its line do not match.
7. Run `just showroom --only <name>` and look at the pictures in `target/showroom`: see
   [the look of a model](../reference/model-look.md).

## When several models share one picture

The models of the fishing village hold no picture. Their files name one, and the game loads it once:

- `assets/materials/NAME-1024.png`, and `NAME-256.png` for the light levels. `SOURCES.txt` beside them
  has one line for each, as for the models.
- `town_look/village.rs` names the picture, the files of each model and their light copies.
- `town_view/pictures.rs` loads it in the size of the level.

To change the picture, copy both sizes from `materials/` in benskin-assets.
