#!/usr/bin/env node
// Puts the font of the interface in the assets of the game. It is not in git: `style/type.toml` of
// benskin-assets names the package and the SHA-256 that this script checks.
// Usage: node scripts/font.mjs

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const PACKAGE = "https://registry.npmjs.org/@expo-google-fonts/baloo-2/-/baloo-2-0.4.2.tgz";
const FOLDER = join(import.meta.dirname, "../crates/game/assets/fonts");

/** What the game ships: its name there, its place in the package and its SHA-256. The licence goes with the font. */
export const FILES = [
  ["Baloo2-Medium.ttf", "package/500Medium/Baloo2_500Medium.ttf", "308e67c7e366d4a2a8c05bf8cee6dae6aaa7586db69f53444ed5b142dc517c02"],
  ["Baloo2-Bold.ttf", "package/700Bold/Baloo2_700Bold.ttf", "e1bc2e47cfd8897297d0713cbc22e6656b7e5eadddfac6ca16f78c5618c3fe60"],
  ["OFL.txt", "package/LICENSE_FONT", "ad09b05dc8bc678c9daf7c4c5f7ef1f55e5726127f4330b2e98e40b9dffcb860"],
];

export const matches = (content, sha256) => createHash("sha256").update(content).digest("hex") === sha256;

async function main() {
  const isThere = ([name, , sha256]) => {
    const path = join(FOLDER, name);
    return existsSync(path) && matches(readFileSync(path), sha256);
  };
  if (FILES.every(isThere)) return;

  const answer = await fetch(PACKAGE);
  if (!answer.ok) throw new Error(`${PACKAGE} answers ${answer.status}`);
  const input = Buffer.from(await answer.arrayBuffer());
  // Nothing is written before every file is checked.
  const found = FILES.map(([name, path, sha256]) => {
    const content = execFileSync("tar", ["-xzOf", "-", path], { input, maxBuffer: 1e7 });
    if (!matches(content, sha256)) throw new Error(`${path} does not have its recorded SHA-256`);
    return [name, content];
  });
  mkdirSync(FOLDER, { recursive: true });
  for (const [name, content] of found) writeFileSync(join(FOLDER, name), content);
  console.log(`Put the font in ${FOLDER}`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
