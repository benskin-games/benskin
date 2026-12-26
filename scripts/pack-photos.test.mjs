import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { isForAPhone } from "./pack-models.mjs";

const game = join(import.meta.dirname, "../crates/game");

test("a phone gets the photos in the size that it opens, and no larger one", () => {
  const side = readFileSync(join(game, "src/show/photos.rs"), "utf8").match(/Platform::Phone.*=> (\d+)/)?.[1];
  for (const folder of ["ground", "walls"]) {
    const photos = readdirSync(join(game, "assets", folder)).filter((name) => name.endsWith(".png"));
    const kept = photos.filter((name) => isForAPhone(`${folder}/${name}`));
    assert.ok(kept.length > 0 && kept.every((name) => name.endsWith(`-${side}.png`)), kept.join(", "));
    const large = photos.filter((name) => !kept.includes(name));
    for (const name of large) {
      assert.ok(existsSync(join(game, "assets", folder, name.replace(/-\d+\.png$/, `-${side}.png`))), name);
    }
  }
});

test("a phone keeps everything else, also a large picture that several models share", () => {
  for (const path of ["", "models", "models/prop-car.glb", "materials/scrapyard-1024.png", "ground/SOURCES.txt"]) {
    assert.ok(isForAPhone(path), path);
  }
  assert.ok(!isForAPhone("textures"));
});
