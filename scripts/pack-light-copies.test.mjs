import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { isForAPhone } from "./pack-models.mjs";

const game = join(import.meta.dirname, "../crates/game");
const models = readdirSync(join(game, "assets/models"));

test("a phone gets the simple copy of a model with one, and not the whole model", () => {
  const simple = models.filter((name) => name.endsWith("-simple.glb"));
  assert.ok(simple.length > 20);
  for (const name of simple) {
    assert.ok(isForAPhone(`models/${name}`), name);
    // `show/pylons.rs` opens all three models of a pylon.
    const isOpened = name === "prop-pylon-simple.glb";
    assert.equal(isForAPhone(`models/${name.replace("-simple", "")}`), isOpened, name);
  }
});

test("a phone gets the light copies of those who live in the town, and no whole ones", () => {
  const names = readFileSync(join(game, "src/show/neighbours.rs"), "utf8").matchAll(/=> "([a-z-]+)"/g);
  const people = [...names].map(([, name]) => name);
  assert.ok(people.length > 20);
  for (const name of people) {
    assert.ok(!isForAPhone(`models/${name}.glb`), name);
    for (const file of [`${name}-light.glb`, `${name}-small.png`]) {
      assert.ok(isForAPhone(`models/${file}`) && existsSync(join(game, "assets/models", file)), file);
    }
  }
});
