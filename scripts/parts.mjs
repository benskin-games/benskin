// Fails when a file of the game uses a part that it may not know. `docs/reference/layout.md` names the
// parts: ports, adapters, play and show. Usage: parts.mjs [folder of the code]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join, relative, sep } from "node:path";

const root = process.argv[2] ?? "crates/game/src";
// What each part may never use. The files beside the folders join the parts, so they may use all.
const FORBIDDEN = {
  ports: ["adapters", "play", "show", "root"],
  adapters: ["play", "show", "root"],
  play: ["adapters", "show"],
  show: ["adapters"],
};
const PARTS = Object.keys(FORBIDDEN);

/** The part that holds each module. `lib.rs` passes on the names of all parts, as in `crate::bike`. */
const partOf = new Map(PARTS.map((part) => [part, part]));
for (const part of PARTS) {
  const file = join(root, `${part}.rs`);
  if (!existsSync(file)) continue;
  for (const [, name] of readFileSync(file, "utf8").matchAll(/^(?:pub(?:\([^)]*\))? )?mod (\w+);/gm)) partOf.set(name, part);
}

/** The code of a file, without its comments and its tests. */
function codeOf(text) {
  return text.replace(/\/\/.*$/gm, "").split(/#\[cfg\((?:all\()?test\b[^\]]*\]\s*mod \w+ \{/)[0];
}

/** The names right after `crate::`, also in a list such as `crate::{bike::Bike, view}`. */
function namesIn(code) {
  const names = [...code.matchAll(/\bcrate::(\w+)/g)].map(([, name]) => name);
  for (const { index, 0: start } of code.matchAll(/\bcrate::\{/g)) {
    let depth = 1;
    let list = "";
    for (let i = index + start.length; depth > 0 && i < code.length; i += 1) {
      if (code[i] === "{") depth += 1;
      if (depth === 1) list += code[i];
      if (code[i] === "}") depth -= 1;
    }
    names.push(...[...list.matchAll(/(?:^|,)\s*(\w+)/g)].map(([, name]) => name));
  }
  return new Set(names);
}

const files = readdirSync(root, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile() && entry.name.endsWith(".rs"))
  .map((entry) => relative(root, join(entry.parentPath, entry.name)).split(sep));
let checked = 0;
const problems = [];
for (const path of files) {
  const part = basename(path[0], ".rs");
  if (!PARTS.includes(part) || path.some((name) => basename(name, ".rs") === "tests")) continue;
  checked += 1;
  for (const name of namesIn(codeOf(readFileSync(join(root, ...path), "utf8")))) {
    const used = partOf.get(name) ?? "root";
    if (FORBIDDEN[part].includes(used)) problems.push(`${path.join("/")} uses ${name}, of ${used}. ${part} may not know ${used}.`);
  }
}
for (const problem of problems) console.error(problem);
if (problems.length > 0) process.exit(1);
console.log(`${checked} files of the parts use only what they may`);
