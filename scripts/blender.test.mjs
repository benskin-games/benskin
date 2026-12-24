// The refusals of `blender.sh`, with sites on this computer. The `daily` workflow runs a real download.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const script = fileURLToPath(new URL("blender.sh", import.meta.url));

function run(wanted, prepare = () => []) {
  const place = mkdtempSync(join(tmpdir(), "blender-"));
  writeFileSync(join(place, "mise.toml"), `[tools]\nblender = "${wanted}"\n`);
  const sites = prepare(place).map((site) => pathToFileURL(site).href);
  const folder = join(place, "out");
  const env = { ...process.env, BLENDER_SITES: sites.join(" ") || pathToFileURL(join(place, "nowhere")).href };
  const { status, stdout, stderr } = spawnSync("bash", [script, folder, place], { env, encoding: "utf8" });
  return { status, text: stdout + stderr, folder };
}

test("another version in benskin-assets stops the build and says what to change", () => {
  const { status, text } = run("9.9.9");
  assert.equal(status, 1);
  assert.match(text, /scripts\/blender\.sh/);
});

test("a file with the wrong checksum is never unpacked, and every site is tried", () => {
  const { status, text, folder } = run("5.2.6", (place) => {
    const fake = join(place, "fake", "release", "Blender5.2");
    mkdirSync(fake, { recursive: true });
    writeFileSync(join(fake, "blender-5.2.6-linux-x64.tar.xz"), "not Blender");
    return [join(place, "missing"), join(place, "fake")];
  });
  assert.equal(status, 1);
  assert.equal(text.match(/No good copy/g).length, 2);
  assert.ok(!existsSync(folder));
});
