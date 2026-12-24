// Reads the size limits from the page people read: `docs/reference/budgets.md`.

import { readFileSync } from "node:fs";
import { join } from "node:path";

const PAGE = join(import.meta.dirname, "../docs/reference/budgets.md");
const UNITS = { MB: 1_000_000, GB: 1_000_000_000 };

/** The limit of the row `name` of the size table, in bytes. */
export function sizeLimit(name, page = readFileSync(PAGE, "utf8")) {
  const cells = page.split("\n").map((line) => line.split("|").map((cell) => cell.trim()));
  const [, number, unit] = cells.find((row) => row[1] === name)?.[2]?.match(/^([\d,.]+) (MB|GB)\b/) ?? [];
  const limit = Number(number?.replaceAll(",", "")) * UNITS[unit];
  if (!(limit > 0)) throw new Error(`docs/reference/budgets.md: the limit of "${name}" must start with a number of MB or GB`);
  return limit;
}

export function format(bytes) {
  if (bytes < 1_000) return `${bytes} B`;
  if (bytes < 1_000_000) return `${(bytes / 1_000).toFixed(1)} KB`;
  if (bytes < 1_000_000_000) return `${(bytes / 1_000_000).toFixed(1)} MB`;
  return `${(bytes / 1_000_000_000).toFixed(2)} GB`;
}
