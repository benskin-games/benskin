#!/usr/bin/env node
// Adds one night to the history of the bench, and shows the last nights as a table.

import { existsSync, readFileSync, writeFileSync } from "node:fs";

const KEPT = 365;
const SHOWN = 30;

const COLUMNS = [
  ["Night", (night) => night.date.slice(0, 10)],
  ["Commit", (night) => night.commit.slice(0, 7)],
  ["Frame, median (ms)", (night) => night.frame_median_ms],
  ["Frame, 99th percentile (ms)", (night) => night.frame_p99_ms],
  ["Physics, 99th percentile (ms)", (night) => night.physics_p99_ms],
  ["Triangles, most", (night) => night.triangles],
  ["Draw calls, most", (night) => night.draw_calls],
  ["Memory, peak (MB)", (night) => night.memory_mb],
  ["Browser, compressed (MB)", (night) => night.browser_mb],
  ["Processor", (night) => night.processor],
];

function fail(message) {
  console.error(message);
  process.exit(2);
}

function read(path) {
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    return fail(`Cannot read ${path}: ${error.message}`);
  }
}

function readHistory(path) {
  if (!existsSync(path)) return [];
  const lines = readFileSync(path, "utf8").split("\n").filter(Boolean);
  try {
    return lines.map((line) => JSON.parse(line));
  } catch (error) {
    return fail(`Cannot read ${path}: ${error.message}`);
  }
}

const number = (value) => (typeof value === "number" ? value : null);
const show = (value) => String(value ?? "-").replaceAll("|", "/");

const [historyPath, ridePath, sizePath, ...physicsPaths] = process.argv.slice(2);
if (!sizePath) {
  fail("Give the files: bench-trend history.jsonl ride.json size.json [physics.json ...]");
}
// A ride or a size that failed leaves a gap in the night, not a night without a trace.
const ride = existsSync(ridePath) ? read(ridePath) : {};
const size = existsSync(sizePath) ? read(sizePath) : {};
// The best of the runs without a picture, as in `bench-gate.mjs`.
const physics = physicsPaths
  .filter(existsSync)
  .map((path) => number(read(path).physics_ms?.p99))
  .filter((p99) => p99 !== null);

const history = readHistory(historyPath);
history.push({
  date: new Date().toISOString(),
  commit: ride.commit ?? process.env.GITHUB_SHA ?? "unknown",
  processor: ride.processor ?? null,
  frame_median_ms: number(ride.frame_ms?.median),
  frame_p99_ms: number(ride.frame_ms?.p99),
  physics_p99_ms: physics.length > 0 ? Math.min(...physics) : null,
  triangles: number(ride.triangles?.worst),
  draw_calls: number(ride.draw_calls?.worst),
  memory_mb: number(ride.memory_mb),
  browser_mb: number(size.compressed) && Math.round(size.compressed / 10_000) / 100,
});
const kept = history.slice(-KEPT);
writeFileSync(historyPath, kept.map((night) => `${JSON.stringify(night)}\n`).join(""));

console.log(
  [
    `### The last ${Math.min(kept.length, SHOWN)} nights, the newest first`,
    "",
    `| ${COLUMNS.map(([name]) => name).join(" | ")} |`,
    `|${COLUMNS.map(() => "---|").join("")}`,
    ...kept
      .slice(-SHOWN)
      .reverse()
      .map((night) => `| ${COLUMNS.map(([, value]) => show(value(night))).join(" | ")} |`),
    "",
    "The processor draws the picture here, and the machine can change from one night to the next.",
    "Compare the frame times of two nights only when the processor is the same.",
  ].join("\n"),
);
