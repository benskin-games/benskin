#!/usr/bin/env node
// Reports the raw and gzip-compressed size of the browser build and enforces its budget.

import { appendFileSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { gzipSync } from "node:zlib";

const BUDGET = 25_000_000;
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
      name: relative(directory, path),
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

const format = (bytes) => {
  if (bytes < 1_000) return `${bytes} B`;
  if (bytes < 1_000_000) return `${(bytes / 1_000).toFixed(1)} KB`;
  return `${(bytes / 1_000_000).toFixed(1)} MB`;
};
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
if (output) {
  writeFileSync(output, `${JSON.stringify({ raw, compressed, budget: BUDGET })}\n`);
}
if (process.env.GITHUB_STEP_SUMMARY) {
  try {
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${report}\n`);
  } catch (error) {
    console.error(`Cannot write the workflow summary: ${error.message}`);
    process.exit(2);
  }
}
if (compressed > BUDGET) {
  console.error(`Browser first load is ${format(compressed)}, over the ${format(BUDGET)} budget.`);
  process.exit(1);
}
