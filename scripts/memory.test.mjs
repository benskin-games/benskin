import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { test } from "node:test";

import { androidGraphics, countedOnce, drmBytes, nvidiaBytes, psReading, ramIn, readerFor, statusBytes, windowsReading } from "./memory-readers.mjs";
import { change, computerLimit, growth, lately, line, phoneLimit, savedTier, settingsFolder, summary } from "./memory.mjs";

const MIB = 1_048_576;

function folder(t) {
  const path = mkdtempSync(join(tmpdir(), "benskin-memory-"));
  t.after(() => rmSync(path, { recursive: true, force: true, maxRetries: 5 }));
  return path;
}

test("the page has a limit for each quality and each phone", () => {
  assert.deepEqual(["low", "medium", "high"].map((tier) => computerLimit(tier)), [4_000, 6_000, 8_000]);
  assert.deepEqual([3_800, 5_600, 7_500, 11_500].map((ram) => phoneLimit(ram)), [800, 1_500, 1_500, 3_000]);
  assert.throws(() => computerLimit("low", "| Budget | Computer |\n| Memory | 4 GB |"), /no limit in MB/);
});

test("the quality is the one the player saved, or medium", (t) => {
  const env = { XDG_CONFIG_HOME: folder(t) };
  assert.equal(savedTier(env), "medium");
  mkdirSync(settingsFolder(env));
  writeFileSync(join(settingsFolder(env), "quality.txt"), " High\n");
  assert.equal(savedTier(env), "high");
});

test("memory of Linux and Android is in kibibytes", () => {
  assert.equal(statusBytes("VmHWM:\t 9 kB\nVmRSS:\t  250000 kB\n", "VmRSS"), 256_000_000);
  assert.equal(statusBytes("Name:\tbenskin\n", "VmRSS"), undefined);
  assert.equal(androidGraphics("         Native Heap:    50000      60000\n            Graphics:     2000       2000\n"), 2_048_000);
  assert.equal(androidGraphics("No process found"), null);
});

test("Linux says which RAM is files, and which is shared", () => {
  const status = "VmRSS:\t 300 kB\nRssAnon:\t 170 kB\nRssFile:\t 100 kB\nRssShmem:\t 30 kB\n";
  assert.deepEqual(ramIn(status), { ram: 307_200, files: 102_400, shared: 30_720 });
  assert.deepEqual(ramIn(""), { ram: 0, files: undefined, shared: undefined });
});

test("the pages of the NVIDIA driver count once, and Linux may not name them", () => {
  assert.deepEqual(countedOnce({ pid: 4, ram: 2_702, files: 900, shared: 405 }), { pid: 4, ram: 2_297, files: 900 });
  assert.deepEqual(countedOnce({ pid: 4, ram: 2_702, files: undefined, shared: undefined }), { pid: 4, ram: 2_702, files: undefined });
});

test("a client of the graphics card counts once, in its newest numbers", () => {
  const client = (id, more) => `drm-driver:\tamdgpu\ndrm-pdev:\t0000:03:00.0\ndrm-client-id:\t${id}\n${more}`;
  const files = [client(7, "drm-memory-vram:\t99 KiB\ndrm-resident-vram:\t2 MiB\n"), client(7, "drm-resident-vram:\t2 MiB\n"), client(8, "drm-memory-vram:\t1024 KiB\n"), "pos:\t0\n"];
  assert.equal(drmBytes(files), 3 * MIB);
  assert.equal(drmBytes(["pos:\t0\n"]), null);
});

test("nvidia-smi says the memory of the game and not of its neighbours", () => {
  const table = "# gpu         pid   type     fb   ccpm    command\n# Idx           #    C/G     MB     MB    name\n    0       1200     G     90      0    Xorg\n    0       4242   C+G   3000      0    benskin\n";
  assert.equal(nvidiaBytes(table, 4242), 3_000 * MIB);
  assert.equal(nvidiaBytes(table, 42), null);
});

test("the largest program of that name is the game", () => {
  const table = "  10   100 /opt/benskin\n  11  5000 /Applications/Benskin App/benskin\n  12 90000 /bin/benskin-helper\n";
  assert.deepEqual(psReading(table, "benskin"), { pid: 11, ram: 5_120_000, graphics: null });
  assert.equal(psReading(table, "demo"), undefined);
});

test("an answer of Windows may lack the graphics card, or the game", () => {
  assert.deepEqual(windowsReading("42 1000 2000"), { pid: 42, ram: 1_000, graphics: 2_000 });
  assert.deepEqual(windowsReading("42 1000 unknown"), { pid: 42, ram: 1_000, graphics: null });
  assert.equal(windowsReading("none"), undefined);
});

const at = (seconds, ram, more) => ({ seconds, ram, graphics: null, limit: 4_000, of: "low", ...more });

