#!/usr/bin/env node
// Runs `just memory`: follows the memory of a game that runs, beside it, and compares it with its limit in
// docs/reference/budgets.md. It ends with the game, or with Ctrl+C, and keeps every number in a file.
// Usage: node scripts/memory.mjs [--phone] [--program demo] [--every 2] [--out file.csv]

import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

import { asker, growing, lines, PARTS, partsOf, windowOf } from "./memory-parts.mjs";
import { phoneRam, readerFor } from "./memory-readers.mjs";

const ROOT = join(import.meta.dirname, "..");
const PAGE = join(ROOT, "docs/reference/budgets.md");
const MB = 1_000_000;
/** The game loads in this time, so more memory is no leak yet. In seconds. */
const LOADING = 60;
/** Less than this says nothing about a leak. In seconds. */
const ENOUGH = 120;
/** Shorter than this, the streets that load on the way may look like a leak. In seconds. */
const SURE = 600;
/** After that, only this long before the end counts: a town that has loaded is no leak. In seconds. */
const LAST = 300;
/** What a phone is sold with in GB, and the least it then reports in MiB, as in crates/bench/src/budget.rs. */
const RAM_OF_PHONES = [[12, 9_216], [6, 4_800]];

/** The limit in MB of the first of `rows` that the page has for `platform`. */
function limitOf(rows, platform, page) {
  const cells = page.split("\n").map((line) => line.split("|").map((cell) => cell.trim()));
  const column = cells.find((row) => row[1] === "Budget")?.indexOf(platform);
  for (const name of rows) {
    const number = cells.find((row) => row[1] === name)?.[column]?.match(/^([\d,]+) MB\b/)?.[1];
    if (number) return Number(number.replaceAll(",", ""));
  }
  throw new Error(`docs/reference/budgets.md has no limit in MB for "${rows.at(-1)}"`);
}

/** On a computer, the quality decides. */
export const computerLimit = (tier, page = readFileSync(PAGE, "utf8")) => limitOf([`Memory on \`${tier}\``, "Memory"], "Computer", page);

/** On a phone, its RAM decides. */
export function phoneLimit(ramMib, page = readFileSync(PAGE, "utf8")) {
  const rows = RAM_OF_PHONES.filter(([, least]) => ramMib >= least).map(([soldAs]) => `Memory with ${soldAs} GB of RAM`);
  return limitOf([...rows, "Memory"], "Phone", page);
}

/** Where the game keeps its settings, as `settings_folder` in crates/game/src/adapters/text_store.rs. */
export function settingsFolder(env) {
  if (env.APPDATA) return join(env.APPDATA, "Benskin");
  if (env.XDG_CONFIG_HOME) return join(env.XDG_CONFIG_HOME, "benskin");
  return join(env.HOME ?? ".", ".config", "benskin");
}

/** The quality that the player picked. A computer starts on medium. */
export function savedTier(env) {
  try {
    const tier = readFileSync(join(settingsFolder(env), "quality.txt"), "utf8").trim().toLowerCase();
    return ["low", "medium", "high"].includes(tier) ? tier : "medium";
  } catch {
    return "medium";
  }
}

const mb = (number) => `${Math.round(number).toLocaleString("en-US")} MB`;

/** How many MB the memory grows in a minute: the straight line that fits best. */
function slope(samples) {
  const mean = (values) => values.reduce((sum, value) => sum + value) / values.length;
  const time = mean(samples.map(({ seconds }) => seconds));
  const ram = mean(samples.map((sample) => sample.ram));
  const shared = mean(samples.map((sample) => (sample.seconds - time) * (sample.ram - ram)));
  return (shared / mean(samples.map(({ seconds }) => (seconds - time) ** 2))) * 60;
}

/** The same once the game has loaded. Nothing when the game was followed for too short a time. */
export function growth(samples) {
  const later = samples.filter(({ seconds }) => seconds - samples[0].seconds >= LOADING);
  if (later.length < 3 || later.at(-1).seconds - later[0].seconds < ENOUGH) return undefined;
  return slope(later);
}

/** Whether the game was followed for so long that its last minutes say if it leaks. */
const isSure = (samples) => samples.at(-1).seconds - samples[0].seconds >= SURE;

/** The last minutes of a long game. Nothing for a short one, or when `--every` leaves too few of them. */
function lastOf(samples) {
  const last = samples.filter(({ seconds }) => samples.at(-1).seconds - seconds <= LAST);
  return isSure(samples) && last.length >= 3 ? last : undefined;
}

/** The growth in the last minutes of a long game, or in all of a short one. */
export function lately(samples) {
  const last = lastOf(samples);
  return last ? slope(last) : growth(samples);
}

/** How the memory changed after the first minute, in words. */
export function change(samples) {
  const each = lately(samples);
  if (each === undefined) return "To see whether memory grows, follow the game for 3 minutes or more.";
  const later = samples.filter(({ seconds }) => seconds - samples[0].seconds >= LOADING).map(({ ram }) => ram);
  const between = `After the first minute, it was between ${mb(Math.min(...later))} and ${mb(Math.max(...later))}`;
  const rate = `${each < 0 ? "-" : "+"}${mb(Math.abs(each))} a minute`;
  if (lastOf(samples)) return `${between}. In the last ${LAST / 60} minutes: ${rate}.`;
  return isSure(samples)
    ? `${between}, ${rate}.`
    : `${between}, ${rate}. New streets load as you ride, so only 10 minutes or more show a leak.`;
}

