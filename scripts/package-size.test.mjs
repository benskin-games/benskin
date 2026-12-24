import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { sizeLimit } from "./size-budget.mjs";

const MB = 1_000_000;

/** A folder with a file of each size. The files are holes: they take no room on the disk. */
function folder(t, sizes) {
  const root = mkdtempSync(join(tmpdir(), "benskin-size-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const [name, bytes] of Object.entries(sizes)) {
    writeFileSync(join(root, name), "");
    truncateSync(join(root, name), bytes);
  }
  return root;
}

const check = (...args) => spawnSync(process.execPath, [join(import.meta.dirname, "package-size.mjs"), ...args], { encoding: "utf8" }).status;

test("the page holds the limits that the maintainer set", () => {
  const rows = ["Computer, installer", "Phone, download", "Browser, first load", "Browser, in all"];
  assert.deepEqual(rows.map((row) => sizeLimit(row)), [8_000 * MB, 400 * MB, 50 * MB, 250 * MB]);
});

test("a row that is missing or has no unit is refused", () => {
  assert.throws(() => sizeLimit("Phone, download", "| Phone, download | 400 | a |"), /must start with/);
  assert.throws(() => sizeLimit("Phone, download", ""), /must start with/);
});

test("a phone package of the limit passes, and one byte more fails", (t) => {
  const root = folder(t, { "right.apk": 400 * MB, "over.apk": 400 * MB + 1 });
  assert.equal(check("phone", join(root, "right.apk")), 0);
  assert.equal(check("phone", join(root, "over.apk")), 1);
});

test("the largest file of a folder counts, and a computer may take more than a phone", (t) => {
  const root = folder(t, { "Setup.exe": 500 * MB, RELEASES: 10 });
  assert.equal(check("phone", root), 1);
  assert.equal(check("computer", root), 0);
});

test("nothing to measure is not a pass", (t) => {
  assert.equal(check("phone", folder(t, {})), 2);
  assert.equal(check("phone", "no-such-file"), 2);
  assert.equal(check("console", "file"), 2);
});
