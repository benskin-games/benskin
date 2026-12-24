#!/usr/bin/env node
// Finds the 2048 px originals of the textures that the game streams, in a checkout of benskin-assets.
// Usage: node scripts/originals.mjs commit            prints the commit the checkout must be at
//        node scripts/originals.mjs copy <checkout> <out>   copies the originals, after `just meshes`

import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The models that stream their texture. The clouds are drawn without one. */
export const STREAMED = ["bike", "driver", "prop-bench"];

const sources = join(import.meta.dirname, "../crates/game/assets/models/SOURCES.txt");

export function lines(text) {
  const rows = text.split("\n").filter((line) => line.trim() && !line.startsWith("#"));
  return new Map(rows.map((row) => row.trim().split(/\s+/)).map(([file, commit, , sha256]) => [file, { commit, sha256 }]));
}

/** The one commit that made every streamed model: an original only fits the model of its own commit. */
export function commitOf(text) {
  const found = lines(text);
  const commits = new Set(STREAMED.map((name) => found.get(`${name}.glb`)?.commit));
  const [commit] = commits;
  if (commits.size !== 1 || !commit) {
    throw new Error(`SOURCES.txt must name one commit for ${STREAMED.join(", ")}, not ${[...commits].join(", ")}`);
  }
  return commit;
}

function copy(checkout, out) {
  const expected = lines(readFileSync(sources, "utf8"));
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  for (const name of STREAMED) {
    const clean = join(checkout, "models/clean", name);
    const sha256 = createHash("sha256").update(readFileSync(`${clean}.glb`)).digest("hex");
    if (sha256 !== expected.get(`${name}.glb`).sha256) {
      console.log(`::warning::${name}.glb differs from the one in the game. Is benskin-assets at the commit of SOURCES.txt?`);
    }
    copyFileSync(`${clean}.png`, join(out, `${name}.png`));
  }
  console.log(`Copied ${STREAMED.length} originals to ${out}`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, checkout, out] = process.argv.slice(2);
  if (command === "commit") console.log(commitOf(readFileSync(sources, "utf8")));
  else if (command === "copy" && checkout && out) copy(checkout, out);
  else {
    console.error("usage: originals.mjs commit | copy <checkout> <out>");
    process.exit(2);
  }
}
