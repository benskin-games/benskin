// Each store text fits the limit that its heading gives: "### Subtitle, fr (30)", or "(100 bytes)".

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

function texts(page) {
  const sections = readFileSync(new URL(`../docs/stores/${page}`, import.meta.url), "utf8").split(/^#{2,3} /m);
  return sections.flatMap((section) => {
    const heading = section.match(/^(.+), (fr|en) \((\d+)( bytes)?\)\n/);
    if (!heading) return [];
    const [, field, language, limit, bytes] = heading;
    const quoted = section.split("\n").filter((line) => line.startsWith(">")).map((line) => line.slice(2));
    const text = quoted.join("\n").trim();
    return [{ field, language, limit: Number(limit), length: bytes ? Buffer.byteLength(text) : [...text].length }];
  });
}

for (const [page, fields] of [["texts.md", 14], ["steam.md", 2]]) {
  test(`every text of ${page} is there and fits its store`, () => {
    const found = texts(page);
    assert.equal(found.length, fields);
    for (const { field, language, limit, length } of found) {
      assert.ok(length > 0 && length <= limit, `${field}, ${language}: ${length} of ${limit}`);
    }
  });
}
