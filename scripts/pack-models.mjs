#!/usr/bin/env node
// Copies the assets of the game for a phone, with shapes that pack smaller.
// Usage: node scripts/pack-models.mjs <assets> <out>
//
// A package squeezes each file. The last digits of a corner look random, so they hardly shrink, and
// nobody sees them. This rounds them: a corner moves by less than a tenth of a millimetre.
//
// It leaves out what a phone never opens: `NEVER_OPENED` says what, and why.

import { cpSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const FLOAT = 5126;
const NUMBERS = { VEC2: 2, VEC3: 3, VEC4: 4 };
/** The smallest step that each kind of number keeps. Weights stay: their sum must be 1. */
const STEPS = { POSITION: 2 ** -13, NORMAL: 2 ** -6, TEXCOORD_0: 2 ** -13 };

/** The models of which a phone shows a light copy only: `on_a_phone` in `show/town_look/worn.rs`, and `file_on` in
 *  `show/walking/model.rs`. */
const ONLY_LIGHT = [
  "building-beach-bar", "building-fish-shelter", "building-fisher-house", "building-fisher-house-2",
  "building-lighthouse", "building-smokehouse", "prop-fishing-boat", "prop-fishing-boat-2",
  "prop-fishing-boat-upturned", "prop-net-heap",
  "building-scrapyard", "building-statue-fisherman", "building-statue-market-mother", "building-statue-railway",
  "building-statue-runner", "building-beach-terrace", "building-cargo-ship", "building-quay-wall",
  "prop-plant-banana", "prop-tea-basket", "prop-tree-cocoa", "prop-tree-kapok-foot", "prop-tree-old-baobab",
  "prop-goods-cassava-sticks", "prop-goods-cocoa", "prop-goods-coffee", "prop-goods-crayfish",
  "prop-goods-ginger", "prop-goods-herbs", "prop-goods-kola", "prop-goods-medicine", "prop-goods-ndole",
  "prop-goods-okra", "prop-goods-palm-nuts", "prop-goods-papaya-soursop", "prop-goods-safou",
  "prop-goods-smoked-fish", "prop-goods-smoked-meat", "prop-goods-sugar-cane", "passenger-cocoa-farmer",
  "passenger-docker", "passenger-fisherman", "passenger-fishmonger", "passenger-hairdresser",
  "passenger-kaba-woman", "passenger-mason", "passenger-milk-seller", "passenger-notable", "passenger-nurse",
  "passenger-pastor", "passenger-pensioner", "passenger-pregnant-woman", "passenger-quarry-worker",
  "passenger-student-woman", "passenger-supporter", "passenger-tailor", "passenger-tea-picker",
  "passenger-teacher", "passenger-welder", "passenger-wholesaler", "street-porter", "street-refuse-collector",
  // The quarry, the hospital, the school, the port and the scrapyards.
  "building-classrooms", "building-container-stack-2", "building-container-stack",
  "building-customs-house", "building-docker-bar", "building-hospital-emergency",
  "building-hospital-gate", "building-hospital-walkway", "building-hospital-ward",
  "building-log-pile", "building-lycee-gate", "building-mechanic-shed", "building-open-container",
  "building-parts-shop", "building-pharmacy", "building-port-gate", "building-port-goods",
  "building-quarry-breakers", "building-quarry-conveyor", "building-quarry-corner",
  "building-quarry-crusher", "building-quarry-face", "building-quarry-screen",
  "building-quarry-weighbridge", "building-quay-crane", "building-scrap-fence",
  "building-scrap-gate", "building-wreck-stack", "building-yard-crane", "prop-container-lifter",
  "prop-digger", "prop-engine-row", "prop-flag-mast", "prop-forklift", "prop-panel-rack",
  "prop-port-truck-2", "prop-port-truck", "prop-quarry-boulders", "prop-quarry-gravel",
  "prop-quarry-sand", "prop-school-bell", "prop-scrap-heap", "prop-stretcher", "prop-wheel-loader",
  "prop-wreck-car", "prop-wreck-hatchback", "prop-wreck-minibus",
];

/**
 * The fine copies of whoever walks: people and animals. Only a computer shows them.
 * Those of vehicles are not here: a phone on its highest level shows them.
 */
const FINE_LIVING =
  /^models\/(bandit|bike-owner|crossing|driver|goat|grill-cook|handcart-pusher|hen|mechanic|night-guard|passenger|rider|stall-owner|street|uniform|zebu)(-[a-z-]+)?-fine\.glb$/;

/** The files that the game never opens on a phone, below the folder of the assets. */
const NEVER_OPENED = [
  // `add-textures.mjs` brings the textures of a phone. Those of a computer may lie here.
  /^textures$/,
  // `side` in `show/photos.rs` gives a phone the photos of 512 px.
  /^(ground|walls)\/[^/]+-1024\.png$/,
  // `has_a_fine_copy` in `show/walking/far.rs`.
  FINE_LIVING,
  new RegExp(`^models/(${ONLY_LIGHT.join("|")})\\.glb$`),
  // The detailed buildings show on a computer only: `detailed_on` in `show/town_look/detailed.rs`.
  /^models\/(building|beside|prop-sign)-.+-fine(-light\.glb|-(halfway|afar)\.glb|\.glb|\.jpg)$/,
  // A phone keeps the fine vehicles, which have names of the same form.
  /^models\/prop-(barrier|billboard|branch|cooking|drum|power-pole|road-divider|road-sign|traffic-cone|washing-line)-fine(-light\.glb|\.glb|\.jpg)$/,
  // What stands on a terrace.
  /^models\/prop-(bottle-crates|chair-[a-z]+|grill|parasol-[a-z]+|plastic-table)-fine(-light\.glb|\.glb|\.jpg)$/,
];

/** Whether a phone needs this file or folder, given from the folder of the assets on. */
export function isForAPhone(path) {
  return !NEVER_OPENED.some((it) => it.test(path));
}

/** The same .glb file, with rounded shapes. Its length and its layout do not change. */
export function rounded(file) {
  const out = Buffer.from(file);
  const long = out.readUInt32LE(12);
  const { accessors = [], bufferViews = [], meshes = [] } = JSON.parse(out.toString("utf8", 20, 20 + long));
  const start = 20 + long + 8;
  const parts = meshes.flatMap((mesh) => mesh.primitives);
  const kinds = new Map(parts.flatMap(({ attributes }) => Object.entries(attributes).map(([kind, at]) => [at, kind])));
  for (const [at, kind] of kinds) {
    const { bufferView, byteOffset = 0, componentType, count, type, min, max } = accessors[at];
    const step = STEPS[kind];
    if (!step || componentType !== FLOAT || bufferView === undefined) continue;
    const view = bufferViews[bufferView];
    const size = NUMBERS[type] * 4;
    for (let corner = 0; corner < count; corner++) {
      const from = start + (view.byteOffset ?? 0) + byteOffset + corner * (view.byteStride ?? size);
      for (let axis = 0; axis < NUMBERS[type]; axis++) {
        const number = Math.round(out.readFloatLE(from + axis * 4) / step) * step;
        // The file says how far its corners reach, and that must stay true.
        out.writeFloatLE(Math.max(min?.[axis] ?? number, Math.min(max?.[axis] ?? number, number)), from + axis * 4);
      }
    }
  }
  return out;
}

if (import.meta.url === pathToFileURL(resolve(process.argv[1] ?? "")).href) {
  const [assets, out] = process.argv.slice(2);
  if (!assets || !out) {
    console.error("usage: pack-models.mjs <assets> <out>");
    process.exit(2);
  }
  // What an earlier build left there must not stay.
  rmSync(out, { recursive: true, force: true });
  const filter = (path) => isForAPhone(relative(assets, path).split(sep).join("/"));
  cpSync(assets, out, { recursive: true, filter });
  const models = readdirSync(join(out, "models")).filter((name) => name.endsWith(".glb"));
  for (const name of models) {
    const path = join(out, "models", name);
    writeFileSync(path, rounded(readFileSync(path)));
  }
  console.log(`Rounded the shapes of ${models.length} models in ${out}`);
}
