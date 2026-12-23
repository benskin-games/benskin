import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, test } from "node:test";

const script = join(import.meta.dirname, "bench-trend.mjs");
let folder;
let history;
beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "bench-trend-"));
  history = join(folder, "history.jsonl");
});
afterEach(() => rmSync(folder, { recursive: true }));

const ride = {
  commit: "1111111111111111",
  processor: "Test | One",
  frame_ms: { median: 40, p99: 55.5, worst: 90 },
  physics_ms: { median: 5, p99: 9, worst: 12 },
  triangles: { median: 900, p99: 1000, worst: 1100 },
  draw_calls: { median: 6, p99: 8, worst: 9 },
  memory_mb: 210,
};

function save(name, value) {
  const path = join(folder, name);
  writeFileSync(path, JSON.stringify(value));
  return path;
}

function night(...paths) {
  return execFileSync("node", [script, history, ...paths], { encoding: "utf8" });
}

const nights = () => readFileSync(history, "utf8").trim().split("\n").map((line) => JSON.parse(line));

test("the first night starts the history", () => {
  const size = save("size.json", { compressed: 11_200_000 });
  const physics = save("physics-1.json", { physics_ms: { p99: 1.25 } });
  const text = night(save("ride.json", ride), size, physics);
  assert.equal(nights().length, 1);
  assert.match(text, /\| 1111111 \| 40 \| 55\.5 \| 1\.25 \| 1100 \| 9 \| 210 \| 11\.2 \| Test \/ One \|/);
});

test("the next night comes first in the table and last in the file", () => {
  const size = save("size.json", { compressed: 1 });
  night(save("ride.json", ride), size);
  const text = night(save("ride.json", { ...ride, commit: "2222222222222222" }), size);
  assert.deepEqual(nights().map((night) => night.commit[0]), ["1", "2"]);
  assert.ok(text.indexOf("2222222") < text.indexOf("1111111"), text);
});

test("the best run without a picture gives the physics, never the ride that was drawn", () => {
  const size = save("size.json", { compressed: 1 });
  const runs = [2.5, 1.5, 3.5].map((p99) => save(`physics-${p99}.json`, { physics_ms: { p99 } }));
  night(save("ride.json", ride), size, ...runs);
  night(save("ride.json", ride), size, join(folder, "missing.json"));
  assert.deepEqual(nights().map((night) => night.physics_p99_ms), [1.5, null]);
});

test("a ride that failed leaves a gap, and the size is still kept", () => {
  night(join(folder, "missing.json"), save("size.json", { compressed: 11_200_000 }));
  assert.equal(nights()[0].frame_p99_ms, null);
  assert.equal(nights()[0].browser_mb, 11.2);
});

test("a number that was not measured is a gap, not a zero", () => {
  night(save("ride.json", { ...ride, memory_mb: "not measured" }), join(folder, "missing.json"));
  assert.equal(nights()[0].memory_mb, null);
  assert.equal(nights()[0].browser_mb, null);
});

test("keeps one year", () => {
  const old = JSON.stringify({ date: "2026-01-01T00:00:00Z", commit: "old" });
  writeFileSync(history, `${old}\n`.repeat(365));
  night(save("ride.json", ride), save("size.json", { compressed: 1 }));
  assert.equal(nights().length, 365);
  assert.equal(nights().at(-1).commit, ride.commit);
});

test("never replaces a history it cannot read", () => {
  writeFileSync(history, "{\n");
  const run = spawnSync("node", [script, history, save("r.json", ride), save("s.json", {})]);
  assert.equal(run.status, 2);
  assert.equal(readFileSync(history, "utf8"), "{\n");
});
