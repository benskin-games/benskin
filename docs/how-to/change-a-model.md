# Add or change a model

Nobody edits a model here by hand. The clean models in `crates/game/assets/models/` come from
[benskin-assets](https://github.com/benskin-games/benskin-assets). To change one, you need that
repository and its tools, which include Blender.

1. In `benskin-assets`, change the source of the model, its recipe or the script, and merge it.
2. On its `main`, run `just meshes`.
3. Copy the file from `models/clean/` to `crates/game/assets/models/`.
   When a `-light.glb` file is beside it, copy that one too: the lowest quality tier shows it.
   A person or an animal also has a `-fine.glb` file, which a strong computer shows from near. All three files must
   come from the same run, because they share one skeleton.
   A person or an animal also has a `-small.png` file: it is the texture that they all show.
4. Write its line in `SOURCES.txt`, in the same folder: the file, the commit of `benskin-assets`,
   the licence and the SHA-256. The detailed buildings (`building-…-fine…`) have their lines in `SOURCES-detailed.txt`.
   The driver and the bench stream their texture, so both must name the same commit: copy both.
5. When the walk or the run of an animal or a passenger changed, write its new speed in `crates/game/src/show/walking/model.rs`.
   At that speed, its feet do not slide.
6. Run `just test`. It fails when a file and its line do not match.
7. Run `just showroom --only <name>` and look at the pictures in `target/showroom`: see
   [the look of a model](../reference/model-look.md).

## Let several models share one picture

One picture for a whole quarter costs less memory than one in each model.

1. In `benskin-assets`, name the picture in the field `material` of the recipe of each mesh. The model
   then holds no picture, and its material has that name.
2. Copy `NAME-1024.png` and `NAME-256.png` from `materials/` to `crates/game/assets/materials/`. The light
   levels show the smaller one.
3. Write a line for each in `SOURCES.txt` there, as for a model.
4. Name the model and its light copy in `Look::textured`, in `crates/game/src/show/town_look.rs`.

The game finds the picture by the name of the material and loads it once.

## Change the picture of the food

All food at the stalls shares the picture `food`. Its light copies are files that somebody made by hand,
and their names end with `-simple.glb`. `town_view/light_copies.rs` lists the food, and
`town_view/food.rs` shows it. To change the picture, copy both sizes from `materials/` in benskin-assets.
