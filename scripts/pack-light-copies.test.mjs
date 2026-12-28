import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { isForAPhone } from "./pack-models.mjs";

const game = join(import.meta.dirname, "../crates/game");
const models = readdirSync(join(game, "assets/models"));

test("a phone gets the simple copy of a model with one, and not the whole model", () => {
  // Up close, a phone opens the whole models of the food and of the hill.
  const list = readFileSync(join(game, "src/show/town_view/light_copies.rs"), "utf8").split("const HILL")[1];
  const opened = new Set([...list.split("/// The file of")[0].matchAll(/"([a-z-]+[a-z0-9])"/g)].map(([, name]) => `${name}-simple.glb`));
  assert.ok(opened.size > 20);
  const simple = models.filter((name) => name.endsWith("-simple.glb") && !opened.has(name));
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

test("a phone keeps the plain model of a building, and gets no detailed one", () => {
  const list = readFileSync(join(game, "src/show/town_look/detailed/tables.rs"), "utf8");
  const names = [...list.matchAll(/"((?:building|prop)-[a-z0-9-]+)"/g)].map(([, name]) => name);
  assert.ok(names.length > 90);
  for (const name of names) {
    // Where the plain model has a simple copy, a phone gets that one instead.
    const plain = models.includes(`${name}-simple.glb`) ? `${name}-simple` : name;
    assert.equal(isForAPhone(`models/${plain}.glb`), !/-fine(-light)?$/.test(name), name);
  }
});

test("each detailed building has its large picture beside it, which a phone does not get", () => {
  const list = readFileSync(join(game, "src/show/town_look/detailed/tables.rs"), "utf8");
  const whole = new Set([...list.matchAll(/"(building-[a-z0-9-]+-fine)"/g)].map(([, name]) => name));
  assert.ok(whole.size > 20);
  for (const name of whole) {
    assert.ok(models.includes(`${name}.jpg`), name);
    assert.ok(!isForAPhone(`models/${name}.jpg`), name);
  }
});

test("a phone gets no copy that a detailed building shows from far", () => {
  const copies = models.filter((name) => name.endsWith("-fine-afar.glb"));
  assert.ok(copies.length > 90);
  for (const name of copies) assert.ok(!isForAPhone(`models/${name}`), name);
});

test("a phone gets no copy that a detailed building shows halfway", () => {
  const copies = models.filter((name) => name.endsWith("-fine-halfway.glb"));
  assert.ok(copies.length > 90);
  for (const name of copies) assert.ok(!isForAPhone(`models/${name}`), name);
});

test("each detailed group beside a house and each sign has its three files, which a phone does not get", () => {
  const list = readFileSync(join(game, "src/show/town_look/detailed/tables.rs"), "utf8");
  // What stands on a terrace keeps its picture inside its model, so it has no third file.
  const others = list.replace(/const OFF_A_TERRACE.*?\n\];/s, "");
  const groups = [...others.matchAll(/"((?:beside|prop)-[a-z-]+-fine)"/g)].map(([, name]) => name);
  assert.ok(groups.length > 30);
  for (const file of groups.flatMap((name) => [`${name}.glb`, `${name}.jpg`, `${name}-light.glb`])) {
    assert.ok(models.includes(file), file);
    assert.ok(!isForAPhone(`models/${file}`), file);
  }
});

test("a phone gets the fine vehicles", () => {
  assert.ok(models.includes("prop-taxi-fine.glb"));
  assert.ok(isForAPhone("models/prop-taxi-fine.glb"));
});
