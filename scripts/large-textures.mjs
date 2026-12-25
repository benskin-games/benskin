#!/usr/bin/env node
// Brings the 2048 px textures of large-textures.txt from benskin-assets, bakes them, and puts them in
// the assets of the game, for `just play`. It does this once, and again when the list changes.
// Without a network, the game plays with the small textures inside its models.
// Usage: node scripts/large-textures.mjs
//        node scripts/large-textures.mjs <originals> <out>   bakes them for the desktop package, with
//        the textures of <originals> that need Blender. Here, a texture that is missing is an error.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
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

/** The content of an address. A server that does not answer gets two more tries. */
async function download(address, tries = 3) {
  try {
    const answer = await fetch(address);
    if (!answer.ok) throw new Error(`${address} answers ${answer.status}`);
    return Buffer.from(await answer.arrayBuffer());
  } catch (error) {
    if (tries <= 1) throw error;
    return download(address, tries - 1);
  }
}

/** Brings one texture into `folder`, unless an earlier run did. Nothing is written before it is checked. */
async function bring({ file, commit, hash, name }, folder) {
  const [png, note] = [join(folder, `${name}.png`), join(folder, `${name}.sha256`)];
  if (existsSync(png) && existsSync(note) && readFileSync(note, "utf8") === hash) return;
  const content = await download(`${FROM}/${commit}/models/${file}`);
  if (sha256(content) !== hash) throw new Error(`${file} does not have its recorded SHA-256`);
  writeFileSync(png, textureIn(file, content));
  writeFileSync(note, hash);
}

/** The PNG files of a folder that the list does not already have: those that only Blender can make. */
export function missingIn(names, folder) {
  return readdirSync(folder).filter((file) => file.endsWith(".png") && !names.has(basename(file, ".png")));
}

/** Brings every texture of the list, adds those of the folder `more`, and bakes them for computers. */
async function bake(textures, out, more) {
  const [originals, recipes] = ["originals", "recipes"].map((it) => join(ROOT, "target/large-textures", it));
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

  for (const file of more ? missingIn(names, more) : []) {
    copyFileSync(join(more, file), join(originals, file));
    names.add(basename(file, ".png"));
  }
  for (const name of names) writeFileSync(join(recipes, `${name}.toml`), "texture_px = 2048\n");
  // Each side builds this tool with the profile that it uses anyway, or it would be built twice.
  run("cargo", "run", "--profile", more ? "release" : "play", "-q", "-p", "benskin-bake", "--", "bake", originals, out, "--formats", "bc7", "--recipes", recipes);
}

const run = (command, ...options) => execFileSync(command, options, { cwd: ROOT, stdio: "inherit" });

/** For `just play`: into the assets of the game, unless they are there. */
async function play(text) {
  const out = join(ROOT, "crates/game/assets/textures");
  const [stamp, now] = [join(out, "large-textures.sha256"), sha256(text)];
  if (existsSync(stamp) && readFileSync(stamp, "utf8") === now) return;
  const baked = join(ROOT, "target/large-textures/baked");
  await bake(parse(text), baked);
  run("node", "scripts/add-textures.mjs", baked, out, "bc7");
  writeFileSync(stamp, now);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [more, out] = process.argv.slice(2);
  const text = readFileSync(LIST, "utf8");
  if (out) await bake(parse(text), resolve(out), resolve(more));
  else {
    await play(text).catch((error) => {
      console.warn(`The large textures are not there: ${error.message}. The game plays with the small ones, and the next start tries again.`);
    });
  }
}