/** One line: the time, the memory, how full the limit is, the graphics card, and the size of the window. */
export function line({ seconds, ram, graphics, window, limit, of }, peak) {
  const clock = `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
  const filled = Math.min(20, Math.round((ram / limit) * 20));
  const bar = "#".repeat(filled) + "-".repeat(20 - filled);
  const over = ram > limit ? "  OVER THE LIMIT" : "";
  const card = graphics === null ? "" : `  graphics ${mb(graphics)}`;
  const size = window ? `  window ${window}` : "";
  return `${clock.padStart(6)}  ${mb(ram).padStart(9)}  [${bar}] ${Math.round((ram / limit) * 100)}% of ${mb(limit)} (${of})  peak ${mb(peak)}${card}${size}${over}`;
}

/** What the player reads at the end. */
export function summary(samples) {
  const highest = samples.reduce((most, sample) => (sample.ram > most.ram ? sample : most));
  const over = samples.filter(({ ram, limit }) => ram > limit).length;
  const cards = samples.map(({ graphics }) => graphics).filter((graphics) => graphics !== null);
  const { parts } = samples.findLast((sample) => sample.parts) ?? {};
  const grows = growing(samples, lately);
  return [
    `Peak: ${mb(highest.ram)}, with a limit of ${mb(highest.limit)} (${highest.of}).`,
    over > 0 ? `OVER THE LIMIT in ${over} of ${samples.length} samples.` : "It stayed under the limit.",
    cards.length > 0 ? `Graphics memory, which has no limit: peak ${mb(Math.max(...cards))}.` : "This system does not say how much graphics memory the game holds.",
    change(samples),
    ...(grows.length > 0 ? [`What grew: ${grows.join(", ")}.`] : []),
    ...(parts ? ["What it held at the end:", ...lines(parts).map((text) => `  ${text}`)] : ["The game did not say what takes the memory. This version may be too old."]),
  ].join("\n");
}

/** The name of the Android app, from the build that sets it. */
const androidApp = () => readFileSync(join(ROOT, "android/app/build.gradle"), "utf8").match(/applicationId '([\w.]+)'/)[1];

async function main() {
  const { values } = parseArgs({
    options: { phone: { type: "boolean" }, program: { type: "string" }, every: { type: "string" }, out: { type: "string" } },
  });
  // Asking a phone takes its time from the game.
  const every = Number(values.every ?? (values.phone ? 5 : 1));
  if (!(every > 0)) throw new Error("--every needs a number of seconds");
  const program = (values.program ?? (values.phone ? androidApp() : "benskin")).replace(/\.exe$/i, "");
  if (!/^[\w.-]+$/.test(program)) throw new Error("--program needs the name of a program, without its folder");
  const out = values.out ?? join(ROOT, "target/memory", `${new Date().toISOString().slice(0, 19).replaceAll(":", "-")}.csv`);

  const read = readerFor(values.phone ? "phone" : process.platform, program);
  const ram = values.phone ? await phoneRam() : undefined;
  const limitNow = () => {
    if (values.phone) return { limit: phoneLimit(ram), of: `phone with ${Math.round(ram).toLocaleString("en-US")} MiB of RAM` };
    // Read each time: the player may pick another quality meanwhile.
    const tier = savedTier(process.env);
    return { limit: computerLimit(tier), of: tier };
  };

  // On a phone, the settings folder belongs to the game alone.
  const game = values.phone ? undefined : asker(settingsFolder(process.env));
  const samples = [];
  const live = process.stdout.isTTY;
  let shown = 0;
  /** In a terminal, the same lines change. A narrow window would break them into more. */
  const show = (texts) => {
    if (!live) return console.log(texts.join("\n"));
    const width = (process.stdout.columns || 200) - 1;
    process.stdout.write(`${shown > 1 ? `\x1b[${shown - 1}A` : ""}\r\x1b[J${texts.map((text) => text.slice(0, width)).join("\n")}`);
    shown = texts.length;
  };
  const end = () => {
    read.close?.();
    game?.close();
    if (samples.length > 0) console.log(`${live ? "\n" : ""}\n${summary(samples)}\nEvery number: ${out}`);
    process.exit(0);
  };
  process.on("SIGINT", end);

  let peak = 0;
  let start;
  let pid;
  for (;;) {
    const asked = performance.now();
    const now = await read();
    if (samples.length > 0 && now?.pid !== pid) return end();
    if (now) {
      if (samples.length === 0) {
        ({ pid } = now);
        start = asked;
        mkdirSync(dirname(out), { recursive: true });
        writeFileSync(out, `seconds,memory_mb,graphics_mb,limit_mb,window,${PARTS.join(",")}\n`);
      }
      const graphics = now.graphics === null ? null : now.graphics / MB;
      const bytes = game?.ask();
      const parts = bytes && partsOf(bytes, now.ram / MB, now);
      const sample = { seconds: (asked - start) / 1_000, ram: now.ram / MB, graphics, parts, window: windowOf(bytes), ...limitNow() };
      samples.push(sample);
      peak = Math.max(peak, sample.ram);
      appendFileSync(out, `${sample.seconds.toFixed(1)},${sample.ram.toFixed(1)},${graphics?.toFixed(1) ?? ""},${sample.limit},${sample.window ?? ""},${PARTS.map((part) => parts?.[part]?.toFixed(1) ?? "").join(",")}\n`);
      show([line(sample, peak), ...(parts ? lines(parts).map((text) => `        ${text}`) : [])]);
    } else if (start === undefined) {
      console.log(`Waiting for ${program} to start. Ctrl+C stops.`);
      start = asked;
    }
    await sleep(Math.max(0, every * 1_000 - (performance.now() - asked)));
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    const missing = error.code === "ENOENT" && error.syscall?.startsWith("spawn");
    console.error(missing ? `${error.path} is not installed, or not in the PATH` : error.stderr?.trim() || error.message);
    process.exit(1);
  });
}
