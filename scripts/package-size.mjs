#!/usr/bin/env node
// Fails when a package that a player downloads is over the limit of its platform.
// Usage: node scripts/package-size.mjs <computer|phone> <file or folder>...

import { readdirSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { format, sizeLimit } from "./size-budget.mjs";

const ROWS = { computer: "Computer, first download", phone: "Phone, first download" };

const [platform, ...paths] = process.argv.slice(2);
if (!Object.hasOwn(ROWS, platform ?? "") || paths.length === 0) {
  console.error("usage: package-size.mjs <computer|phone> <file or folder>...");
  process.exit(2);
}

let files;
let limit;
try {
  limit = sizeLimit(ROWS[platform]);
  files = paths
    .flatMap((path) => (statSync(path).isDirectory() ? readdirSync(path).map((name) => join(path, name)) : [path]))
    .map((path) => ({ name: basename(path), stat: statSync(path) }))
    .filter(({ stat }) => stat.isFile())
    .map(({ name, stat }) => ({ name, bytes: stat.size }));
} catch (error) {
  console.error(error.message);
  process.exit(2);
}
if (files.length === 0) {
  console.error(`${paths.join(", ")}: no package to measure`);
  process.exit(2);
}

const { name, bytes } = files.reduce((largest, file) => (file.bytes > largest.bytes ? file : largest));
const verdict = `${name} is ${format(bytes)}. The limit for a ${platform} is ${format(limit)}.`;
if (bytes > limit) {
  console.error(`${verdict} FAIL. See docs/reference/budgets.md.`);
  process.exit(1);
}
console.log(`${verdict} Pass.`);
