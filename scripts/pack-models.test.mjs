import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { deflateSync } from "node:zlib";
import { isForAPhone, rounded } from "./pack-models.mjs";

const models = join(import.meta.dirname, "../crates/game/assets/models");
const load = (name) => readFileSync(join(models, `${name}.glb`));

/** The corners of the first mesh, and how far the file says that they reach. */
function shape(file) {
  const long = file.readUInt32LE(12);
  const { accessors, bufferViews, meshes } = JSON.parse(file.toString("utf8", 20, 20 + long));
  const { bufferView, byteOffset = 0, count, min, max } = accessors[meshes[0].primitives[0].attributes.POSITION];
  const start = 28 + long + (bufferViews[bufferView].byteOffset ?? 0) + byteOffset;
  return { corners: Array.from({ length: count * 3 }, (_, i) => file.readFloatLE(start + i * 4)), min, max };
}

test("a corner moves by less than a tenth of a millimetre", () => {
  const file = load("prop-car");
  const [before, after] = [shape(file).corners, shape(rounded(file)).corners];
  const moved = before.map((place, i) => Math.abs(place - after[i]));
  assert.ok(Math.max(...moved) > 0 && Math.max(...moved) < 0.0001);
});

test("a model packs smaller and keeps its length", () => {
  const file = load("prop-car");
  const out = rounded(file);
  assert.equal(out.length, file.length);
  assert.ok(deflateSync(out).length < deflateSync(file).length);
});

test("rounding twice changes nothing more", () => {
  const once = rounded(load("prop-car"));
  assert.ok(once.equals(rounded(once)));
});

test("no corner leaves the box that the file declares", () => {
  const { corners, min, max } = shape(rounded(load("prop-car")));
  assert.ok(corners.every((place, i) => place >= Math.fround(min[i % 3]) && place <= Math.fround(max[i % 3])));
});

test("a phone keeps the fine copies of vehicles and leaves out those of people and animals", () => {
  for (const name of ["driver", "passenger-market-trader", "street-porter", "uniform-honest", "zebu", "goat", "hen", "crossing-dog"]) {
    assert.ok(!isForAPhone(`models/${name}-fine.glb`), name);
    assert.ok(isForAPhone(`models/${name}-light.glb`), name);
  }
  assert.ok(isForAPhone("models/prop-police-car-fine.glb") && isForAPhone("models/handcart-fine.glb"));
});
