import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

const PARTS = {
  "play.rs": "pub mod bike;\npub(crate) mod street;\n",
  "show.rs": "pub mod view;\n",
};

/** Runs the check on a game with these files. */
function check(t, files) {
  const root = mkdtempSync(join(tmpdir(), "benskin-parts-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const [path, text] of Object.entries({ ...PARTS, ...files })) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  const script = join(import.meta.dirname, "parts.mjs");
  return spawnSync(process.execPath, [script, root], { encoding: "utf8" });
}

test("show may use play, and play may not use show", (t) => {
  assert.equal(check(t, { "show/view.rs": "use crate::bike::Bike;\n" }).status, 0);
  const wrong = check(t, { "play/bike.rs": "use crate::view::Earth;\n" });
  assert.equal(wrong.status, 1);
  assert.match(wrong.stderr, /^play\/bike\.rs uses view, of show/);
});

test("a name counts in a list, in a path and in a folder", (t) => {
  const list = "use crate::{\n    street::{Pothole, Puddle},\n    view::Earth,\n};\n";
  assert.equal(check(t, { "play/bike.rs": list }).status, 1);
  assert.equal(check(t, { "play/bike.rs": "fn a() { crate::view::draw(); }\n" }).status, 1);
  assert.equal(check(t, { "play/bike/wheel.rs": "use crate::show::view;\n" }).status, 1);
});

test("a name inside another module does not count", (t) => {
  assert.equal(check(t, { "play/bike.rs": "use crate::{street::{view, Pothole}};\n" }).status, 0);
});

test("only the root picks the adapters", (t) => {
  const picks = "use crate::adapters::platform_store;\n";
  assert.equal(check(t, { "app.rs": picks }).status, 0);
  assert.equal(check(t, { "play/bike.rs": picks }).status, 1);
  assert.equal(check(t, { "show/view.rs": picks }).status, 1);
});

test("ports and adapters do not know the game", (t) => {
  assert.equal(check(t, { "adapters/file.rs": "use crate::ports::TextStore;\n" }).status, 0);
  assert.equal(check(t, { "adapters/file.rs": "use crate::bike::Bike;\n" }).status, 1);
  assert.equal(check(t, { "ports/text.rs": "use crate::savings::Savings;\n" }).status, 1);
});

test("comments and tests may name any part", (t) => {
  const text = "// crate::view draws it\n#[cfg(test)]\nmod tests {\n    use crate::view::Earth;\n}\n";
  assert.equal(check(t, { "play/bike.rs": text, "play/bike/tests/mod.rs": "use crate::view;\n" }).status, 0);
});
