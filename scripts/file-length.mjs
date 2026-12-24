#!/usr/bin/env node
// Fails when a file of code is longer than 400 lines, unless `long-files.txt` still allows it.
//
//   git ls-files --cached --others --exclude-standard | node scripts/file-length.mjs [LIST]

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const LIMIT = 400;
const CODE = /\.(rs|mjs|js|css|html|java|kt|sh|wesl|wgsl)$/;
// Code of others, which we only patch.
const NOT_OURS = /^vendor\//;
const list = process.argv[2] ?? join(import.meta.dirname, "long-files.txt");

/** Each file that may still be long, with the open pull request that brings it over the limit. */
const allowed = new Map(
  readFileSync(list, "utf8")
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split(/\s+/)),
);

const lines = new Map(
  readFileSync(0, "utf8")
    .split("\n")
    // A file that was deleted but not committed is still in the list of git.
    .filter((path) => CODE.test(path) && !NOT_OURS.test(path) && existsSync(path))
    .map((path) => [path, readFileSync(path, "utf8").split("\n").length - 1]),
);

const problems = [];
for (const [path, count] of lines) {
  if (count > LIMIT && !allowed.has(path)) {
    problems.push(`${path} has ${count} lines, over ${LIMIT}. Split it by what each part does.`);
  }
}
for (const [path, pullRequest] of allowed) {
  if (!pullRequest && (lines.get(path) ?? 0) <= LIMIT) {
    problems.push(`${path} is no longer over ${LIMIT} lines. Remove it from ${list}.`);
  }
}
for (const problem of problems) console.error(problem);
if (problems.length > 0) process.exit(1);
console.log(`${lines.size} files of code, ${allowed.size} may still be over ${LIMIT} lines`);
