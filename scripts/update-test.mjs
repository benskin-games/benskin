#!/usr/bin/env node
// Installs one version of the game, publishes the next one on a stand-in for GitHub, and checks
// that the ride goes on and that the second start runs the new version. For Windows and Linux.
// `just update-test` builds the two versions first: they look for releases at PORT.

import { execFileSync, spawn } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  createReadStream,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  readlinkSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const PORT = 47615;
const PACK = "BenskinGames.Benskin";
const REPOSITORY = "/benskin-games/benskin";
/** How long the first game must go on after its update is ready, and the second one after it starts. */
const RIDE_ON_MS = 15_000;
const PATIENCE_MS = 180_000;
/** Where Velopack keeps the updates of an AppImage, wherever the AppImage is. */
const LINUX_UPDATES = `/var/tmp/velopack/${PACK}`;
const isWindows = process.platform === "win32";

const [folder, oldVersion, newVersion] = process.argv.slice(2);
if (!newVersion) {
  console.error("Give the folder of the releases and two versions: update-test FOLDER 0.1.1 0.1.2");
  process.exit(2);
}

const say = (text) => console.log(`${new Date().toISOString().slice(11, 19)} ${text}`);

function check(holds, text) {
  if (!holds) throw new Error(`NOT TRUE: ${text}`);
  say(`ok: ${text}`);
}

async function waitFor(text, find) {
  say(`waiting: ${text}`);
  const end = Date.now() + PATIENCE_MS;
  while (Date.now() < end) {
    const found = find();
    if (found) return found;
    await sleep(500);
  }
  throw new Error(`it never came: ${text}`);
}

/** Answers as GitHub does for a list of pre-releases, the newest first. */
function publish(versions) {
  const releases = versions.map((version, index) => ({
    name: `Daily ${version}`,
    prerelease: true,
    published_at: new Date(Date.UTC(2026, 0, 10 - index)).toISOString(),
    assets: readdirSync(join(folder, version)).map((name) => ({
      name,
      browser_download_url: `http://127.0.0.1:${PORT}/download/${version}/${name}`,
    })),
  }));
  const files = new Map(
    releases.flatMap(({ assets }, index) =>
      assets.map(({ name }) => [`/download/${versions[index]}/${name}`, join(folder, versions[index], name)]),
    ),
  );
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://127.0.0.1");
    say(`the game asks for ${pathname}`);
    if (pathname === `/api/v3/repos${REPOSITORY}/releases`) {
      response.setHeader("Content-Type", "application/json");
      response.end(JSON.stringify(releases));
    } else if (files.has(pathname)) {
      const file = files.get(pathname);
      response.setHeader("Content-Length", statSync(file).size);
      createReadStream(file).pipe(response);
    } else {
      response.writeHead(404).end();
    }
  });
  return new Promise((done, refuse) => {
    server.once("error", refuse);
    server.listen(PORT, "127.0.0.1", () => done(server));
  });
}

/** Installs the version as a player does, and says how to start it and where updates arrive. */
function install(version, home) {
  if (isWindows) {
    const root = join(home, "Benskin");
    const setup = resolve(folder, version, `${PACK}-win-Setup.exe`);
    execFileSync(setup, ["--silent", "--installto", root], { stdio: "inherit" });
    return { start: join(root, "current", "benskin.exe"), packages: join(root, "packages") };
  }
  const start = join(home, "Benskin.AppImage");
  copyFileSync(join(folder, version, `${PACK}.AppImage`), start);
  chmodSync(start, 0o755);
  return { start, packages: join(LINUX_UPDATES, "packages") };
}

/** The version that Velopack wrote beside a program. */
function versionBeside(program) {
  const manifest = join(dirname(program), "sq.version");
  return existsSync(manifest) ? readFileSync(manifest, "utf8").match(/<version>(.*?)<\/version>/)?.[1] : undefined;
}

