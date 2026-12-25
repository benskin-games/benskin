import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { missingIn, parse, textureIn } from "./large-textures.mjs";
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
    assert.match(file, /^[a-z0-9-]+\.(glb|png)$/);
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

test("the desktop package also gets the textures that only Blender makes, and no other twice", (t) => {
  const folder = mkdtempSync(join(tmpdir(), "originals-"));
  t.after(() => rmSync(folder, { recursive: true }));
  for (const file of ["bike.png", "driver.png", "notes.txt"]) writeFileSync(join(folder, file), "");
  assert.deepEqual(missingIn(new Set(["driver"]), folder), ["bike.png"]);
});

test("only the desktop packages get the large textures: the browser must stay small", () => {
  const daily = readFileSync(join(import.meta.dirname, "../.github/workflows/daily.yml"), "utf8");
  const job = (name) => daily.split(new RegExp(`^  ${name}:$`, "m"))[1].split(/^  [a-z-]+:$/m)[0];
  const taken = (name) => job(name).match(/download-artifact@v4\s+with:\s+name: (\S+)/)[1];
  assert.deepEqual([taken("desktop"), taken("web")], ["desktop-textures", "textures"]);
});
