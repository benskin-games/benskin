import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

/** Runs the check on files of these lengths, with this list of files that may be long. */
function check(t, lengths, list = "") {
  const root = mkdtempSync(join(tmpdir(), "benskin-length-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeFileSync(join(root, "long.txt"), list);
  for (const [path, length] of Object.entries(lengths)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), "x\n".repeat(length));
  }
  const input = Object.keys(lengths).join("\n");
  const script = join(import.meta.dirname, "file-length.mjs");
  return spawnSync(process.execPath, [script, "long.txt"], { cwd: root, input, encoding: "utf8" });
}

test("a file of 400 lines passes and one of 401 does not", (t) => {
  assert.equal(check(t, { "a.rs": 400 }).status, 0);
  const long = check(t, { "a.rs": 400, "b.rs": 401 });
  assert.equal(long.status, 1);
  assert.match(long.stderr, /^b\.rs has 401 lines/);
});

test("only code of our own counts", (t) => {
  assert.equal(check(t, { "vendor/a.rs": 900, "docs/a.md": 900, "data/a.toml": 900 }).status, 0);
});

test("a file on the list may be long", (t) => {
  assert.equal(check(t, { "a.rs": 900 }, "# old files\na.rs\n").status, 0);
});

test("a file that was split leaves the list", (t) => {
  assert.equal(check(t, { "a.rs": 100 }, "a.rs\n").status, 1);
  assert.equal(check(t, { "b.rs": 100 }, "a.rs\n").status, 1);
});

test("a file of an open pull request may be on the list before it is long", (t) => {
  assert.equal(check(t, { "a.rs": 100 }, "a.rs #154\nb.rs #207\n").status, 0);
});