/** Every game that runs now: its process and its version. */
function games() {
  return (isWindows ? windowsPrograms() : linuxPrograms())
    .map(({ pid, program }) => ({ pid, version: versionBeside(program) }))
    .filter(({ version }) => version);
}

function windowsPrograms() {
  const query = "Get-CimInstance Win32_Process -Filter \"Name='benskin.exe'\" | ForEach-Object { \"$($_.ProcessId) $($_.ExecutablePath)\" }";
  const text = execFileSync("powershell", ["-NoProfile", "-Command", query], { encoding: "utf8" });
  return text.split(/\r?\n/).filter(Boolean).map((line) => {
    const [pid, ...program] = line.split(" ");
    return { pid: Number(pid), program: program.join(" ") };
  });
}

function linuxPrograms() {
  return readdirSync("/proc").filter((name) => /^\d+$/.test(name)).flatMap((pid) => {
    try {
      const program = readlinkSync(`/proc/${pid}/exe`);
      return program.endsWith("/usr/bin/benskin") ? [{ pid: Number(pid), program }] : [];
    } catch {
      // It ended meanwhile, or it belongs to somebody else.
      return [];
    }
  });
}

/** Settings of its own: the low tier, for a computer without a graphics chip. */
function chooseSettings(home) {
  const config = join(home, "config");
  const folder = join(config, isWindows ? "Benskin" : "benskin");
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "quality.txt"), "low");
  return { ...process.env, [isWindows ? "APPDATA" : "XDG_CONFIG_HOME"]: config };
}

function start(path, env) {
  const game = spawn(path, [], { stdio: "inherit", detached: true, env });
  game.on("error", (error) => say(`the game does not start: ${error.message}`));
  game.unref();
}

const isOnly = (running, pid, version) =>
  running.length === 1 && running[0].version === version && (!pid || running[0].pid === pid);

async function test(home) {
  const { start: program, packages } = install(oldVersion, home);
  const settings = chooseSettings(home);
  const ready = () => existsSync(packages) && readdirSync(packages).find((name) => name.includes(`-${newVersion}-`) && name.endsWith("-full.nupkg"));
  check(!ready(), `${newVersion} is not on this computer yet`);

  start(program, settings);
  const [first] = await waitFor("the first start", () => games().length > 0 && games());
  check(first.version === oldVersion, `the first start runs ${oldVersion}`);
  await waitFor(`the game downloads ${newVersion}`, ready);
  await sleep(RIDE_ON_MS);
  check(isOnly(games(), first.pid, oldVersion), "the update waits: the same game goes on");

  process.kill(first.pid);
  await waitFor("the game closes", () => games().length === 0);
  await sleep(RIDE_ON_MS / 3);
  check(games().length === 0, "the update does not open a game that the player closed");

  start(program, settings);
  const [second] = await waitFor(`the second start runs ${newVersion}`, () => {
    const running = games();
    return isOnly(running, undefined, newVersion) && running;
  });
  await sleep(RIDE_ON_MS);
  check(isOnly(games(), second.pid, newVersion), `${newVersion} goes on`);
}

if (!isWindows && existsSync(LINUX_UPDATES)) {
  console.error(`Benskin updates itself here already. To test, first remove ${LINUX_UPDATES}`);
  process.exit(2);
}
const home = mkdtempSync(join(tmpdir(), "benskin-update-"));
const server = await publish([newVersion, oldVersion]);
try {
  await test(home);
  say(`PASS: ${oldVersion} updates itself to ${newVersion}`);
} catch (error) {
  console.error(`FAIL: ${error.message}`);
  process.exitCode = 1;
} finally {
  for (const { pid } of games()) process.kill(pid);
  server.close();
  server.closeAllConnections();
  await sleep(2_000);
  if (!isWindows) rmSync(LINUX_UPDATES, { recursive: true, force: true });
  rmSync(home, { recursive: true, force: true, maxRetries: 5, retryDelay: 1_000 });
}
