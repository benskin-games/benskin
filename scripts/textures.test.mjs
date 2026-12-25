import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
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

test("the browser size counts the 64 px textures as first load, and the bigger ones apart", (t) => {
  const root = folder(t, {
    "game.wasm": "game", "assets/textures/bc7/bike/64.ktx2": "small", "assets/textures/bc7/bike/1024.ktx2": "x".repeat(5000),
  });
  const { status, stdout } = run("web-size.mjs", root);
  assert.equal(status, 0);
  assert.match(stdout, /bike\/64\.ktx2/);
  assert.doesNotMatch(stdout, /bike\/1024\.ktx2/);
  assert.match(stdout, /Loaded later.*1 textures, 5\.0 KB raw/);
});

test("the browser build fails over the limit for the first load, and over the limit in all", (t) => {
  // Random bytes: they do not compress.
  const noise = (megabytes) => randomBytes(megabytes * 1_000_000);
  const heavyStart = run("web-size.mjs", folder(t, { "game.wasm": noise(51) }));
  assert.equal(heavyStart.status, 1);
  assert.match(heavyStart.stderr, /first load.*over the limit of 50\.0 MB/);
  const texture = noise(126);
  // Two textures in one format, and the first of them again in the other one, which adds nothing.
  const heavyRide = run("web-size.mjs", folder(t, {
    "assets/textures/bc7/a/1024.ktx2": texture, "assets/textures/bc7/b/1024.ktx2": texture, "assets/textures/etc2/a/1024.ktx2": texture,
  }));
  assert.equal(heavyRide.status, 1);
  assert.match(heavyRide.stderr, /in all is 252\.\d MB, over the limit of 250\.0 MB/);
  assert.doesNotMatch(heavyRide.stderr, /first load/);
});

test("someone who walks loads when they first appear, and the goat with the street", (t) => {
  const { status, stdout } = run("web-size.mjs", folder(t, {
    "assets/models/bike.glb": "bike", "assets/models/goat.glb": "goat", "assets/models/zebu.glb": "zebu", "assets/models/zebu-brown-small.png": "coat",
  }));
  assert.equal(status, 0);
  assert.match(stdout, /models\/bike\.glb/);
  assert.match(stdout, /models\/goat\.glb/);
  assert.doesNotMatch(stdout, /models\/zebu/);
  assert.match(stdout, /someone first appears: 2 files/);
});

test("a tune of the radio loads when a bar is close, and counts in all", (t) => {
  const { status, stdout } = run("web-size.mjs", folder(t, {
    "assets/sounds/horn-short.ogg": "horn", "assets/sounds/radio-makossa.ogg": randomBytes(5000),
  }));
  assert.equal(status, 0);
  assert.match(stdout, /sounds\/horn-short\.ogg/);
  assert.doesNotMatch(stdout, /radio-makossa/);
  assert.match(stdout, /when a bar is close: 1 tunes, 5\.0 KB/);
  assert.match(stdout, /In all[^\n]*5\.\d KB/);
});

test("a model of the town loads at the start only when it stands near it", (t) => {
  const { status, stdout } = run("web-size.mjs", folder(t, {
    "assets/models/building-shop.glb": "near", "assets/models/building-water-tower.glb": randomBytes(5000), "assets/models/building-new.glb": "unknown",
  }));
  assert.equal(status, 0);
  assert.match(stdout, /models\/building-shop\.glb/);
  assert.match(stdout, /models\/building-new\.glb/);
  assert.doesNotMatch(stdout, /building-water-tower/);
  assert.match(stdout, /comes near: 1 models of the town, 5\.0 KB/);
  assert.match(stdout, /In all[^\n]*5\.\d KB/);
});
