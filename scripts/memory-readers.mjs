// Reads the memory of a running game from outside, on each system. Every reader returns
// `{ pid, ram, graphics }` in bytes, or nothing while the game does not run. `graphics` is null where
// the system does not say it. It is apart from `ram`, the number that has a limit. Linux and Android also
// give two parts of `ram`: `files` and `shared`. With the driver of NVIDIA, `shared` is a part of `files`.

import { execFile, spawn } from "node:child_process";
import { readFileSync, readdirSync, readlinkSync } from "node:fs";
import { basename } from "node:path";
import { createInterface } from "node:readline";
import { promisify } from "node:util";

const KIB = 1_024;
const run = promisify(execFile);
const largest = (programs) => programs.toSorted((a, b) => b.ram - a.ram)[0];

/** The number of a line such as `VmRSS:   100 kB`, in bytes. */
export function statusBytes(status, key) {
  const kibibytes = status.match(new RegExp(`^${key}:\\s+(\\d+) kB`, "m"))?.[1];
  return kibibytes === undefined ? undefined : Number(kibibytes) * KIB;
}

/** The RAM of a program in its file of `/proc`, with two parts: the program and its libraries, and what it
 * shares with the graphics driver. */
export function ramIn(status) {
  const [ram, files, shared] = ["VmRSS", "RssFile", "RssShmem"].map((key) => statusBytes(status, key));
  return { ram: ram ?? 0, files, shared };
}

/** The text of a file of `/proc`, or nothing when the program just ended or belongs to somebody else. */
function peek(path) {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return "";
  }
}

/** The name of the file that a program of Linux runs. The name in `comm` is no help: a program may change it, as Node does. */
function fileOf(pid) {
  try {
    // An update may have replaced the file meanwhile.
    return basename(readlinkSync(`/proc/${pid}/exe`).replace(/ \(deleted\)$/, ""));
  } catch {
    return undefined;
  }
}

/** The memory on the graphics card by the open files of a program, for the open drivers of Linux. One
 * client may be open in several files, and counts once. */
export function drmBytes(files) {
  const clients = new Map();
  for (const text of files) {
    const client = text.match(/^drm-client-id:\s*(\d+)/m)?.[1];
    if (!client) continue;
    const sizes = (kind) => [...text.matchAll(new RegExp(`^drm-${kind}-(?:vram|local)\\d*:\\s*(\\d+)\\s*(KiB|MiB)?`, "gm"))];
    const held = sizes("resident").length > 0 ? sizes("resident") : sizes("memory");
    if (held.length === 0) continue;
    const bytes = held.reduce((sum, [, size, unit]) => sum + size * (unit === "MiB" ? KIB * KIB : unit ? KIB : 1), 0);
    clients.set(`${text.match(/^drm-pdev:\s*(\S+)/m)?.[1]} ${client}`, bytes);
  }
  return clients.size > 0 ? [...clients.values()].reduce((sum, bytes) => sum + bytes) : null;
}

/** The memory of one program in the table of `nvidia-smi pmon -s m`, which counts in MiB. */
export function nvidiaBytes(table, pid) {
  const lines = table.split("\n").map((line) => line.trim().split(/\s+/));
  const sizes = lines.filter((words) => words[1] === String(pid) && /^\d+$/.test(words[3])).map((words) => Number(words[3]));
  return sizes.length > 0 ? sizes.reduce((sum, size) => sum + size) * KIB * KIB : null;
}

/** The RAM of a program on the driver of NVIDIA. Linux counts the pages of that driver twice: as files, and
 * as shared. `/proc/PID/smaps_rollup` counts them once, but takes 12 ms, too long for each second. */
export const countedOnce = ({ shared = 0, ...now }) => ({ ...now, ram: now.ram - shared });

function linux(program) {
  let nvidia = true;
  // The game that draws with that driver. `nvidia-smi` may miss it in one reading.
  let drawsWithNvidia;
  return async () => {
    const pids = readdirSync("/proc").filter((entry) => /^\d+$/.test(entry) && fileOf(entry) === program);
    const found = largest(pids.map((pid) => ({ pid: Number(pid), ...ramIn(peek(`/proc/${pid}/status`)) })));
    if (!found?.ram) return undefined;
    let files = [];
    try {
      files = readdirSync(`/proc/${found.pid}/fdinfo`).map((file) => peek(`/proc/${found.pid}/fdinfo/${file}`));
    } catch {
      // The program just ended.
    }
    let graphics = drmBytes(files);
    if (graphics === null && nvidia) {
      try {
        graphics = nvidiaBytes((await run("nvidia-smi", ["pmon", "-c", "1", "-s", "m"])).stdout, found.pid);
      } catch {
        nvidia = false;
      }
      if (graphics !== null) drawsWithNvidia = found.pid;
    }
    return { ...(found.pid === drawsWithNvidia ? countedOnce(found) : found), graphics };
  };
}