test("only what grows after loading is a leak", () => {
  const loads = Array.from({ length: 300 }, (_, second) => at(second, Math.min(second, 60) * 50));
  assert.ok(Math.abs(growth(loads)) < 0.001);
  const leaks = loads.map((sample) => ({ ...sample, ram: sample.ram + sample.seconds }));
  assert.ok(Math.abs(growth(leaks) - 60) < 0.001);
  assert.equal(growth(loads.slice(0, 100)), undefined);
});

test("a short ride says how far the memory moved, and that streets still load", () => {
  const ride = (seconds) => Array.from({ length: seconds }, (_, second) => at(second, 2_000 + second));
  assert.equal(change(ride(200)), "After the first minute, it was between 2,060 MB and 2,199 MB, +60 MB a minute. New streets load as you ride, so only 10 minutes or more show a leak.");
  assert.match(change(ride(700)), /\+60 MB a minute\.$/);
  assert.match(change(ride(100)), /3 minutes or more/);
});

test("a long game is judged by its last minutes, not by the town that loads at first", () => {
  const loads = Array.from({ length: 700 }, (_, second) => at(second, 2_000 + Math.min(second, 390)));
  assert.ok(growth(loads) > 20 && Math.abs(lately(loads)) < 0.001);
  assert.equal(change(loads), "After the first minute, it was between 2,060 MB and 2,390 MB. In the last 5 minutes: +0 MB a minute.");
  assert.equal(lately(loads.slice(0, 300)), growth(loads.slice(0, 300)));
});

test("a long game with few readings does not speak of its last minutes", () => {
  const sparse = Array.from({ length: 5 }, (_, reading) => at(reading * 200, 2_000 + reading * 200));
  assert.equal(change(sparse), "After the first minute, it was between 2,200 MB and 2,800 MB, +60 MB a minute.");
});

test("the line and the end say when the game goes over its limit", () => {
  assert.match(line(at(75, 1_000), 1_200), /1:15 +1,000 MB +\[#{5}-{15}\] 25% of 4,000 MB \(low\) +peak 1,200 MB$/);
  assert.match(line(at(0, 1, { graphics: 50, window: "1736x1205" }), 1), /graphics 50 MB +window 1736x1205$/);
  assert.match(line(at(0, 4_001, { graphics: 50 }), 4_001), /graphics 50 MB +OVER THE LIMIT$/);
  assert.match(summary([at(0, 100), at(1, 4_001), at(2, 100)]), /Peak: 4,001 MB.*\nOVER THE LIMIT in 1 of 3/);
  assert.match(summary([at(0, 100)]), /stayed under/);
});

/** A program that holds memory under a name of its own, as the game does. */
async function holder(t, megabytes) {
  const program = join(folder(t), `held${process.pid}${process.platform === "win32" ? ".exe" : ""}`);
  copyFileSync(process.execPath, program);
  const child = spawn(program, ["-e", `globalThis.held = Buffer.alloc(${megabytes * 1e6}, 1); console.log("ready"); setInterval(() => {}, 1e6)`]);
  const ended = new Promise((resolve) => child.once("exit", resolve));
  const stop = () => (child.kill(), ended);
  t.after(stop);
  await new Promise((resolve) => child.stdout.once("data", resolve));
  return { name: basename(program, ".exe"), pid: child.pid, stop };
}

test("this system says the memory of a program, and that it ended", { timeout: 60_000 }, async (t) => {
  const { name, pid, stop } = await holder(t, 300);
  const read = readerFor(process.platform, name);
  t.after(() => read.close?.());
  const now = await read();
  assert.equal(now.pid, pid);
  assert.ok(now.ram > 300e6 && now.ram < 600e6, `${now.ram} bytes`);
  await stop();
  assert.equal(await read(), undefined);
});

test("the command follows a program until it ends, and keeps the numbers", { timeout: 60_000 }, async (t) => {
  const { name, stop } = await holder(t, 100);
  const out = join(folder(t), "new", "memory.csv");
  const env = { ...process.env, APPDATA: folder(t) };
  const command = spawn(process.execPath, [join(import.meta.dirname, "memory.mjs"), "--program", name, "--every", "0.1", "--out", out], { env });
  t.after(() => command.kill());
  let said = "";
  command.stderr.on("data", (text) => (said += text));
  const ended = new Promise((resolve) => command.once("exit", resolve));
  await new Promise((resolve) => {
    command.stdout.on("data", (text) => {
      said += text;
      if (/MB\s+\[/.test(said)) resolve();
    });
    ended.then(resolve);
  });
  await stop();
  assert.equal(await ended, 0, said);
  assert.match(said, /Peak: \d+ MB/);
  assert.match(readFileSync(out, "utf8"), /^seconds,memory_mb,graphics_mb,limit_mb,window,ramTextures,.*\n0\.0,\d+\.\d,/);
});
