#!/usr/bin/env node
// Writes the version, the date, the commit and the size of the game into the browser page.
// Trunk runs it after each build.

import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

function stop(message) {
  console.error(`Cannot stamp the page: ${message}`);
  process.exit(1);
}

const directory = process.env.TRUNK_STAGING_DIR ?? stop("TRUNK_STAGING_DIR is not set");
const version = process.env.VERSION ?? (process.env.CI ? stop("VERSION is not set") : "local");
if (!/^[\w.+-]+$/.test(version)) stop(`"${version}" is not a version`);

const games = readdirSync(directory).filter((name) => name.endsWith(".wasm"));
if (games.length !== 1) stop(`${directory} must hold one .wasm file, not ${games.length}`);

const build = {
  version,
  date: new Date().toISOString().slice(0, 10),
  commit: execFileSync("git", ["rev-parse", "--short=7", "HEAD"], { encoding: "utf8" }).trim(),
  size: String(statSync(join(directory, games[0])).size),
};

const path = join(directory, "index.html");
let page = readFileSync(path, "utf8");
for (const [name, value] of Object.entries(build)) {
  const parts = page.split(`{{ ${name} }}`);
  if (parts.length !== 2) stop(`the page must hold "{{ ${name} }}" once, not ${parts.length - 1} times`);
  page = parts.join(value);
}
writeFileSync(path, page);
