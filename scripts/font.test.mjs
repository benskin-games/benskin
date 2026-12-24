import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { FILES, matches } from "./font.mjs";

const read = (path) => readFileSync(join(import.meta.dirname, "..", path), "utf8");

test("the game loads the fonts that the script puts there, and no other", () => {
  const loaded = [...read("crates/game/src/show/settings_page.rs").matchAll(/"fonts\/([^"]+)"/g)].map(([, name]) => name);
  const fonts = FILES.map(([name]) => name).filter((name) => name.endsWith(".ttf"));
  assert.deepEqual(loaded.sort(), fonts.sort());
});

test("the licence goes with the font", () => {
  assert.ok(FILES.some(([name]) => name === "OFL.txt"));
});

test("a changed file does not match its SHA-256", () => {
  const empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
  assert.ok(matches("", empty));
  assert.ok(!matches("changed", empty));
});

test("each recipe that builds the game for a player brings the font", () => {
  const recipes = read("justfile").split("\n");
  for (const name of ["play", "web", "android", "android-test", "android-release", "package"]) {
    const line = recipes.find((text) => new RegExp(`^${name}[ :]`).test(text));
    assert.match(line, /: font( |$)/, `${name} does not bring the font`);
  }
});
