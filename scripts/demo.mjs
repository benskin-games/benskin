#!/usr/bin/env node
// Runs `just demo`: brings the font and the large textures, builds the game with its demos, and starts it.
// With --branch, it does so for another branch or pull request, in a copy of the repository of its own:
// target/demo-branch. All branches take turns in that one copy, so each one only builds what differs
// from the last one. It has its own build folder, because two copies that share one use each
// other's crates without a word. The first time, that folder gets the finished dependencies of this copy.
// Usage: node scripts/demo.mjs <module> <unit> <options> [--branch <branch, or number of a pull request>]

import { execFileSync, spawnSync } from "node:child_process";
import { constants, copyFileSync, cpSync, existsSync, linkSync, mkdirSync, readFileSync, readdirSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(import.meta.dirname, "..");
const COPY = join(ROOT, "target/demo-branch");
/** What git leaves out and the game needs. */
const BROUGHT = ["crates/game/assets/fonts", "crates/game/assets/textures"];

/** Takes `--branch name` out of the words. The game reads the others. */
export function split(words) {
  const at = words.indexOf("--branch");
  if (at < 0) return { words };
  const branch = words[at + 1];
  if (!branch || branch.startsWith("-")) throw new Error("--branch needs a branch, or the number of a pull request");
  return { branch, words: words.toSpliced(at, 2) };
}

/** What to ask the server for: a number is a pull request. */
export const refOf = (branch) => (/^#?\d+$/.test(branch) ? `pull/${branch.replace("#", "")}/head` : branch);

/** Whether a file of a build folder belongs to a crate of this repository. Another copy never takes it. */
export const isOurs = (file) => /^(lib)?benskin/.test(basename(file));

const git = (folder, ...options) => execFileSync("git", ["-C", folder, ...options], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();

/** The newest commit of a branch: that of the server, or of this computer when the server has none. */
function commitOf(branch, root) {
  try {
    git(root, "fetch", "--quiet", "origin", refOf(branch));
    return git(root, "rev-parse", "FETCH_HEAD");
  } catch (refusal) {
    try {
      const commit = git(root, "rev-parse", "--verify", "--quiet", `${branch}^{commit}`);
      console.log(`The server did not give ${branch}, so this is the one on this computer.`);
      return commit;
    } catch {
      throw new Error(`There is no branch ${branch}: ${refusal.stderr ?? refusal.message}`);
    }
  }
}

/** Gives the new build folder every finished dependency. A link costs neither time nor room. */
export function shareDependencies(from, to) {
  if (!existsSync(join(from, "deps")) || existsSync(to)) return;
  mkdirSync(join(to, "deps"), { recursive: true });
  // Cargo writes into the files of these two, so they are copies. It keeps their dates, or it builds again.
  for (const part of ["build", ".fingerprint"]) {
    if (!existsSync(join(from, part))) continue;
    cpSync(join(from, part), join(to, part), { recursive: true, preserveTimestamps: true, filter: (file) => !isOurs(file) });
  }
  for (const file of readdirSync(join(from, "deps"), { withFileTypes: true })) {
    if (!file.isFile() || isOurs(file.name)) continue;
    // Cargo replaces these files and never writes into them.
    linkSync(join(from, "deps", file.name), join(to, "deps", file.name));
  }
}

/** Gives each file that is the same in both folders the same date. Cargo builds a crate again when a file
 * is newer than what it built, and a changed file keeps its new date. */
export function keepDates(from, to) {
  if (!existsSync(from) || !existsSync(to)) return;
  for (const entry of readdirSync(to, { recursive: true, withFileTypes: true })) {
    const file = join(entry.parentPath, entry.name);
    const same = join(from, relative(to, file));
    if (!entry.isFile() || !existsSync(same) || !readFileSync(file).equals(readFileSync(same))) continue;
    // Cargo compares every nanosecond, and Node.js cannot set them.
    execFileSync("cp", ["-p", same, file]);
  }
}

/** Puts the copy at this branch, and returns its folder. */
export function checkOut(branch, root = ROOT, copy = COPY) {
  const commit = commitOf(branch, root);
  if (existsSync(join(copy, ".git"))) {
    // Git refuses when it would lose changes that someone made there.
    git(copy, "checkout", "--quiet", "--detach", commit);
  } else {
    git(root, "worktree", "prune");
    git(root, "worktree", "add", "--quiet", "--detach", copy, commit);
    // Bevy builds on the crates of this folder: without this, half of it would build again.
    keepDates(join(root, "vendor"), join(copy, "vendor"));
  }
  console.log(`${branch} is in ${copy}: ${git(copy, "log", "-1", "--format=%h %s")}`);
  // The same versions of the dependencies as here, or the build would start from nothing.
  if (existsSync(join(root, "Cargo.lock"))) copyFileSync(join(root, "Cargo.lock"), join(copy, "Cargo.lock"));
  for (const folder of BROUGHT) {
    if (!existsSync(join(root, folder)) || existsSync(join(copy, folder))) continue;
    cpSync(join(root, folder), join(copy, folder), { recursive: true, mode: constants.COPYFILE_FICLONE });
  }
  shareDependencies(join(root, "target/play"), join(copy, "target/play"));
  return copy;
}

function main() {
  const { branch, words } = split(process.argv.slice(2));
  const folder = branch ? checkOut(branch) : ROOT;
  if (!existsSync(join(folder, "crates/game/src/bin/demo.rs"))) {
    throw new Error(`${branch} is older than \`just demo\`. Merge main into it first.`);
  }
  const env = { ...process.env };
  // A build folder for everything would mix the crates of the two copies.
  if (branch) env.CARGO_TARGET_DIR = join(folder, "target");
  const run = (command, ...options) => {
    const { status, error } = spawnSync(command, options, { cwd: ROOT, env, stdio: "inherit" });
    if (error) throw error;
    if (status !== 0) process.exit(status ?? 1);
  };
  // A list needs neither.
  if (words.length > 1) {
    for (const script of ["font", "large-textures"]) run("node", join(folder, `scripts/${script}.mjs`));
  }
  run("cargo", "run", "--manifest-path", join(folder, "Cargo.toml"), "--profile", "play", "-p", "benskin", "--features", "demo", "--bin", "demo", "--", ...words);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (error) {
    console.error(error.stderr || error.message);
    process.exit(1);
  }
}
