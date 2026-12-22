#!/usr/bin/env node
// Reports the raw and gzip-compressed size of the browser build and enforces its budget.

import { appendFileSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const BUDGET = 25_000_000;
const directory = process.argv[2] ?? "target/web";

let entries;
try {
  entries = readdirSync(directory).sort();
} catch (error) {
  console.error(`Cannot read ${directory}: ${error.message}`);
  process.exit(2);
}

const files = entries
  .filter((name) => !name.startsWith("."))
  .map((name) => join(directory, name))
  .filter((path) => statSync(path).isFile())
  .map((path) => {
    const bytes = readFileSync(path);
    return {
      name: path.slice(directory.length + 1),
      raw: bytes.length,
      gzip: gzipSync(bytes, { level: 9 }).length,
    };
  });

if (files.length === 0) {
  console.error(`${directory} has no build files`);
  process.exit(2);
}

const format = (bytes) =>
  bytes < 1_000_000 ? `${Math.round(bytes / 1_000)} KB` : `${(bytes / 1_000_000).toFixed(1)} MB`;
const raw = files.reduce((sum, file) => sum + file.raw, 0);
const compressed = files.reduce((sum, file) => sum + file.gzip, 0);
const report = [
  "### Browser first load",
  "",
  "| File | Raw | Compressed (gzip) |",
  "|---|---:|---:|",
  ...files.map((file) => `| \`${file.name}\` | ${format(file.raw)} | ${format(file.gzip)} |`),
  `| **Total** | **${format(raw)}** | **${format(compressed)}** |`,
  "",
  `Budget: ${format(BUDGET)} compressed. ${compressed <= BUDGET ? "Pass" : "FAIL"}.`,
].join("\n");

console.log(report);
if (process.env.GITHUB_STEP_SUMMARY) {
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${report}\n`);
}
if (compressed > BUDGET) {
  console.error(`Browser first load is ${format(compressed)}, over the ${format(BUDGET)} budget.`);
  process.exit(1);
}
