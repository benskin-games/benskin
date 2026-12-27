// Runs one part of the Rust tests, so that several computers can share them.
// Usage: test-part.mjs PART OF, such as test-part.mjs 1 4. Every part together runs what `just test-rust` runs:
// the list of tests comes from Cargo, so a new file of tests is in a part without a change here.
import { execFileSync, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

/** The first part also checks the format and the lints, and rides: this many seconds. */
const FIRST = 75;
/** Seconds of what is slow, with the time to link it, measured on GitHub on 2026-12-27. A wrong number only makes the parts less even. */
const SLOW = {
  "--lib": 1900,
  "--test settings_page": 540,
  "--test ride_past": 210,
  "--test solid_vehicles": 170,
  "--test street_people": 130,
  "--test bike_motion": 115,
  "--test riders": 110,
  "--test cars": 105,
  "--test power": 105,
  "--test counter": 100,
  "--test games": 95,
  "--test officers": 90,
  "--test walking": 85,
  "--test other_riders": 85,
  "--test ground": 75,
  "--test bike_joined": 75,
  "--test edge": 75,
  "--test water": 70,
  "--test passengers": 70,
  "--test town": 70,
  "--test bike_model": 65,
  "--test seeds": 65,
  "--test parts": 60,
  "--test bevy": 60,
  "--test broken_bike": 60,
};
/** Seconds of any other file of tests, with the time to link it. */
const OTHER = 30;

/** What `cargo test` runs, as its own options: all libraries, all programs, each file of tests, the examples in the docs. */
export function unitsOf(metadata) {
  const tests = metadata.packages.flatMap(({ targets }) => targets.filter(({ kind }) => kind.includes("test")).map(({ name }) => name));
  // Two crates may use the same name, and Cargo then runs both.
  return ["--lib", "--bins --examples", "--doc", ...[...new Set(tests)].sort().map((name) => `--test ${name}`)];
}

/** Shares the units out, the slowest first, each to the part that has the least to do. */
export function share(units, count) {
  const seconds = (unit) => SLOW[unit] ?? OTHER;
  const parts = Array.from({ length: count }, (_, index) => ({ seconds: index === 0 ? FIRST : 0, units: [] }));
  for (const unit of units.toSorted((a, b) => seconds(b) - seconds(a))) {
    const least = parts.reduce((best, part) => (part.seconds < best.seconds ? part : best));
    least.units.push(unit);
    least.seconds += seconds(unit);
  }
  return parts.map((part) => part.units);
}

/** The runs of Cargo for these units. It refuses to test the docs together with anything else. */
export function commandsFor(units) {
  const together = units.filter((unit) => unit !== "--doc").flatMap((unit) => unit.split(" "));
  const all = ["test", "--workspace", "--all-features"];
  return [...(together.length > 0 ? [[...all, ...together]] : []), ...(units.includes("--doc") ? [[...all, "--doc"]] : [])];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [part, count] = process.argv.slice(2).map(Number);
  if (!(Number.isInteger(part) && Number.isInteger(count) && part >= 1 && part <= count)) throw new Error("Usage: test-part.mjs PART OF");
  const text = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], { encoding: "utf8", maxBuffer: 1 << 28 });
  for (const command of commandsFor(share(unitsOf(JSON.parse(text)), count)[part - 1])) {
    console.log(`cargo ${command.join(" ")}`);
    const { status } = spawnSync("cargo", command, { stdio: "inherit" });
    if (status !== 0) process.exit(status ?? 1);
  }
}
