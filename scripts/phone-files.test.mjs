import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { deflateRawSync } from "node:zlib";
import { isForAPhone, rounded } from "./pack-models.mjs";
import { format, sizeLimit } from "./size-budget.mjs";

const ASSETS = join(import.meta.dirname, "../crates/game/assets");
/** Files that are squeezed already: a package stores them as they are. */
const STORED = /\.(png|ogg)$/;

/** What each file of the game takes in the package of a phone, the largest first. */
function filesOfAPhone() {
  return readdirSync(ASSETS, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name))
    .map((path) => ({ path, name: path.slice(ASSETS.length + 1).replaceAll("\\", "/") }))
    .filter(({ name }) => name.split("/").every((_, at, parts) => isForAPhone(parts.slice(0, at + 1).join("/"))))
    .map(({ path, name }) => {
      const file = readFileSync(path);
      if (STORED.test(name)) return { name, bytes: file.length };
      return { name, bytes: deflateRawSync(name.endsWith(".glb") ? rounded(file) : file).length };
    })
    .sort((a, b) => b.bytes - a.bytes);
}

test("the files of the game leave room for its code in the package of a phone", () => {
  const files = filesOfAPhone();
  const all = files.reduce((sum, { bytes }) => sum + bytes, 0);
  const limit = sizeLimit("Phone, files of the game");
  const largest = files.slice(0, 10).map(({ name, bytes }) => `${name} ${format(bytes)}`);
  console.log(`The files of the game take ${format(all)} on a phone. The limit is ${format(limit)}.`);
  assert.ok(all > 0, "no files found");
  assert.ok(all <= limit, `${format(all)} is over ${format(limit)}. The largest files:\n${largest.join("\n")}`);
});
