import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";

const script = join(import.meta.dirname, "bench-compare.mjs");
let folder;
before(() => {
  folder = mkdtempSync(join(tmpdir(), "bench-compare-"));
});
after(() => rmSync(folder, { recursive: true }));

const run = {
  schema: 1,
  scene: "street",
  seed: 16,
  path: "abc",
  commit: "1111111111111111",
  build: "optimised",
  is_result: true,
  doubts: [],
  system: "linux x86_64",
  processor: "Test",
  graphics: { chip: "Test 9000", kind: "real", api: "Vulkan", driver: "1" },
  resolution: [1280, 720],
  quality_tier: "low",
  refresh_limit: "off",
  slowed_by_ms: 0,
  loading_s: 1,
  frame_ms: { median: 10, p99: 12, worst: 30 },
  over_limit_percent: 0.5,
  physics_ms: { median: 0.5, p99: 1, worst: 2 },
  triangles: { median: 900, p99: 1000, worst: 1000 },
  draw_calls: { median: 6, p99: 8, worst: 8 },
  memory_mb: 200,
  measured_s: 120.01,
  budgets: { frame_ms: 16.7, physics_ms: 3, triangles: 60000, draw_calls: 100, memory_mb: 400 },
};

function save(name, changes) {
  const path = join(folder, name);
  writeFileSync(path, JSON.stringify({ ...run, ...changes }));
  return path;
}

function compare(changes) {
  const paths = [save("a.json", {}), save("b.json", changes)];
  return execFileSync("node", [script, ...paths], { encoding: "utf8" });
}

const row = (text, name) => text.split("\n").find((line) => line.startsWith(`| ${name} |`));

test("shows how much a number moved, and by which share", () => {
  const text = compare({ frame_ms: { median: 10, p99: 15, worst: 30 } });
  assert.equal(
    row(text, "Frame, 99th percentile (ms)"),
    "| Frame, 99th percentile (ms) | 12 | 15 | +3 (+25%) | 16.7 |",
  );
});

test("takes the limit from the second report", () => {
  const text = compare({ budgets: { ...run.budgets, frame_ms: 20 } });
  assert.match(row(text, "Frame, 99th percentile (ms)"), /\| 20 \|$/);
});

test("never computes a difference with a number that was not measured", () => {
  const text = compare({ memory_mb: "not measured" });
  assert.equal(row(text, "Memory, peak (MB)"), "| Memory, peak (MB) | 200 | not measured | - | 400 |");
});

test("a group that was not measured gives no difference either", () => {
  const text = compare({ triangles: "not measured" });
  assert.equal(row(text, "Triangles, most"), "| Triangles, most | 1000 | not measured | - | 60000 |");
});

test("gives no share of zero", () => {
  const paths = [
    save("a.json", { over_limit_percent: 0 }),
    save("b.json", { over_limit_percent: 2 }),
  ];
  const text = execFileSync("node", [script, ...paths], { encoding: "utf8" });
  assert.match(row(text, "Frames over the limit (%)"), /\| \+2 \|/);
});

test("warns when the two runs do not compare", () => {
  const text = compare({ graphics: { ...run.graphics, chip: "Other" }, path: "def" });
  assert.match(text, /graphics chip.*Test 9000.*Other/);
  assert.match(text, /path.*abc.*def/);
});

test("warns when one run is much shorter", () => {
  assert.match(compare({ measured_s: 10.02 }), /WARNING.*seconds measured.*120.*10/);
});

test("warns when a budget changed between the two reports", () => {
  assert.match(compare({ budgets: { ...run.budgets, frame_ms: 20 } }), /WARNING.*budgets/);
});

test("two runs of the same setup raise no warning", () => {
  const text = compare({ commit: "2222222222222222", measured_s: 120.04 });
  assert.doesNotMatch(text, /WARNING/);
});

test("repeats that a run is not a result", () => {
  const text = compare({ is_result: false, doubts: ["the graphics chip is software"] });
  assert.match(text, /WARNING.*b\.json.*NOT A RESULT.*the graphics chip is software/);
});

test("refuses a file that is not a report", () => {
  const good = save("a.json", {});
  const bad = join(folder, "bad.json");
  for (const content of ["{", "{}", "null", '{"schema":2}']) {
    writeFileSync(bad, content);
    assert.equal(spawnSync("node", [script, good, bad]).status, 2, content);
  }
});

test("refuses anything but two files", () => {
  assert.equal(spawnSync("node", [script, save("a.json", {})]).status, 2);
});
