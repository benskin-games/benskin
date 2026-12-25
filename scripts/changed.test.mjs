import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, normalize } from "node:path";
import { test } from "node:test";
import { CHECKS, decide, involved, recipesOf } from "./changed.mjs";

const ROOT = join(import.meta.dirname, "..");
const read = (path) => readFileSync(join(ROOT, path), "utf8");
const running = (...paths) => Object.keys(CHECKS).filter((check) => decide(check, paths).runs);

test("each file starts only the checks that read it", () => {
  const cases = {
    "README.md": [],
    "docs/reference/map.md": [],
    "docs/reference/budgets.md": ["rust", "ride"],
    "site/index.html": [],
    "android/app/build.gradle": [],
    "scripts/memory.mjs": [],
    "scripts/bench-gate.mjs": ["ride"],
    "scripts/kept-build.sh": ["rust", "ride"],
    ".github/actions/rust-cache/action.yml": ["rust", "ride"],
    "scripts/test-part.mjs": ["rust"],
    "scripts/changed.mjs": ["rust", "ride", "update"],
    ".github/workflows/page.yml": [],
    ".github/workflows/check.yml": ["rust"],
    ".github/workflows/bench.yml": ["ride"],
    ".github/workflows/daily.yml": ["update"],
    "crates/game/tests/town.rs": ["rust"],
    "crates/game/src/show/mirror/tests.rs": ["rust"],
    "crates/game/src/show/mirror.rs": ["rust", "ride"],
    "crates/game/src/app.rs": ["rust", "ride", "update"],
    "crates/game/assets/models/bike.glb": ["rust", "ride"],
    "crates/streaming/README.md": ["rust"],
    "crates/sim/src/lib.rs": ["rust", "ride"],
    "crates/updater/src/lib.rs": ["rust", "update"],
    "data/tariffs.toml": ["rust", "ride"],
    "Cargo.toml": ["rust", "ride", "update"],
  };
  for (const [path, checks] of Object.entries(cases)) assert.deepEqual(running(path), checks, path);
});

test("a kind of file that no rule names starts the checks of the game", () => {
  assert.deepEqual(running(".cargo/config.toml"), ["rust", "ride"]);
});

test("one file that a check reads is enough", () => {
  assert.deepEqual(running("README.md", "docs/a.md", "crates/sim/src/lib.rs"), ["rust", "ride"]);
});

test("a run without any change still runs", () => {
  assert.deepEqual(running(), Object.keys(CHECKS));
});

test("the justfile counts only for the checks whose recipes changed", () => {
  const before = read("justfile");
  const after = (from, to) => {
    assert.ok(before.includes(from), from);
    const justfile = { before, after: before.replace(from, to) };
    return Object.keys(CHECKS).filter((check) => involved(check, ["justfile"], justfile).length > 0);
  };
  assert.deepEqual(after("node scripts/memory.mjs", "node scripts/memory.mjs --phone"), []);
  assert.deepEqual(after("# Play on this computer", "# Play here"), []);
  assert.deepEqual(after("cargo clippy", "cargo clippy --quiet"), ["rust"]);
  assert.deepEqual(after("cargo run --release -p benskin --features bench --bin bench", "cargo run"), ["ride"]);
  assert.deepEqual(after("node scripts/font.mjs", "node scripts/font.mjs --all"), ["update"]);
  assert.deepEqual(after("skills := ", "tools := "), ["rust", "ride", "update"]);
});

test("each recipe that a rule names exists", () => {
  const recipes = recipesOf(read("justfile"));
  for (const { recipes: names } of Object.values(CHECKS)) for (const name of names) assert.ok(recipes.has(name), name);
});

test("a file outside the crates that Rust includes starts the Rust checks", () => {
  const sources = execFileSync("git", ["ls-files", "crates/*.rs"], { cwd: ROOT, encoding: "utf8" });
  const found = new Set();
  for (const source of sources.split("\n").filter((path) => path && existsSync(join(ROOT, path)))) {
    for (const [, path] of read(source).matchAll(/include_(?:str|bytes)!\(\s*"([^"]+)"/g)) found.add(normalize(join(source, "..", path)));
  }
  assert.ok(found.has("data/tariffs.toml"));
  for (const path of found) assert.ok(running(path).includes("rust"), path);
});
