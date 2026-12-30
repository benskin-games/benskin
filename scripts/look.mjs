#!/usr/bin/env node
// Runs `just look`: takes the same pictures of the game on every level of a computer, and lays those of two
// versions side by side in one page. docs/how-to/improve-the-picture.md says how to use it.
// Usage: node scripts/look.mjs [--branch <branch or pull request>] [--only market-night,rain] [--tier low,high]
//        [--against <folder>] [--out <folder>]

import { spawnSync } from "node:child_process";
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(import.meta.dirname, "..");
export const TIERS = ["low", "medium", "high"];

/** Each one shows other parts of the picture. The words are those of `just demo`. */
export const SCENES = {
  "market-noon": "weather sun --hour 12 --at market",
  "traders-shade": "weather dry --hour 9 --at traders",
  evening: "weather sun --hour 17.3 --at traders",
  "market-night": "weather dry --hour 20 --at market",
  "rain-night": "weather rain --hour 20 --at bar",
  rain: "weather rain --hour 14 --at start",
  villas: "weather dry --hour 15 --at estate",
  "earth-road": "weather dust --hour 11",
};

/** Reads the command line. */
export function read(words) {
  const options = { only: Object.keys(SCENES), tier: TIERS };
  for (let at = 0; at < words.length; at += 2) {
    const [name, value] = [words[at].replace(/^--/, ""), words[at + 1]];
    if (!["branch", "only", "tier", "against", "out"].includes(name)) throw new Error(`Unknown option ${words[at]}`);
    if (!value || value.startsWith("--")) throw new Error(`${words[at]} needs a value`);
    options[name] = ["only", "tier"].includes(name) ? value.split(",") : value;
  }
  const wrong = [...options.only.filter((it) => !(it in SCENES)), ...options.tier.filter((it) => !TIERS.includes(it))];
  if (wrong.length > 0) throw new Error(`There is no ${wrong.join(", ")}. Scenes: ${Object.keys(SCENES).join(", ")}. Tiers: ${TIERS.join(", ")}`);
  return options;
}

/** Every picture to take: its file, and the words for `just demo`. */
export function plan({ only, tier, branch }, out) {
  return only.flatMap((scene) =>
    tier.map((level) => {
      const file = `${scene}-${level}.png`;
      const words = [...SCENES[scene].split(" "), "--tier", level, "--busy", "--picture", join(out, file)];
      return { file, words: branch ? [...words, "--branch", branch] : words };
    }),
  );
}

/** A page with the old picture beside the new one. A file that one side lacks shows as a gap. */
export function page(before, after, names) {
  const cell = (folder, name) => `<td><a href="${encodeURI(`${folder}/${name}`)}"><img loading="lazy" src="${encodeURI(`${folder}/${name}`)}" alt="${name}"></a></td>`;
  const rows = names.map((name) => `<tr><th colspan="2">${name.replace(".png", "")}</th></tr>\n<tr>${cell(before, name)}${cell(after, name)}</tr>`);
  return `<!doctype html><meta charset="utf-8"><title>Before and after</title>
<style>body{background:#222;color:#eee;font:16px sans-serif}table{width:100%}td{width:50%}img{width:100%}</style>
<table><tr><th>Before</th><th>After</th></tr>
${rows.join("\n")}
</table>
`;
}

/** The errors in what the game wrote. A shader that does not compile leaves its effect out, and the picture looks fine. */
export function errorsIn(log) {
  const lines = log.replaceAll(/\x1b\[\d+m/g, "").split("\n");
  const found = lines.flatMap((line, at) => (/\bERROR\b/.test(line) ? [`${line.replace(/^.*?\bERROR\b\s*/, "")} ${lines[at + 1] ?? ""}`.trim()] : []));
  return [...new Set(found)];
}

function main() {
  const options = read(process.argv.slice(2));
  const out = resolve(options.out ?? join(ROOT, "target/look", options.branch?.replaceAll(/[^\w.-]/g, "-") ?? "here"));
  mkdirSync(out, { recursive: true });
  const [failed, errors] = [[], new Set()];
  for (const { file, words } of plan(options, out)) {
    const log = join(out, file.replace(".png", ".log"));
    console.log(`Taking ${file}. What the game writes is in ${log}`);
    const into = openSync(log, "w");
    const { status } = spawnSync("node", [join(ROOT, "scripts/demo.mjs"), ...words], { cwd: ROOT, stdio: ["inherit", into, into] });
    closeSync(into);
    for (const error of errorsIn(readFileSync(log, "utf8"))) errors.add(error);
    if (status !== 0 || !existsSync(join(out, file))) failed.push(file);
  }
  if (options.against) {
    const before = resolve(options.against);
    if (!existsSync(before)) throw new Error(`There is no folder ${before}`);
    const names = readdirSync(out).filter((it) => it.endsWith(".png")).sort();
    writeFileSync(join(out, "compare.html"), page(relative(out, before), ".", names));
    console.log(`Compare them in ${join(out, "compare.html")}`);
  }
  if (failed.length > 0) throw new Error(`No picture of ${failed.join(", ")}`);
  if (errors.size > 0) throw new Error(`The game reported errors, so an effect may be missing:\n${[...errors].join("\n")}`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
