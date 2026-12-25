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

All food at the stalls shares one picture. Its files name that picture and do not hold it:

- `assets/materials/food-1024.png`, and `food-256.png` for the light levels. `SOURCES.txt` beside them
  has one line for each, as for the models.
- The light copies are files that somebody made by hand. Their names end with `-simple.glb`.
- `town_view/light_copies.rs` lists the food, `town_view/food.rs` shows it, and `town_view/pictures.rs`
  loads the picture in the size of the level.

To change the picture, copy both sizes from `materials/` in benskin-assets.
