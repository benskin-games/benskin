// The game leaves out of the movements what never moves a bone: crates/game/src/show/walking/still.rs.
// That keeps every pose only as long as the files are like this.

import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const models = fileURLToPath(new URL("../crates/game/assets/models/", import.meta.url));
// As in `still.rs`.
const STILL = 0.0001;
const LOOKS = 24;
const REST = { translation: [0, 0, 0], scale: [1, 1, 1] };

const away = (one, other) => Math.max(...one.map((it, at) => Math.abs(it - other[at])));

/** For each bone of a file, and each of its parts, the times and places of every clip. */
function parts(file) {
  const bytes = readFileSync(join(models, file));
  const long = bytes.readUInt32LE(12);
  const gltf = JSON.parse(bytes.toString("utf8", 20, 20 + long));
  const found = new Map();
  if (!gltf.skins) return found;
  const read = (index, wide) => {
    const { bufferView, byteOffset = 0, count } = gltf.accessors[index];
    const from = 28 + long + (gltf.bufferViews[bufferView].byteOffset ?? 0) + byteOffset;
    return Array.from({ length: count }, (_, row) =>
      Array.from({ length: wide }, (_, at) => bytes.readFloatLE(from + 4 * (row * wide + at))));
  };
  for (const { channels, samplers } of gltf.animations ?? []) {
    for (const { target: { node, path }, sampler } of channels) {
      if (!(path in REST)) continue;
      const { input, output } = samplers[sampler];
      const { name, [path]: rest = REST[path] } = gltf.nodes[node];
      const key = `${name} ${path}`;
      if (!found.has(key)) found.set(key, { rest, clips: [] });
      found.get(key).clips.push({ times: read(input, 1).flat(), places: read(output, 3) });
    }
  }
  return found;
}

/** The places that the game looks at in a clip. */
function looks({ times, places }) {
  const [start, end] = [times[0], times.at(-1)];
  return Array.from({ length: LOOKS + 1 }, (_, look) => {
    const at = start + ((end - start) * look) / LOOKS;
    const next = Math.max(1, times.findIndex((time) => time >= at));
    if (times.length < 2) return places[0];
    const share = (at - times[next - 1]) / (times[next] - times[next - 1]);
    return places[next - 1].map((it, axis) => it + (places[next][axis] - it) * share);
  });
}

test("a bone whose curve the game leaves out is always where its file starts it", () => {
  const files = readdirSync(models).filter((file) => file.endsWith(".glb"));
  let still = 0;
  for (const file of files) {
    for (const [part, { rest, clips }] of parts(file)) {
      const seen = clips.flatMap(looks);
      if (seen.some((place) => away(place, seen[0]) >= STILL)) continue;
      still += 1;
      const furthest = Math.max(...clips.flatMap((it) => it.places).map((it) => away(it, rest)));
      assert.ok(furthest < 2 * STILL, `${file}: ${part} is up to ${furthest} m away from its start`);
    }
  }
  assert.ok(still > 0);
});
