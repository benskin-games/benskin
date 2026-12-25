// Asks the running game what takes its memory, and says it in words. The game answers in
// crates/game/src/memory_parts.rs: the question and the answer are two small texts in its settings folder.

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const MB = 1_000_000;

/** Each part that `partsOf` gives, with its name for people. "Other" is what the game cannot count. */
const NAMES = {
  ramTextures: "textures",
  ramModels: "models",
  ramSounds: "sounds",
  ramOther: "other",
  graphicsTextures: "textures",
  graphicsModels: "models",
  graphicsOther: "screen, shadows and other",
  graphicsHoles: "reserved but empty",
};
export const PARTS = Object.keys(NAMES);

/** The answer of the game as `{ asked, bytes }`, or nothing when it is not whole. */
export function parse(text) {
  const lines = text.trim().split("\n").map((line) => line.trim().split(" "));
  if (lines.at(-1)[0] !== "end" || lines[0][0] !== "asked") return undefined;
  return { asked: Number(lines[0][1]), bytes: Object.fromEntries(lines.slice(1, -1).map(([name, bytes]) => [name, Number(bytes)])) };
}

/** Puts a question in `folder` each time, and gives the newest answer since the first one. */
export function asker(folder, now = Date.now) {
  const [asked, answer] = ["asked", "parts"].map((name) => join(folder, `memory-${name}.txt`));
  const first = now();
  return {
    ask() {
      mkdirSync(folder, { recursive: true });
      writeFileSync(asked, String(now()));
      let found;
      try {
        found = parse(readFileSync(answer, "utf8"));
      } catch {
        return undefined;
      }
      // An older one is from another start of this command. One that stays the same is from a game that ended.
      return found && found.asked >= first && now() - found.asked < 10_000 ? found.bytes : undefined;
    },
    close() {
      for (const file of [asked, answer]) rmSync(file, { force: true });
    },
  };
}

/** The MB of each part, of a game that takes `ram` MB. A part that nobody can count is missing. */
export function partsOf(bytes, ram) {
  const mb = (name) => (bytes[name] ?? 0) / MB;
  const parts = { ramTextures: mb("ram-textures"), ramModels: mb("ram-models"), ramSounds: mb("ram-sounds") };
  parts.ramOther = Math.max(0, ram - parts.ramTextures - parts.ramModels - parts.ramSounds);
  if (bytes["graphics-textures"] === undefined) return parts;
  Object.assign(parts, { graphicsTextures: mb("graphics-textures"), graphicsModels: mb("graphics-models") });
  if (bytes["graphics-used"] === undefined) return parts;
  parts.graphicsOther = Math.max(0, mb("graphics-used") - parts.graphicsTextures - parts.graphicsModels);
  parts.graphicsHoles = mb("graphics-reserved") - mb("graphics-used");
  return parts;
}

const mb = (number) => `${Math.round(number).toLocaleString("en-US")} MB`;

/** One line for the RAM and one for the graphics chip. */
export function lines(parts) {
  const words = (kind) => PARTS.filter((part) => part.startsWith(kind) && parts[part] !== undefined).map((part) => `${NAMES[part]} ${mb(parts[part])}`);
  const graphics = words("graphics");
  return [`RAM: ${words("ram").join(", ")}`, ...(graphics.length > 0 ? [`Graphics: ${graphics.join(", ")}`] : [])];
}

/** The parts that grow by 1 MB a minute or more, the fastest first. `growth` takes samples with `ram`. */
export function growing(samples, growth) {
  const counted = samples.filter(({ parts }) => parts);
  return PARTS.map((part) => {
    // The clock of the first sample stays, so that the time to load is the same for each part.
    const own = counted.filter(({ parts }) => parts[part] !== undefined).map(({ seconds, parts }) => ({ seconds, ram: parts[part] }));
    return { part, each: own.length > 0 ? growth(own) : undefined };
  })
    .filter(({ each }) => each >= 1)
    .toSorted((a, b) => b.each - a.each)
    .map(({ part, each }) => `${NAMES[part]} (${part.startsWith("ram") ? "RAM" : "graphics"}) +${mb(each)} a minute`);
}
