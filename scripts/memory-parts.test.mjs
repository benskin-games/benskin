import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { asker, growing, lines, parse, partsOf, windowOf } from "./memory-parts.mjs";
import { growth } from "./memory.mjs";

const ANSWER = "asked 7\nram-textures 2000000\nram-models 3000000\nram-sounds 5000000\n";
const DRAWN = "graphics-textures 20000000\ngraphics-models 30000000\n";

test("only a whole answer counts", () => {
  assert.deepEqual(parse(`${ANSWER}end\n`), { asked: 7, bytes: { "ram-textures": 2e6, "ram-models": 3e6, "ram-sounds": 5e6 } });
  assert.equal(parse(ANSWER), undefined);
  assert.equal(parse(""), undefined);
});

test("what the game cannot count is the rest of its memory", () => {
  const { bytes } = parse(`${ANSWER}${DRAWN}graphics-used 90000000\ngraphics-reserved 100000000\nend\n`);
  assert.deepEqual(lines(partsOf(bytes, 1_010)), [
    "RAM: textures 2 MB, models 3 MB, sounds 5 MB, other 1,000 MB",
    "Graphics: textures 20 MB, models 30 MB, screen, shadows and other 40 MB, reserved but empty 10 MB",
  ]);
});

test("the system names two more parts of the rest", () => {
  const { bytes } = parse(`${ANSWER}end\n`);
  assert.deepEqual(lines(partsOf(bytes, 1_010, { files: 300e6, shared: 100e6 })), [
    "RAM: textures 2 MB, models 3 MB, sounds 5 MB, program and libraries 300 MB, shared with the graphics driver 100 MB, other 600 MB",
  ]);
});

test("the size of the window comes with the answer, and an older game leaves it out", () => {
  const { bytes } = parse(`${ANSWER}window-width 1736\nwindow-height 1205\nend\n`);
  assert.equal(windowOf(bytes), "1736x1205");
  assert.equal(windowOf(parse(`${ANSWER}end\n`).bytes), undefined);
  assert.equal(windowOf(undefined), undefined);
});

test("a driver that counts nothing leaves only textures and models, and no screen leaves neither", () => {
  assert.equal(lines(partsOf(parse(`${ANSWER}${DRAWN}end`).bytes, 20))[1], "Graphics: textures 20 MB, models 30 MB");
  assert.equal(lines(partsOf(parse(`${ANSWER}end`).bytes, 20)).length, 1);
});

test("the command takes no answer of an earlier start or of a game that ended", (t) => {
  const folder = mkdtempSync(join(tmpdir(), "benskin-parts-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  let clock = 1_000;
  const game = asker(folder, () => clock);
  const answer = (asked) => writeFileSync(join(folder, "memory-parts.txt"), `asked ${asked}\nram-sounds 1\nend\n`);
  assert.equal(game.ask(), undefined);
  assert.equal(readFileSync(join(folder, "memory-asked.txt"), "utf8"), "1000");
  answer(999);
  assert.equal(game.ask(), undefined);
  answer(1_000);
  assert.deepEqual(game.ask(), { "ram-sounds": 1 });
  // However long each reading takes.
  for (let ask = 1; ask < 10; ask += 1) {
    clock += 60_000;
    assert.ok(game.ask());
  }
  clock += 60_000;
  assert.equal(game.ask(), undefined);
  game.close();
  assert.ok(!existsSync(join(folder, "memory-asked.txt")) && !existsSync(join(folder, "memory-parts.txt")));
});

test("the end names what grew, the fastest first", () => {
  const samples = Array.from({ length: 300 }, (_, second) => ({
    seconds: second,
    parts: second === 0 ? undefined : { ramModels: second / 6, ramSounds: 17, graphicsTextures: second },
  }));
  assert.deepEqual(growing(samples, growth), ["textures (graphics) +60 MB a minute", "models (RAM) +10 MB a minute"]);
});
