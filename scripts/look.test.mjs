import assert from "node:assert/strict";
import { test } from "node:test";

import { SCENES, TIERS, errorsIn, page, plan, read } from "./look.mjs";

test("without options, every scene is taken on every level of a computer", () => {
  const all = plan(read([]), "/out");
  assert.equal(all.length, Object.keys(SCENES).length * TIERS.length);
  assert.equal(new Set(all.map((it) => it.file)).size, all.length);
});

test("one scene on one level gives one picture of the branch", () => {
  const [one, ...rest] = plan(read(["--only", "rain", "--tier", "low", "--branch", "304"]), "/out");
  assert.deepEqual(rest, []);
  assert.equal(one.file, "rain-low.png");
  assert.deepEqual(one.words.slice(-4), ["--picture", "/out/rain-low.png", "--branch", "304"]);
});

test("a wrong word is refused", () => {
  assert.throws(() => read(["--only", "moon"]), /There is no moon/);
  assert.throws(() => read(["--tier"]), /needs a value/);
  assert.throws(() => read(["--fast", "yes"]), /Unknown option/);
});

test("the page shows both versions of each picture", () => {
  const text = page("../old", ".", ["rain-low.png"]);
  assert.match(text, /src="\.\.\/old\/rain-low\.png"/);
  assert.match(text, /src="\.\/rain-low\.png"/);
});

test("a shader that does not compile is reported once", () => {
  const line = "\x1b[2m2026-12-30T12:05:35Z\x1b[0m \x1b[31mERROR\x1b[0m pipeline_cache: failed to process shader error:";
  const log = ["a WARN about nothing", line, "error: use of a reserved word `from`", line, "error: use of a reserved word `from`"].join("\n");
  assert.deepEqual(errorsIn(log), ["pipeline_cache: failed to process shader error: error: use of a reserved word `from`"]);
  assert.deepEqual(errorsIn("all is well"), []);
});
