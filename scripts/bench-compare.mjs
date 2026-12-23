#!/usr/bin/env node
// Shows what changed between two JSON reports of `just bench`.

import { readFileSync } from "node:fs";
import { basename } from "node:path";

const SCHEMA = 1;

const ROWS = [
  ["Loading (s)", (run) => run.loading_s],
  ["Frame, median (ms)", (run) => run.frame_ms.median],
  ["Frame, 99th percentile (ms)", (run) => run.frame_ms.p99, "frame_ms"],
  ["Frame, worst (ms)", (run) => run.frame_ms.worst],
  ["Frames over the limit (%)", (run) => run.over_limit_percent],
  ["Physics, median (ms)", (run) => run.physics_ms.median],
  ["Physics, 99th percentile (ms)", (run) => run.physics_ms.p99, "physics_ms"],
  ["Triangles, most", (run) => run.triangles.worst, "triangles"],
  ["Draw calls, most", (run) => run.draw_calls.worst, "draw_calls"],
  ["Memory, peak (MB)", (run) => run.memory_mb, "memory_mb"],
];

// A difference in one of these can explain a difference in the numbers.
const SETUP = [
  ["scene", (run) => run.scene],
  ["path", (run) => run.path],
  ["build", (run) => run.build],
  ["system", (run) => run.system],
  ["processor", (run) => run.processor],
  ["graphics chip", (run) => run.graphics.chip],
  ["graphics API", (run) => run.graphics.api],
  ["graphics driver", (run) => run.graphics.driver],
  ["resolution", (run) => run.resolution],
  ["quality tier", (run) => run.quality_tier],
  ["refresh limit", (run) => run.refresh_limit],
  ["slowed down on purpose (ms)", (run) => run.slowed_by_ms],
  // Whole seconds: the last frame ends a little after the asked time.
  ["seconds measured", (run) => Math.round(run.measured_s)],
  ["budgets", (run) => run.budgets],
];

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
  return run;
}

function fail(message) {
  console.error(message);
  process.exit(2);
}

const isNumber = (value) => typeof value === "number";
const show = (value) => (isNumber(value) ? String(value) : "not measured");
const signed = (value) => `${value > 0 ? "+" : ""}${Number(value.toFixed(2))}`;

function difference(before, after) {
  if (!isNumber(before) || !isNumber(after)) return "-";
  const change = after - before;
  return before === 0 ? signed(change) : `${signed(change)} (${signed((change / before) * 100)}%)`;
}

const paths = process.argv.slice(2);
if (paths.length !== 2) fail("Give two reports: bench-compare before.json after.json");
const [before, after] = paths.map(read);

const warnings = [];
for (const [name, value] of SETUP) {
  const [left, right] = [before, after].map((run) => JSON.stringify(value(run)));
  if (left !== right) warnings.push(`the ${name} differs: ${left} and ${right}.`);
}
[before, after].forEach((run, index) => {
  if (!run.is_result) {
    warnings.push(`${basename(paths[index])} is NOT A RESULT: ${run.doubts.join("; ")}.`);
  }
});

console.log(
  [
    `Before: ${before.commit}`,
    `After:  ${after.commit}`,
    ...warnings.map((warning) => `WARNING: ${warning}`),
    "",
    "| Measure | Before | After | Difference | Limit |",
    "|---|---:|---:|---:|---:|",
    ...ROWS.map(([name, value, budget]) => {
      const [left, right] = [value(before), value(after)];
      const limit = budget ? after.budgets[budget] : "";
      return `| ${name} | ${show(left)} | ${show(right)} | ${difference(left, right)} | ${limit} |`;
    }),
  ].join("\n"),
);
