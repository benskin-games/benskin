import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const read = (path) => readFileSync(join(import.meta.dirname, "..", path), "utf8");

test("the page listens for the event that the game sends when it stops", () => {
  const [, sent] = read("crates/game/src/app.rs").match(/web_sys::Event::new\("([^"]+)"\)/) ?? [];
  assert.ok(sent, "the game sends no event");
  assert.ok(read("web/index.html").includes(`addEventListener("${sent}"`), `no listener for ${sent}`);
});
