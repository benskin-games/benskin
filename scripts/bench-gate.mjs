#!/usr/bin/env node
// Fails when a report of `just bench` is over a budget that its computer can judge.

import { readFileSync } from "node:fs";
import { basename } from "node:path";

const SCHEMA = 1;

// A picture drawn by the processor says nothing about a graphics chip, and slows everything that
// runs beside it. The counts of triangles and draw calls are the same on every chip, but each
// platform draws something else on its lowest tier.
const PLATFORMS = ["computer", "phone", "browser"];
const LIMITS = [
  ...PLATFORMS.map((platform) => ({ name: `Triangles, most, ${platform}`, budget: "triangles", platform, value: (run) => run.triangles.worst, judge: isLowest, isCount: true, required: true })),
  ...PLATFORMS.map((platform) => ({ name: `Draw calls, most, ${platform}`, budget: "draw_calls", platform, value: (run) => run.draw_calls.worst, judge: isLowest, isCount: true, required: true })),
  { name: "Physics, 99th percentile (ms)", budget: "physics_ms", value: (run) => run.physics_ms.p99, judge: isQuiet, required: true },
  { name: "Frame, 99th percentile (ms)", budget: "frame_ms", value: (run) => run.frame_ms.p99, judge: isResult },
  { name: "Memory, peak (MB)", budget: "memory_mb", value: (run) => run.memory_mb, judge: isResult },
];

function isResult(run) {
  return run.is_result;
}

function isLowest(run) {
  return run.quality_tier === "low";
}

/** Nothing was drawn, so the physics had the processor for itself. */
function isQuiet(run) {
  const drew = typeof run.graphics === "object";
  return run.is_result || (!drew && run.build === "optimised" && run.slowed_by_ms === 0);
}

function fail(message) {
  console.error(message);
  process.exit(2);
}

function read(path) {
  let run;
  try {
    run = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    fail(`Cannot read ${path}: ${error.message}`);
  }
  if (run?.schema !== SCHEMA || !run.budgets || !run.frame_ms) {
    fail(`${path} is not a report of \`just bench\` in form ${SCHEMA}.`);
  }
  return { ...run, file: basename(path) };
}

const paths = process.argv.slice(2);
if (paths.length === 0) fail("Give at least one report: bench-gate ride.json");
const runs = paths.map(read);

const rows = [];
let broken = false;
for (const { name, budget, platform, value, judge, isCount, required } of LIMITS) {
  const mine = runs.filter((run) => !platform || run.platform === platform);
  const limit = mine[0]?.budgets[budget] ?? "-";
  const judges = mine.filter((run) => judge(run) && typeof value(run) === "number");
  if (judges.length === 0) {
    // A limit that nothing checks must not look like a limit that holds.
    broken ||= Boolean(required);
    rows.push([name, "-", limit, required ? "**NOT CHECKED**" : "needs a real graphics chip", "-"]);
  }
  // Another program can only make a run slower, so the best time is the closest to the game. It changes
  // no count, so a limit must hold in every ride: alone, and in traffic.
  const sorted = judges.toSorted((left, right) => value(left) - value(right));
  for (const run of isCount ? sorted.slice(-1) : sorted.slice(0, 1)) {
    const holds = value(run) <= run.budgets[budget];
    broken ||= !holds;
    rows.push([name, value(run), run.budgets[budget], holds ? "holds" : "**OVER**", run.file]);
  }
}

console.log(
  [
    "### Budgets",
    "",
    "| Budget | Value | Limit | Verdict | Report |",
    "|---|---:|---:|---|---|",
    ...rows.map((row) => `| ${row.join(" | ")} |`),
  ].join("\n"),
);
if (broken) {
  console.error("A budget is broken or was not checked. See docs/reference/budgets.md.");
  process.exit(1);
}
