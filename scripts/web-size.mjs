#!/usr/bin/env node
// Reports the raw and gzip-compressed size of the browser build and enforces its budgets.
// What loads during a ride is reported apart: a texture over 64 px, when its object is close,
// someone who walks, when they first appear, a tune of the radio, when a bar is close, and a model of
// the town that does not stand near the start, when the player comes near it.

import { appendFileSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { gzipSync } from "node:zlib";
import { format, sizeLimit } from "./size-budget.mjs";

// The game loads the files of these models on demand. Goats stand in the street from the start.
const GAME = join(import.meta.dirname, "../crates/game/src");
const read = (path) => readFileSync(path, "utf8");
const CODE = ["walking/model.rs", "pedestrians.rs"].map((file) => read(join(GAME, "show", file))).join("");
const MET_LATER = new Set([...CODE.matchAll(/=> "([\w-]+)"/g)].map(([, name]) => name));
MET_LATER.delete("goat");
// `town_view/loading.rs` loads the models that these files name. `just first-models` lists those near the start.
const TOWN_CODE = [
  ...readdirSync(join(GAME, "show/town_look")).map((file) => join("show/town_look", file)),
  "show/town_look.rs", "show/town_view/copies.rs", "show/vehicle_look.rs", "wares.rs",
].map((file) => read(join(GAME, file))).join("");
const TOWN = new Set([...TOWN_CODE.matchAll(/"((?:building|prop)-[\w-]+)"/g)].map(([, name]) => name));
const NEAR_THE_START = new Set(read(join(import.meta.dirname, "first-models.txt")).trim().split("\n"));
const FIRST = sizeLimit("Browser, first load");
const ALL = sizeLimit("Browser, in all");
const directory = process.argv[2] ?? "target/web";
// Where the numbers go as JSON, for the history of the `bench` workflow.
const output = process.argv[3];

function collect(dir) {
  const files = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name.startsWith(".")) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...collect(path));
      continue;
    }
    if (!entry.isFile()) {
      throw new Error(`unsupported entry ${path}`);
    }
    const bytes = readFileSync(path);
    files.push({
      name: relative(directory, path).split(sep).join("/"),
      raw: bytes.length,
      gzip: gzipSync(bytes, { level: 9 }).length,
    });
  }
  return files;
}

let files;
try {
  files = collect(directory).sort((left, right) => left.name.localeCompare(right.name));
} catch (error) {
  console.error(`Cannot read ${directory}: ${error.message}`);
  process.exit(2);
}

if (files.length === 0) {
  console.error(`${directory} has no build files`);
  process.exit(2);
}

const sum = (files, key) => files.reduce((total, file) => total + file[key], 0);
const isTexture = ({ name }) => /(^|\/)textures\/.+\/\d+\.ktx2$/.test(name) && !name.endsWith("/64.ktx2");
/** `zebu.glb`, its light copy `zebu-light.glb`, and its coats `zebu-small.png` and `zebu-brown-small.png`. */
function isMetLater({ name }) {
  const file = name.match(/(?:^|\/)models\/([^/]+)\.(?:glb|png)$/)?.[1];
  if (!file) return false;
  return [file, file.replace(/-(light|small)$/, ""), file.replace(/-\w+-small$/, "")].some((model) => MET_LATER.has(model));
}
const isTune = ({ name }) => /(^|\/)sounds\/radio-[\w-]+\.ogg$/.test(name);
/** A model of the town that stands farther away than the first ones. A name that the game does not have counts as first load. */
function isFarTown({ name }) {
  const file = name.match(/(?:^|\/)models\/([^/]+)\.glb$/)?.[1];
  return TOWN.has(file) && !NEAR_THE_START.has(file);
}
const isLater = (file) => isTexture(file) || isMetLater(file) || isTune(file) || isFarTown(file);
/** What a browser may load during a ride. It reads one of the formats, so the largest one counts. */
function mostRead(textures) {
  const formats = Object.values(Object.groupBy(textures, ({ name }) => name.match(/textures\/([^/]+)\//)[1]));
  return Math.max(0, ...formats.map((files) => sum(files, "gzip")));
}
const later = files.filter(isLater);
files = files.filter((file) => !isLater(file));
const raw = sum(files, "raw");
const compressed = sum(files, "gzip");
const textures = later.filter(isTexture);
const met = later.filter(isMetLater);
const town = later.filter((file) => isFarTown(file) && !isMetLater(file));
const tunes = later.filter(isTune);
const inAll = compressed + mostRead(textures) + sum(met, "gzip") + sum(tunes, "gzip") + sum(town, "gzip");
const verdict = (bytes, limit) => (bytes <= limit ? "Pass" : "FAIL");
const report = [
  "### Browser first load",
  "",
  "| File | Raw | Compressed (gzip) |",
  "|---|---:|---:|",
  ...files.map((file) => `| \`${file.name}\` | ${format(file.raw)} | ${format(file.gzip)} |`),
  `| **Total** | **${format(raw)}** | **${format(compressed)}** |`,
  "",
  `First load: ${format(compressed)} compressed. The limit is ${format(FIRST)}. ${verdict(compressed, FIRST)}.`,
  `In all, with every texture in one format: ${format(inAll)}. The limit is ${format(ALL)}. ${verdict(inAll, ALL)}.`,
  ...(later.length === 0
    ? []
    : [
        "",
        `Loaded later, when an object is close: ${textures.length} textures, ${format(sum(textures, "raw"))} raw. A browser reads one of the formats.`,
        `Loaded later, when someone first appears: ${met.length} files, ${format(sum(met, "gzip"))} compressed.`,
        `Loaded later, when a bar is close: ${tunes.length} tunes, ${format(sum(tunes, "gzip"))} compressed.`,
        `Loaded later, when the player comes near: ${town.length} models of the town, ${format(sum(town, "gzip"))} compressed.`,
      ]),
].join("\n");

console.log(report);
if (output) {
  writeFileSync(output, `${JSON.stringify({ raw, compressed, budget: FIRST, in_all: inAll, budget_in_all: ALL })}\n`);
}
if (process.env.GITHUB_STEP_SUMMARY) {
  try {
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${report}\n`);
  } catch (error) {
    console.error(`Cannot write the workflow summary: ${error.message}`);
    process.exit(2);
  }
}
for (const [name, bytes, limit] of [["first load", compressed, FIRST], ["build in all", inAll, ALL]]) {
  if (bytes > limit) {
    console.error(`Browser ${name} is ${format(bytes)}, over the limit of ${format(limit)}.`);
    process.exitCode = 1;
  }
}
