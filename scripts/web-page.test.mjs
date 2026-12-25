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

test("the page never shows through the picture of the game", async (t) => {
  const asked = [];
  const canvas = { getContext: (...all) => asked.push(all) };
  const context = { getContext: () => ({}) };
  globalThis.document = { getElementById: () => canvas, createElement: () => context };
  globalThis.window = {};
  globalThis.canRun = () => true;
  globalThis.fail = () => {};
  t.after(() => ["document", "window", "canRun", "fail"].forEach((name) => delete globalThis[name]));
  const { default: loader } = await import("../web/loader.mjs");
  loader();
  canvas.getContext("webgl2", { antialias: false });
  assert.deepEqual(asked, [["webgl2", { antialias: false, alpha: false }]]);
});
