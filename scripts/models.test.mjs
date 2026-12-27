import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

for (const kind of ["models", "materials", "sounds", "ground", "walls"]) {
  const folder = join(import.meta.dirname, "../crates/game/assets", kind);
  // The detailed buildings have a list of their own.
  const lists = readdirSync(folder).filter((name) => /^SOURCES(-[a-z]+)?\.txt$/.test(name));
  const sources = lists
    .flatMap((list) => readFileSync(join(folder, list), "utf8").split("\n"))
    .filter((line) => line.trim() && !line.startsWith("#"))
    .map((line) => line.trim().split(/\s+/));

  test(`every file of ${kind} has one line in its lists, and every line has a file`, () => {
    const files = readdirSync(folder).filter((name) => !lists.includes(name));
    assert.ok(files.length > 0);
    assert.deepEqual(sources.map(([name]) => name).sort(), files.sort());
  });

  for (const [name, commit, licence, sha256] of sources) {
    test(`${name} matches its recorded SHA-256`, () => {
      const found = createHash("sha256").update(readFileSync(join(folder, name))).digest("hex");
      assert.equal(found, sha256);
    });

    test(`${name} names its commit and its licence`, () => {
      assert.match(commit, /^[0-9a-f]{40}$/);
      assert.match(licence, /^(CC-BY-4\.0|CC0-1\.0)$/);
    });
  }
}