/** The largest program called `program` in the table of `ps -axo pid=,rss=,comm=`. */
export function psReading(table, program) {
  const rows = [...table.matchAll(/^\s*(\d+)\s+(\d+)\s+(.+)$/gm)].filter(([, , , path]) => basename(path.trim()) === program);
  const found = largest(rows.map(([, pid, kibibytes]) => ({ pid: Number(pid), ram: Number(kibibytes) * KIB })));
  return found && { ...found, graphics: null };
}

function mac(program) {
  return async () => psReading((await run("ps", ["-axo", "pid=,rss=,comm="], { maxBuffer: 1e8 })).stdout, program);
}

// Answers one line for each line it reads, and ends when this program does. Starting PowerShell for each
// answer would slow the game down. The class has the same name in every language of Windows, and the
// counters of `Get-Counter` do not.
export const POWERSHELL = `
$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
while ($null -ne ($name = [Console]::In.ReadLine())) {
  $game = Get-Process -Name $name | Sort-Object WorkingSet64 -Descending | Select-Object -First 1
  if (-not $game) { [Console]::Out.WriteLine('none'); continue }
  $own = "pid_$($game.Id)_*"
  $rows = @(Get-CimInstance -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory | Where-Object { $_.Name -like $own })
  $graphics = 'unknown'
  if ($rows.Count -gt 0) { $graphics = ($rows | Measure-Object -Property DedicatedUsage -Sum).Sum }
  [Console]::Out.WriteLine("$($game.Id) $($game.WorkingSet64) $graphics")
}`;

/** One answer of the PowerShell above. */
export function windowsReading(line) {
  const [, pid, ram, graphics] = line.trim().match(/^(\d+) (\d+) (\d+|unknown)$/) ?? [];
  if (!pid) return undefined;
  return { pid: Number(pid), ram: Number(ram), graphics: graphics === "unknown" ? null : Number(graphics) };
}

export function windows(program, shell = "powershell.exe", script = POWERSHELL) {
  const encoded = Buffer.from(script, "utf16le").toString("base64");
  const child = spawn(shell, ["-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], { stdio: ["pipe", "pipe", "ignore"] });
  let failure;
  child.on("error", (error) => (failure = error));
  // A write to a PowerShell that ended says so through the missing answer.
  child.stdin.on("error", () => {});
  const answers = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const read = async () => {
    child.stdin.write(`${program}\n`);
    const { value, done } = await answers.next();
    if (done) throw failure ?? new Error("PowerShell stopped, so nothing says the memory of the game");
    return windowsReading(value);
  };
  return Object.assign(read, { close: () => child.stdin.end() });
}

/** The line `Graphics:` in the summary of `dumpsys meminfo`. */
export function androidGraphics(report) {
  const kibibytes = report.match(/^\s*Graphics:\s+(\d+)/m)?.[1];
  return kibibytes === undefined ? null : Number(kibibytes) * KIB;
}

const adb = async (command) => (await run("adb", ["shell", command], { maxBuffer: 1e8 })).stdout;

function phone(app) {
  return async () => {
    // `pidof` fails while the game does not run.
    const pid = Number((await adb(`pidof -s ${app} || true`)).trim());
    if (!pid) return undefined;
    const now = ramIn(await adb(`cat /proc/${pid}/status || true`));
    if (!now.ram) return undefined;
    return { pid, ...now, graphics: androidGraphics(await adb(`dumpsys meminfo ${pid}`)) };
  };
}

/** The RAM that the phone reports, in MiB. */
export const phoneRam = async () => statusBytes(await adb("cat /proc/meminfo"), "MemTotal") / KIB / KIB;

/** The reader for `system`: "phone", or a name of `process.platform`. */
export function readerFor(system, program) {
  const reader = { phone, linux, darwin: mac, win32: windows }[system];
  if (!reader) throw new Error(`nothing here reads the memory of a program on ${system}`);
  return reader(program);
}
