#!/usr/bin/env node
// Brings the 2048 px textures of large-textures.txt from benskin-assets, bakes them, and puts them in
// the assets of the game, for `just play`. It does this once, and again when the list changes.
// Without a network, the game plays with the small textures inside its models.
// Usage: node scripts/large-textures.mjs

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(import.meta.dirname, "..");
const LIST = join(import.meta.dirname, "large-textures.txt");
const FROM = "https://raw.githubusercontent.com/benskin-games/benskin-assets";
const AT_ONCE = 8;

const sha256 = (content) => createHash("sha256").update(content).digest("hex");

export function parse(text) {
  const rows = text.split("\n").filter((line) => line.trim() && !line.startsWith("#"));
  return rows.map((row) => {
    const [file, commit, hash] = row.trim().split(/\s+/);
    return { file, commit, hash, name: file.replace(/\.(glb|png)$/, "") };
  });
}

/** The PNG of a file: itself, or the first texture inside a GLB. */
export function textureIn(file, content) {
  if (file.endsWith(".png")) return content;
  const length = content.readUInt32LE(12);
  const { images, bufferViews } = JSON.parse(content.toString("utf8", 20, 20 + length));
  const { byteOffset = 0, byteLength } = bufferViews[images[0].bufferView];
  const start = 28 + length + byteOffset;
  return content.subarray(start, start + byteLength);
}

/** Brings one texture into `folder`, unless an earlier run did. Nothing is written before it is checked. */
async function bring({ file, commit, hash, name }, folder) {
  const [png, note] = [join(folder, `${name}.png`), join(folder, `${name}.sha256`)];
  if (existsSync(png) && existsSync(note) && readFileSync(note, "utf8") === hash) return;
  const answer = await fetch(`${FROM}/${commit}/models/${file}`);
  if (!answer.ok) throw new Error(`${answer.url} answers ${answer.status}`);
  const content = Buffer.from(await answer.arrayBuffer());
  if (sha256(content) !== hash) throw new Error(`${file} does not have its recorded SHA-256`);
  writeFileSync(png, textureIn(file, content));
  writeFileSync(note, hash);
}

async function main() {
  const [originals, recipes, baked] = ["originals", "recipes", "baked"].map((it) => join(ROOT, "target/large-textures", it));
  const out = join(ROOT, "crates/game/assets/textures");
  const text = readFileSync(LIST, "utf8");
  const [stamp, now] = [join(out, "large-textures.sha256"), sha256(text)];
  if (existsSync(stamp) && readFileSync(stamp, "utf8") === now) return;

  const textures = parse(text);
  console.log(`Bringing ${textures.length} large textures, about 320 MB. This happens once.`);
  for (const folder of [originals, recipes]) mkdirSync(folder, { recursive: true });
  const names = new Set(textures.map(({ name }) => name));
  for (const old of readdirSync(originals)) {
    if (!names.has(old.replace(/\.(png|sha256)$/, ""))) rmSync(join(originals, old));
  }
  const waiting = [...textures];
  const worker = async () => {
    for (let next = waiting.pop(); next; next = waiting.pop()) await bring(next, originals);
  };
  await Promise.all(Array.from({ length: AT_ONCE }, worker));

  for (const name of names) writeFileSync(join(recipes, `${name}.toml`), "texture_px = 2048\n");
  const run = (command, ...options) => execFileSync(command, options, { cwd: ROOT, stdio: "inherit" });
  run("cargo", "run", "--profile", "play", "-q", "-p", "benskin-bake", "--", "bake", originals, baked, "--formats", "bc7", "--recipes", recipes);
  run("node", "scripts/add-textures.mjs", baked, out, "bc7");
  writeFileSync(stamp, now);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await main().catch((error) => {
    console.warn(`The large textures are not there: ${error.message}. The game plays with the small ones, and the next start tries again.`);
  });
}
