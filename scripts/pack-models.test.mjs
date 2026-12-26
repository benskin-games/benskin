import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { deflateSync } from "node:zlib";
import { rounded } from "./pack-models.mjs";

const models = join(import.meta.dirname, "../crates/game/assets/models");
const load = (name) => readFileSync(join(models, `${name}.glb`));

/** Each corner of the first mesh. */
function corners(file) {
  const long = file.readUInt32LE(12);
  const { accessors, bufferViews, meshes } = JSON.parse(file.toString("utf8", 20, 20 + long));
  const { bufferView, byteOffset = 0, count } = accessors[meshes[0].primitives[0].attributes.POSITION];
  const start = 28 + long + (bufferViews[bufferView].byteOffset ?? 0) + byteOffset;
  return Array.from({ length: count * 3 }, (_, i) => file.readFloatLE(start + i * 4));
}

test("a corner moves by less than a tenth of a millimetre", () => {
  const file = load("prop-car");
  const [before, after] = [corners(file), corners(rounded(file))];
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
