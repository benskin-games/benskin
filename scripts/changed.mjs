// Says whether a check of CI has work to do: whether a file that it reads has changed. A file that no
// rule names counts as read, so a new kind of file runs too much and never too little.
// Usage: changed.mjs rust|ride|update [BASE]. BASE is a commit, by default the parent of HEAD.
import { execFileSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const budgets = /^docs\/reference\/budgets\.md$/;
const self = /^scripts\/changed\.mjs$/;
const cache = /^(\.github\/actions\/rust-cache\/|scripts\/kept-build\.sh$)/;
const texts = [/\.md$/, /^docs\//, /^LICENSE/, /^android\//, /^site\//, /^web\//, /^Trunk\.toml$/, /^scripts\//, /^\.github\//];

/** `reads` wins over `ignores`. `only` turns the default around: what no rule names is then not read. */
export const CHECKS = {
  rust: {
    reads: [budgets, self, cache, /^scripts\/test-part\.mjs$/, /^crates\/streaming\/README\.md$/, /^\.github\/workflows\/check\.yml$/],
    ignores: texts,
    recipes: ["rust", "test-part", "ride"],
  },
  // The bench draws the game. It holds no tests, no updater and no tool that bakes textures.
  ride: {
    reads: [budgets, self, cache, /^scripts\/bench-gate\.mjs$/, /^\.github\/workflows\/bench\.yml$/],
    ignores: [...texts, /^crates\/[^/]+\/tests\//, /^crates\/.*\/tests\.rs$/, /^crates\/(bake|updater)\//],
    recipes: ["bench-gate"],
  },
  update: {
    only: true,
    reads: [
      self,
      /^crates\/updater\//,
      /^crates\/game\/src\/(app|main)\.rs$/,
      /^Cargo\.toml$/,
      /^scripts\/(add-textures|font|package-size|size-budget|update-test)\.mjs$/,
      /^\.github\/workflows\/(daily|update-test)\.yml$/,
    ],
    recipes: ["setup-vpk", "update-test"],
  },
};

/** The text of each recipe of a justfile. What belongs to no recipe is under "". */
export function recipesOf(justfile) {
  const recipes = new Map([["", ""]]);
  let name = "";
  for (const line of justfile.split("\n")) {
    if (/^(#|\s*$)/.test(line)) continue;
    if (!/^\s/.test(line)) name = /^[\w-]+\s*:=/.test(line) ? "" : (line.match(/^@?([\w-]+).*:/)?.[1] ?? "");
    recipes.set(name, `${recipes.get(name) ?? ""}${line}\n`);
  }
  return recipes;
}

/** These recipes, with every recipe that they start. */
function withStarted(names, recipes) {
  const all = new Set(names);
  for (const name of all) {
    const [head = "", ...body] = (recipes.get(name) ?? "").split("\n");
    const started = [...body.join("\n").matchAll(/\bjust ([\w-]+)/g)].map(([, other]) => other);
    for (const other of [...head.replace(/^.*:/, "").split(/\s+/), ...started]) if (recipes.has(other)) all.add(other);
  }
  return all;
}

/** Whether the justfile changed for a check: in a recipe that it starts, or outside of all recipes. */
function justfileCounts(names, before, after) {
  const [old, now] = [recipesOf(before), recipesOf(after)];
  const used = new Set(["", ...withStarted(names, old), ...withStarted(names, now)]);
  return [...used].some((name) => old.get(name) !== now.get(name));
}

/** The changed files that a check reads. `justfile` holds its text before and after. */
export function involved(check, paths, justfile = { before: "", after: "" }) {
  const { reads, ignores = [], only = false, recipes } = CHECKS[check];
  return paths.filter((path) => {
    if (path === "justfile") return justfileCounts(recipes, justfile.before, justfile.after);
    if (reads.some((rule) => rule.test(path))) return true;
    return !only && !ignores.some((rule) => rule.test(path));
  });
}

const git = (...args) => execFileSync("git", args, { encoding: "utf8", maxBuffer: 1 << 28 });

/** One line for the log and the page of the run, and whether the check runs. */
export function decide(check, paths, justfile) {
  // Nothing changed when someone starts a green run again, and then they want it to run.
  if (paths.length === 0) return { runs: true, why: `${check}: runs, because no file differs` };
  const found = involved(check, paths, justfile);
  const names = found.slice(0, 5).map((path) => JSON.stringify(path));
  if (found.length > names.length) names.push(`${found.length - names.length} more`);
  if (found.length > 0) return { runs: true, why: `${check}: runs, because of ${names.join(", ")}` };
  return { runs: false, why: `${check}: skipped, because it reads none of the ${paths.length} changed files` };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [check, base = "HEAD^"] = process.argv.slice(2);
  if (!(check in CHECKS)) throw new Error(`Name one of these: ${Object.keys(CHECKS).join(", ")}`);
  // A renamed file counts under both of its names.
  const paths = git("diff", "--name-only", "--no-renames", "-z", base, "HEAD").split("\0").filter(Boolean);
  const justfile = paths.includes("justfile")
    ? { before: git("show", `${base}:justfile`), after: git("show", "HEAD:justfile") }
    : undefined;
  const { runs, why } = decide(check, paths, justfile);
  console.log(why);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${why}\n`);
  if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `runs=${runs}\n`);
}
