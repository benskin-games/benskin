import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { parse, textureIn } from "./large-textures.mjs";
import { lines } from "./originals.mjs";

const models = join(import.meta.dirname, "../crates/game/assets/models");
const textures = parse(readFileSync(join(import.meta.dirname, "large-textures.txt"), "utf8"));

test("each large texture comes from the commit that made the small one in the game", () => {
  const sources = lines(readFileSync(join(models, "SOURCES.txt"), "utf8"));
  for (const { name, commit } of textures) {
    const inGame = [`${name}-small.png`, `${name}.glb`].find((file) => existsSync(join(models, file)));
    assert.ok(inGame, `the game has no ${name}`);
    assert.equal(sources.get(inGame).commit, commit, `${name} changed: update large-textures.txt`);
  }
});

test("the list names each texture once, with a whole commit and SHA-256", () => {
  assert.equal(new Set(textures.map(({ name }) => name)).size, textures.length);
  for (const { file, commit, hash } of textures) {
    assert.match(file, /^[a-z-]+\.(glb|png)$/);
    assert.match(commit, /^[0-9a-f]{40}$/);
    assert.match(hash, /^[0-9a-f]{64}$/);
  }
});

test("the texture inside a GLB is found", () => {
  const json = Buffer.from(JSON.stringify({ images: [{ bufferView: 0 }], bufferViews: [{ byteOffset: 2, byteLength: 3 }] }));
  const head = Buffer.alloc(20);
  head.writeUInt32LE(json.length, 12);
  const glb = Buffer.concat([head, json, Buffer.alloc(8), Buffer.from("..PNG..")]);
  assert.equal(textureIn("a.glb", glb).toString(), "PNG");
  assert.equal(textureIn("a.png", Buffer.from("PNG")).toString(), "PNG");
});
