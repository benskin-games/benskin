import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import { checkOut, isOurs, keepDates, refOf, shareDependencies, split } from "./demo.mjs";

function folder(t) {
  const path = mkdtempSync(join(tmpdir(), "benskin-demo-"));
  t.after(() => rmSync(path, { recursive: true, force: true }));
  return path;
}

function write(root, path, text = "x") {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

test("the branch leaves the words of the game alone", () => {
  assert.deepEqual(split(["police", "corrupt"]), { words: ["police", "corrupt"] });
  const words = ["police", "corrupt", "--branch", "rain", "--hour", "20"];
  assert.deepEqual(split(words), { branch: "rain", words: ["police", "corrupt", "--hour", "20"] });
  assert.throws(() => split(["police", "--branch"]), /needs a branch/);
  assert.throws(() => split(["--branch", "--upload-pack=x"]), /needs a branch/);
});

test("a number is a pull request", () => {
  assert.equal(refOf("304"), "pull/304/head");
  assert.equal(refOf("#304"), "pull/304/head");
  assert.equal(refOf("rain-304"), "rain-304");
});

test("the copy gets the dependencies, and none of our crates", (t) => {
  const root = folder(t);
  const [from, to] = [join(root, "from"), join(root, "to")];
  for (const file of ["deps/libbevy-1.rlib", "deps/libbenskin_sim-1.rlib", "deps/benskin-2", ".fingerprint/bevy-1/lib", ".fingerprint/benskin-sim-1/lib", "build/wgpu-1/out/a"]) write(from, file);
  shareDependencies(from, to);
  for (const file of ["deps/libbevy-1.rlib", ".fingerprint/bevy-1/lib", "build/wgpu-1/out/a"]) assert.ok(existsSync(join(to, file)), file);
  for (const file of ["deps/libbenskin_sim-1.rlib", "deps/benskin-2", ".fingerprint/benskin-sim-1"]) assert.ok(!existsSync(join(to, file)), file);
  assert.ok(isOurs("libbenskin-1.rmeta") && !isOurs("libbevy_benskin-1.rlib"));
});

test("only a file that is the same gets the older date", (t) => {
  const root = folder(t);
  for (const [path, text] of [["from/a/same.rs", "1"], ["from/other.rs", "1"], ["to/a/same.rs", "1"], ["to/other.rs", "2"]]) write(root, path, text);
  keepDates(join(root, "from"), join(root, "to"));
  const date = (path) => statSync(join(root, path), { bigint: true }).mtimeNs;
  assert.equal(date("to/a/same.rs"), date("from/a/same.rs"));
  assert.notEqual(date("to/other.rs"), date("from/other.rs"));
});

test("branches take turns in one copy, and the work here stays as it is", (t) => {
  const [root, server] = [folder(t), folder(t)];
  const git = (at, ...options) => execFileSync("git", ["-C", at, "-c", "user.name=test", "-c", "user.email=test@example.org", ...options], { stdio: "pipe" });
  git(server, "init", "--quiet", "--initial-branch=main");
  for (const name of ["one", "two"]) {
    git(server, "checkout", "--quiet", "-B", name);
    write(server, "name.txt", name);
    git(server, "add", ".");
    git(server, "commit", "--quiet", "-m", name);
  }
  git(root, "clone", "--quiet", "--branch", "one", server, ".");
  write(root, "name.txt", "not saved");
  write(root, "Cargo.lock", "versions");
  const copy = join(root, "target/demo-branch");
  for (const name of ["two", "one"]) {
    assert.equal(checkOut(name, root, copy), copy);
    assert.equal(readFileSync(join(copy, "name.txt"), "utf8"), name);
  }
  assert.equal(readFileSync(join(copy, "Cargo.lock"), "utf8"), "versions");
  assert.equal(readFileSync(join(root, "name.txt"), "utf8"), "not saved");
  assert.throws(() => checkOut("three", root, copy), /no branch three/);
  // What someone changed in the copy is not lost.
  write(copy, "name.txt", "changed in the copy");
  assert.throws(() => checkOut("two", root, copy));
  assert.equal(readFileSync(join(copy, "name.txt"), "utf8"), "changed in the copy");
});
