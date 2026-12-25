import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";

const script = join(import.meta.dirname, "bench-gate.mjs");
let folder;
before(() => {
  folder = mkdtempSync(join(tmpdir(), "bench-gate-"));
});
after(() => rmSync(folder, { recursive: true }));

const budgets = { frame_ms: 16.7, physics_ms: 3, triangles: 60000, draw_calls: 100, memory_mb: 400 };

/** As the `bench` workflow rides: the processor draws, so its times are over every limit. */
const drawn = {
  schema: 1,
  is_result: false,
  build: "optimised",
  slowed_by_ms: 0,
  platform: "phone",
  quality_tier: "low",
  graphics: { chip: "llvmpipe", kind: "software" },
  frame_ms: { median: 40, p99: 55, worst: 90 },
  physics_ms: { median: 5, p99: 10, worst: 12 },
  triangles: { median: 900, p99: 1000, worst: 60000 },
  draw_calls: { median: 6, p99: 8, worst: 100 },
  memory_mb: 485,
  budgets,
};
/** The rides of the other platforms, each under its own limits. */
const others = [
  { ...drawn, platform: "browser", triangles: { worst: 50000 }, budgets: { ...budgets, triangles: 50000 } },
  { ...drawn, platform: "computer", triangles: { worst: 200000 }, budgets: { ...budgets, triangles: 200000 } },
];
const quiet = {
  ...drawn,
  quality_tier: "none",
  graphics: "not measured",
  physics_ms: { median: 0.5, p99: 3, worst: 5 },
  triangles: "not measured",
  draw_calls: "not measured",
};
const real = {
  ...drawn,
  is_result: true,
  graphics: { chip: "Test 9000", kind: "real" },
  frame_ms: { median: 9, p99: 16.7, worst: 30 },
  physics_ms: { median: 0.5, p99: 3, worst: 5 },
  memory_mb: 400,
};

/** Judges these runs beside good ones of the other platforms. */
function gate(...runs) {
  return gateOnly(...runs, ...others);
}

function gateOnly(...runs) {
  const paths = runs.map((run, index) => join(folder, `${index}.json`));
  runs.forEach((run, index) => writeFileSync(paths[index], JSON.stringify(run)));
  const { status, stdout } = spawnSync("node", [script, ...paths], { encoding: "utf8" });
  return { status, row: (name) => stdout.split("\n").find((line) => line.startsWith(`| ${name}`)) };
}

test("limits that are just reached hold", () => {
  assert.equal(gate(drawn, quiet).status, 0);
  assert.equal(gate(real).status, 0);
});

test("one triangle or draw call too many fails, even without a graphics chip", () => {
  const triangles = gate({ ...drawn, triangles: { worst: 60001 } }, quiet);
  assert.equal(triangles.status, 1);
  assert.match(triangles.row("Triangles, most, phone"), /OVER/);
  assert.equal(gate({ ...drawn, draw_calls: { worst: 101 } }, quiet).status, 1);
});

test("a count must hold in the busiest ride, and not only in the best one", () => {
  const busy = { ...drawn, triangles: { worst: 60001 } };
  for (const runs of [[drawn, busy], [busy, drawn]]) {
    const { status, row } = gate(...runs, quiet);
    assert.equal(status, 1);
    assert.match(row("Triangles, most, phone"), /60001.*OVER/);
  }
});

test("each platform has its own limit, and none may be missing", () => {
  const [browser, computer] = others;
  const over = gateOnly(drawn, quiet, { ...browser, triangles: { worst: 50001 } }, computer);
  assert.equal(over.status, 1);
  assert.match(over.row("Triangles, most, browser"), /50001.*50000.*OVER/);
  assert.match(over.row("Triangles, most, computer"), /200000.*holds/);
  const missing = gateOnly(drawn, quiet, browser);
  assert.equal(missing.status, 1);
  assert.match(missing.row("Triangles, most, computer"), /NOT CHECKED/);
});

test("physics is judged where nothing is drawn", () => {
  const { status, row } = gate(drawn, { ...quiet, physics_ms: { p99: 3.1 } });
  assert.equal(status, 1);
  assert.match(row("Physics"), /3\.1.*OVER/);
});

test("frame time and memory say that they need a real chip", () => {
  const { row } = gate(drawn, quiet);
  assert.match(row("Frame"), /needs a real graphics chip/);
  assert.match(row("Memory"), /needs a real graphics chip/);
});

test("frame time and memory are judged on a real chip", () => {
  assert.equal(gate({ ...real, frame_ms: { p99: 16.8 } }).status, 1);
  assert.equal(gate({ ...real, memory_mb: 401 }).status, 1);
});

test("a limit that no report checks fails", () => {
  const { status, row } = gate(drawn);
  assert.equal(status, 1);
  assert.match(row("Physics"), /NOT CHECKED/);
  assert.equal(gate({ ...drawn, triangles: "not measured" }, quiet).status, 1);
  assert.equal(gate({ ...drawn, quality_tier: "high" }, quiet).status, 1);
});

test("the best of several runs counts, because a busy computer only adds time", () => {
  const slow = { ...quiet, physics_ms: { p99: 4 } };
  assert.equal(gate(drawn, slow, quiet, slow).status, 0);
  assert.equal(gate(drawn, slow, slow).status, 1);
});

test("a slowed or slow build does not judge physics", () => {
  assert.equal(gate(drawn, { ...quiet, slowed_by_ms: 5 }).status, 1);
  assert.equal(gate(drawn, { ...quiet, build: "not optimised" }).status, 1);
});

test("refuses a file that is not a report", () => {
  assert.equal(gateOnly({ schema: 2 }).status, 2);
});
