import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { commandsFor, share, unitsOf } from "./test-part.mjs";

const target = (name, ...kind) => ({ name, kind });
const METADATA = {
  packages: [
    { targets: [target("game", "lib"), target("game", "bin"), target("edge", "test"), target("run", "test")] },
    { targets: [target("sim", "lib"), target("run", "test"), target("crossing", "example"), target("new", "test")] },
  ],
};

test("Cargo names each file of tests, once", () => {
  assert.deepEqual(unitsOf(METADATA), ["--lib", "--bins --examples", "--doc", "--test edge", "--test new", "--test run"]);
});

test("each unit is in exactly one part, for any number of parts", () => {
  const units = unitsOf(METADATA);
  for (let count = 1; count <= 10; count++) {
    const parts = share(units, count);
    assert.equal(parts.length, count);
    assert.deepEqual(parts.flat().sort(), units.toSorted(), `${count} parts`);
  }
});

test("the slowest units do not share a part", () => {
  const parts = share(["--lib", "--test edge", "--test settings_page", "--test new"], 4);
  assert.ok(parts.every((units) => units.length === 1));
});

test("the docs have a run of their own", () => {
  assert.deepEqual(commandsFor(["--doc"]), [["test", "--workspace", "--all-features", "--doc"]]);
  assert.deepEqual(commandsFor(["--lib", "--doc", "--test edge"]), [
    ["test", "--workspace", "--all-features", "--lib", "--test", "edge"],
    ["test", "--workspace", "--all-features", "--doc"],
  ]);
  assert.deepEqual(commandsFor([]), []);
});

test("the workflow starts every part, and `check` waits for all of them", () => {
  const workflow = readFileSync(join(import.meta.dirname, "../.github/workflows/check.yml"), "utf8");
  const parts = JSON.parse(workflow.match(/part: (\[.*\])/)[1]);
  const [, count] = workflow.match(/just test-part \$\{\{ matrix\.part \}\} (\d+)/);
  assert.deepEqual(parts, Array.from({ length: Number(count) }, (_, index) => index + 1));
  assert.match(workflow, /name: check\n {4}needs: \[quick, check\]/);
});
