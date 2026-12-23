#!/usr/bin/env node
// Puts baked textures into a build, in the formats that its devices read.
// Usage: node scripts/add-textures.mjs <baked> <out> <format>...
// Without baked files, the game keeps the small textures inside its models, so a build still works.

import { cpSync, existsSync, rmSync } from "node:fs";
import { join } from "node:path";

const [baked, out, ...formats] = process.argv.slice(2);
if (!baked || !out || formats.length === 0) {
  console.error("usage: add-textures.mjs <baked> <out> <format>...");
  process.exit(2);
}

// What an earlier build left there must not stay.
rmSync(out, { recursive: true, force: true });
if (!existsSync(join(baked, "manifest.toml"))) {
  console.log(`No baked textures in ${baked}: this build has none. "just textures" makes them.`);
  process.exit(0);
}
for (const name of ["manifest.toml", ...formats]) {
  if (!existsSync(join(baked, name))) {
    console.error(`${join(baked, name)} is missing: bake the textures again.`);
    process.exit(1);
  }
  cpSync(join(baked, name), join(out, name), { recursive: true });
}
console.log(`Added the ${formats.join(" and ")} textures to ${out}`);
