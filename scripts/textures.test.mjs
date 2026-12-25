import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { commitOf, STREAMED } from "./originals.mjs";

const run = (script, ...args) =>
  spawnSync(process.execPath, [join(import.meta.dirname, script), ...args], { encoding: "utf8", env: { ...process.env, GITHUB_STEP_SUMMARY: "" } });

/** A folder with these files, each with its content, that goes away after the test. */
function folder(t, files) {
  const root = mkdtempSync(join(tmpdir(), "benskin-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const [name, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, name)), { recursive: true });
    writeFileSync(join(root, name), content);
  }
  return root;
}

test("the streamed models all come from one commit", () => {
  const sources = readFileSync(join(import.meta.dirname, "../crates/game/assets/models/SOURCES.txt"), "utf8");
  assert.match(commitOf(sources), /^[0-9a-f]{40}$/);
});

test("two commits for the streamed models are refused", () => {
  const sources = STREAMED.map((name, i) => `${name}.glb ${String(i).repeat(40)} CC-BY-4.0 0`).join("\n");
  assert.throws(() => commitOf(sources), /one commit/);
});

// The game finds a large texture by the name of the model file.
test("each streamed model is a model of the game", () => {
  for (const name of STREAMED) {
    assert.ok(existsSync(join(import.meta.dirname, `../crates/game/assets/models/${name}.glb`)), name);
  }
});

test("a build gets only its own formats, and nothing of an earlier build", (t) => {
  const root = folder(t, {
    "baked/manifest.toml": "", "baked/bc7/bike/64.ktx2": "a", "baked/etc2/bike/64.ktx2": "b", "out/bc7/gone/64.ktx2": "c",
  });
  assert.equal(run("add-textures.mjs", join(root, "baked"), join(root, "out"), "bc7").status, 0);
  assert.ok(existsSync(join(root, "out/manifest.toml")) && existsSync(join(root, "out/bc7/bike/64.ktx2")));
  assert.ok(!existsSync(join(root, "out/etc2")) && !existsSync(join(root, "out/bc7/gone")));
});

test("a build without baked textures works, and one that lacks a format fails", (t) => {
  const root = folder(t, { "baked/manifest.toml": "" });
  assert.equal(run("add-textures.mjs", join(root, "none"), join(root, "out"), "bc7").status, 0);
  assert.ok(!existsSync(join(root, "out")));
  assert.equal(run("add-textures.mjs", join(root, "baked"), join(root, "out"), "bc7").status, 1);
});
