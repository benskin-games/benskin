// What covers the ground: asphalt, paving stones, dust, red earth and the wet earth of a hole, with
// stones, cracks, stains and old paint. Photos of real ground give its grain. `wet.wesl` lights it and
// puts the water on it.

import benskin::show::beams::Beams;

// Each colour has a share of something else as its last number.
struct Soil {
    // Loose and dry, then how many pebbles.
    loose: vec4<f32>,
    // Packed and dry, then how many stones as large as a fist.
    firm: vec4<f32>,
    // Soaked, then how much it cracks when dry.
    mud: vec4<f32>,
    // Its stones, then how soft it is.
    stone: vec4<f32>,
    // The share of the rain that it drinks.
    rain: vec4<f32>,
};

struct Water {
    // How wet the ground is, from 0 to 1.
    film: f32,
    // How hard it rains, from 0 to 1.
    rain: f32,
    // How strong the wind is, from 0 to 1, then the share of the sunlight that the shade takes away.
    wind: f32,
    shade: f32,
    dust: vec4<f32>,
    asphalt: vec4<f32>,
    // The grey of concrete, then 1 once the photos of the ground are there.
    paving: vec4<f32>,
    paint: vec4<f32>,
    sand: vec4<f32>,
    grass: vec4<f32>,
    // The kinds of earth of the map: `soil_look.rs`.
    soils: array<Soil, 4>,
    // The place of the first texel of the cover, and its number of texels.
    cover_from: vec2<f32>,
    cover_size: vec2<f32>,
    // Width of the square where the water moves, in metres: 0 without one.
    span: f32,
    // 1 when the picture of the mirror is there, else 0, and the height of the water it is for.
    mirrors: f32,
    level: f32,
    unused_too: f32,
    // The lamps that light the road or show on it.
    beams: Beams,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: Water;
// What covers each metre of the map. `ground_look.rs` makes it. The second layer holds the place
// across the nearest road, from one side to the other, then the turn of the dashes along it as a
// cosine and a sine, then the grass.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var cover_map: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var cover_sampler: sampler;
// Stains in red, stones in green, cracks in blue and sand in alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var grain_sampler: sampler;
// The waves around the player, and what a camera under the water sees.
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var waves_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var waves_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var mirror_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var mirror_sampler: sampler;
// How much of each kind of earth lies where.
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var soil_map: texture_2d<f32>;

// Photos of real ground, one on each layer: how light it is, how high it stands, and which way it
// leans along x and z. `ground_photos.rs` loads them.
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var photos: texture_2d_array<f32>;

// How many metres the grain covers before it repeats: for sand and stones, for cracks, and for
// the largest stains.
const FINE: f32 = 2.3;
const WIDE: f32 = 9.7;
const BROAD: f32 = 41.0;
// Paint: half the width of a line, and how far the lines beside the road are from its middle, in
// metres.
const LINE: f32 = 0.07;
const SIDE_LINE: f32 = 4.05;
// The lanes say where the middle is up to this distance from it: the same as in `ground_look.rs`.
const BESIDE_THE_MIDDLE: f32 = 2.0;

// The thickest wild grass, the same as in `ground_look.rs`. What is over it is a lawn.
const WILD_GRASS: f32 = 0.8;
// What soaked asphalt, grass and stones keep of their colour.
const SOAKED: f32 = 0.38;
// The mud in the water that stands here: the earth of the place. `ground` sets it.
var<private> silt: vec3<f32>;
// The share of the rain that the ground drinks here, and how far stones stick out of the water.
// `ground` sets both.
var<private> drinks: f32;
var<private> sticks: f32;
// What asphalt drinks, in its cracks, and what grass does.
const TAR_DRINKS: f32 = 0.3;
const GRASS_DRINKS: f32 = 0.6;
// The layers of the photos, and how many metres each one covers before it repeats.
const TAR: i32 = 0;
const BROKEN_TAR: i32 = 1;
const EARTH: i32 = 2;
const PAVING: i32 = 3;
const TURF: i32 = 4;
const TAR_WIDE: f32 = 2.3;
const BROKEN_WIDE: f32 = 2.9;
const EARTH_WIDE: f32 = 2.1;
const PAVING_WIDE: f32 = 1.35;
const TURF_WIDE: f32 = 1.5;
// Paving stones start above this in the alpha of the cover: the same as in `ground_look.rs`.
const PAVED_FROM: f32 = 0.75;
// Width of the row of concrete along paving stones and good asphalt, in metres.
const KERB: f32 = 0.24;
// Which way the grain leans along x and z, and how rough it is. `ground` sets both.
var<private> leans: vec2<f32>;
var<private> rough: f32;

// From `place` to the turned one, which hides where a picture repeats, and back.
fn turn(place: vec2<f32>) -> vec2<f32> {
    return vec2(place.x * 0.8 - place.y * 0.6, place.x * 0.6 + place.y * 0.8);
}

fn turn_back(turned: vec2<f32>) -> vec2<f32> {
    return vec2(turned.x * 0.8 + turned.y * 0.6, turned.y * 0.8 - turned.x * 0.6);
}

// How much of a pixel a line covers, when its middle is `away` metres from here.
fn line(away: f32, pixel: f32) -> f32 {
    let half = max(LINE, pixel * 0.5);
    return (1.0 - smoothstep(half - pixel * 0.5, half + pixel * 0.5, abs(away))) * LINE / half;
}

// One photo of the ground at `place`: its light, around 1, its height from 0 to 1, and its lean.
// The steps of `place` from pixel to pixel come from outside, so a branch may ask.
fn photo(layer: i32, wide: f32, place: vec2<f32>, right: vec2<f32>, down: vec2<f32>) -> vec4<f32> {
    if water.paving.a < 0.5 {
        return vec4(1.0, 0.5, 0.0, 0.0);
    }
    let texel = textureSampleGrad(photos, grain_sampler, place / wide, layer, right / wide, down / wide);
    return vec4(texel.r * texel.r * 4.0, texel.g, (texel.ba - 0.5) * 2.0);
}

// `smoothstep`, but never sharper than one pixel. A stone with a sharper edge is there in one frame and
// gone in the next one while the camera moves, and the whole ground flickers.
fn edge_of(low: f32, high: f32, value: f32) -> f32 {
    let middle = (low + high) / 2.0;
    let half = max((high - low) / 2.0, 0.75 * fwidth(value));
    return smoothstep(middle - half, middle + half, value);
}

// Three numbers from 0 to 1 for a square of the ground.
fn dice(square: vec2<f32>) -> vec3<f32> {
    var it = fract(vec3(square.xyx) * vec3(0.1031, 0.1030, 0.0973));
    it += dot(it, it.yxz + 33.33);
    return fract((it.xxy + it.yzz) * it.zyx);
}

// How far inside a patch of new tar a place is, in metres. Workers cut a square around a hole and
// fill it. `often` is the share of the squares of the map that have one.
fn mended(place: vec2<f32>, often: f32) -> f32 {
    let square = floor(place / 6.0);
    let own = dice(square);
    let half = 0.5 + 1.1 * own.yz;
    let middle = 1.8 + 2.4 * own.zx;
    let away = abs(place - square * 6.0 - middle) - half;
    return select(-1.0, -max(away.x, away.y), own.x < often);
}

// The colour of the ground at `map_place`, which is `place` in the country, and how many metres its grain stands up. `wet` is how wet the earth of a hole is, or -1 where a
// speed bump was painted. `worn` is how much cars wore a rut.
fn ground(map_place: vec2<f32>, place: vec2<f32>, wet: f32, worn: f32) -> vec4<f32> {
    let on_the_map = (map_place - water.cover_from + 0.5) / water.cover_size;
    let cover = textureSample(cover_map, cover_sampler, on_the_map, 0);
    let lane = textureSample(cover_map, cover_sampler, on_the_map, 1);
    let inside = cover.r * 4.0 - 2.0;
    let across = cover.b * 8.0;
    // Asphalt uses the lower half of this number. Paving stones are always cared for.
    let kept = min(cover.a * 2.0, 1.0);
    let step_right = dpdx(place);
    let step_down = dpdy(place);
    // Wild grass uses the lower part of this number. Gardeners look after the rest, and they sweep
    // the road there.
    let grass = min(lane.a / WILD_GRASS, 1.0);
    let tended = smoothstep(WILD_GRASS, 1.0, lane.a);
    let fine = textureSample(grain, grain_sampler, place / FINE);
    // Turned, so that the repeats of one do not lie on those of the other.
    let turned = turn(place);
    let wide = textureSample(grain, grain_sampler, turned / WIDE);
    let broad = textureSample(grain, grain_sampler, turned.yx / BROAD);
    // Thin streaks along the road, where wheels passed. They are the same on both sides.
    let streak = textureSample(grain, grain_sampler, vec2(across / 1.9, (place.x + place.y) / 23.0));
    let wheels = (streak.r - 0.5) * (1.0 - smoothstep(2.6, 4.4, across + (wide.r - 0.5) * 1.5));

    // Along the view, a pixel soon covers a hand of the road. The relief of the grain ends there.
    let near = 1.0 - smoothstep(0.03, 0.3, max(fwidth(place.x), fwidth(place.y)));
    let pixel = fwidth(across) + 0.001;
    rough = 1.0;

    // The earth of this place. Two kinds meet in tongues.
    var share = textureSample(soil_map, cover_sampler, on_the_map);
    share *= share * (0.4 + vec4(broad.r, wide.r, 1.0 - broad.r, 1.0 - wide.r));
    share /= max(share.r + share.g + share.b + share.a, 0.001);
    let loose = water.soils[0].loose * share.r + water.soils[1].loose * share.g
        + water.soils[2].loose * share.b + water.soils[3].loose * share.a;
    let firm = water.soils[0].firm * share.r + water.soils[1].firm * share.g
        + water.soils[2].firm * share.b + water.soils[3].firm * share.a;
    let mud = water.soils[0].mud * share.r + water.soils[1].mud * share.g
        + water.soils[2].mud * share.b + water.soils[3].mud * share.a;
    let stone = water.soils[0].stone * share.r + water.soils[1].stone * share.g
        + water.soils[2].stone * share.b + water.soils[3].stone * share.a;
    let soft = stone.a;
    silt = mix(mud.rgb, loose.rgb, 0.12);

    // Wheels and feet pack the earth in two tracks on each side of the road. The rest is loose.
    let wander = across + (broad.r - 0.5) * 1.6 + (wide.r - 0.5) * 0.4;
    let track = max(1.0 - smoothstep(0.25, 0.75, abs(wander - 0.95)),
        1.0 - smoothstep(0.25, 0.8, abs(wander - 2.6))) * (1.0 - smoothstep(3.6, 4.6, across));
    let packed = clamp(max(track * 0.8, worn), 0.0, 1.0);
    // Packed earth has no room for water.
    drinks = (1.0 - 0.45 * packed) * (water.soils[0].rain.x * share.r
        + water.soils[1].rain.x * share.g + water.soils[2].rain.x * share.b
        + water.soils[3].rain.x * share.a);
    let dusty_here = (cover.g - 0.5) * 0.9 + (wide.r - 0.5) * 0.7 + (broad.r - 0.5) * 0.8;
    let powder = smoothstep(-0.75, 0.75, dusty_here + packed * 0.35);
    var color = mix(firm.rgb, loose.rgb, powder);
    // Lumps: large ones in clay, and only grains in sand.
    let lumps = (fine.r - 0.5) * mix(0.55, 0.12, soft) * (1.0 - 0.6 * packed);
    color *= 1.0 + (wide.r - 0.5) * 0.3 + lumps + (fine.a - 0.5) * mix(0.08, 0.26, soft);
    // Its grit, twice: once turned and larger, so that nobody sees where the photo repeats.
    let grit = photo(EARTH, EARTH_WIDE, place, step_right, step_down);
    let coarse = photo(EARTH, EARTH_WIDE * 2.7, turned, turn(step_right), turn(step_down));
    let gritty = mix(0.75, 1.0, loose.a) * (1.0 - 0.35 * packed) * (1.0 - 0.6 * soft);
    color *= mix(1.0, grit.x * mix(1.0, coarse.x, 0.6), gritty);
    // Light does not reach between the grains.
    color *= mix(1.0, 0.7 + 0.8 * grit.y, 0.7 * gritty);
    leans = grit.zw * gritty * 1.1;
    var height = lumps * 0.03 + (wide.r - 0.5) * 0.05 * soft;

    // Tyres of motorbikes press thin lines into it, which wander along the road.
    let sway = (streak.r - 0.5) * 1.1 + (broad.r - 0.5) * 1.3;
    var tyres = 0.0;
    for (var tyre = 0; tyre < 4; tyre++) {
        let own = f32(tyre);
        let from_it = abs(across - 0.35 - own * 0.83 + sway * (0.6 + 0.35 * own) + (wide.r - 0.5) * 0.25);
        tyres = max(tyres, (1.0 - smoothstep(0.03, 0.07 + pixel, from_it)) * step(0.3, fract(broad.r * 5.0 + own * 0.37)));
    }
    // A line thinner than a pixel is pale, and never flickers.
    tyres *= (0.07 / (0.07 + pixel)) * (1.0 - 0.7 * soft) * (1.0 - smoothstep(3.6, 4.4, across));
    color *= 1.0 - 0.2 * tyres;
    height -= tyres * 0.012;

    // Pebbles roll out of the tracks and lie together. Stones as large as a fist stick out.
    let gather = smoothstep(0.35, 0.65, wide.r * 0.55 + broad.r * 0.45) * (1.0 - 0.85 * packed);
    // Where a pixel holds several pebbles, it shows their usual share.
    let apart = 1.0 - smoothstep(0.02, 0.1, max(length(step_right), length(step_down)));
    let round = mix(0.2, max(edge_of(0.12, 0.22, fine.g), edge_of(0.55, 0.75, coarse.y)), apart);
    // Crumbs of asphalt and gravel lie beside its broken edge.
    let crumbs = smoothstep(-1.1, 0.1, inside) * smoothstep(0.35, 0.6, wide.r + 0.15 * (1.0 - kept));
    let pebbles = round * max(loose.a * (0.1 + 0.9 * gather), 0.8 * crumbs);
    let rocks = edge_of(0.1, 0.16, wide.g) * firm.a * (1.0 - packed) * step(0.45, broad.r + firm.a * 0.2);
    let shown = max(pebbles, rocks);
    color = mix(color, stone.rgb * (0.65 + 0.7 * fine.r + 0.3 * (fine.a - 0.5)), shown * 0.8);
    height += pebbles * fine.g * 0.02 * apart + rocks * sqrt(wide.g) * 0.05;

    // Clay splits when it dries: into slabs, and each slab into smaller ones. The first rain runs
    // into the splits, and then the clay swells and closes them.
    let parched = mud.a * (1.0 - smoothstep(0.25, 0.9, water.film)) * (1.0 - 0.7 * packed) * (1.0 - shown)
        * smoothstep(0.3, 0.62, broad.r * 0.5 + wide.r * 0.3 + mud.a * 0.28);
    let splits = max(wide.b, fine.b * 0.75) * parched;
    color *= 1.0 - 0.62 * splits;
    height -= splits * 0.015;

    // Rain makes mud of it, first in spots. What drinks well is the last to stay wet, and the first
    // to be pale again. Stones only shine.
    let spots = (fine.r - 0.5) * 0.9 * (1.0 - water.film);
    let thirst = 0.3 * drinks + 0.2 * (wide.r - 0.5);
    let sodden = smoothstep(thirst, thirst + 0.55, water.film + spots * step(0.01, water.film));
    sticks = shown;
    let soup = mud.rgb * (1.0 + (wide.r - 0.5) * 0.3 + lumps * 0.7 + (fine.a - 0.5) * 0.1);
    color = mix(color, mix(soup, color * SOAKED, shown * 0.8), sodden);
    let shade = mix(1.0, SOAKED, water.film);

    // Pale sand lies in tongues beside the asphalt.
    let drift = (1.0 - smoothstep(0.1, 1.9, -inside + (broad.r - 0.5) * 2.0))
        * smoothstep(0.36, 0.62, wide.r * 0.7 + broad.r * 0.3);
    // It has the colour of the earth it came from, bleached. Black earth leaves no pale sand.
    let pale = min(9.0 * dot(loose.rgb, vec3(0.21, 0.72, 0.07)), 1.0);
    let washed = mix(loose.rgb, water.sand.rgb * pale, 0.4) * (0.92 + 0.16 * fine.a) * shade;
    color = mix(color, washed, drift * 0.7);
    // Grass: thick in the middle of a patch, and single tufts at its border. The sun dries some.
    let tufts = grass + (wide.r - 0.5) * 0.9 + (fine.r - 0.5) * 0.3 + (grit.y - 0.4) * 0.35;
    let green = smoothstep(0.44, 0.58, tufts) * step(0.01, grass);
    let blade = photo(TURF, TURF_WIDE, place, step_right, step_down);
    let blades = (0.3 + 1.25 * blade.y) * blade.x * (0.8 + 0.4 * wide.r);
    let dry = smoothstep(0.35, 0.7, broad.r * 0.6 + wide.r * 0.4) * 0.35 * (1.0 - tended);
    let leaves = mix(water.grass.rgb, water.dust.rgb * vec3(0.85, 0.95, 0.6), dry) * blades * shade;
    color = mix(color, leaves, green * 0.88);
    height *= 1.0 - green;
    leans = mix(leans, blade.zw, green);
    drinks = mix(drinks, GRASS_DRINKS, green);
    sticks *= 1.0 - green;

    // Asphalt: the edge breaks off, more on a road that nobody cares for. Paving stones end in a
    // straight line.
    let stones = smoothstep(PAVED_FROM - 0.01, PAVED_FROM + 0.01, cover.a);
    let ragged = (wide.r - 0.5) * mix(1.5, 0.3, kept) + (fine.r - 0.5) * mix(0.5, 0.12, kept)
        + (grit.y - 0.4) * 0.12;
    let edge = inside + ragged * (1.0 - stones);
    let blur = max(fwidth(edge), 0.02);
    let paved = smoothstep(-blur, blur, edge);
    if paved > 0.0 {
        // The dust of the place lies along the edges, first between the grains.
        let around = mix(firm.rgb, loose.rgb, 0.5);
        let dusty = (1.0 - smoothstep(0.0, 1.5, edge + (broad.r - 0.5))) * (0.45 + 0.6 * wide.r) * (1.0 - 0.85 * tended);
        var tar = vec3(0.0);
        var lies = vec2(0.0);
        var high = 0.5;
        if stones < 1.0 {
            let grains = photo(TAR, TAR_WIDE, place, step_right, step_down);
            tar = water.asphalt.rgb * grains.x;
            tar *= 1.0 + (wide.r - 0.5) * 0.35 + (broad.r - 0.5) * 0.5;
            // The sun bleaches old asphalt. Wheels polish it, and oil drips between them.
            tar *= mix(1.45, 1.2, kept) + wheels * 0.55;
            rough = 0.88 - 0.16 * smoothstep(0.0, 0.3, wheels) * kept;
            lies = grains.zw * 1.3;
            high = grains.y;
            // It breaks into small slabs in some places first, and earth fills the cracks.
            let old = smoothstep(0.56, 0.42, broad.r + (wide.r - 0.5) * 0.5 + 0.16 * kept);
            if old > 0.0 {
                let slabs = photo(BROKEN_TAR, BROKEN_WIDE, turned, turn(step_right), turn(step_down));
                let gap = smoothstep(0.75, 0.5, slabs.x);
                tar *= mix(1.0, slabs.x * mix(0.85, 1.1, slabs.y), old);
                tar = mix(tar, around * 0.4, gap * old * mix(0.7, 0.25, kept));
                lies = mix(lies, turn_back(slabs.zw) * 1.6, old * 0.7);
            }
            // Long cracks run between them.
            tar *= 1.0 - wide.b * wide.b * 0.5 * (1.0 - old) * smoothstep(0.62, 0.45, broad.r + 0.1 * kept);
            // Someone filled some holes with fresh tar, and sealed its border.
            let cut = mended(place + (wide.r - 0.5) * 0.12, mix(0.3, 0.12, kept));
            let new_tar = smoothstep(-pixel, pixel, cut);
            let seam = 1.0 - smoothstep(0.03, 0.05 + pixel, abs(cut));
            tar = mix(tar, water.asphalt.rgb * grains.x * (0.62 + 0.2 * fine.r), new_tar * 0.85);
            tar *= 1.0 - 0.5 * seam;
            // Old paint, which the wheels wear off. It stays longest on the highest grains.
            let turn_of_dash = atan2(lane.b - 0.5, lane.g - 0.5) / 6.2831853;
            let dash = step(abs(turn_of_dash), 0.2);
            // Only the signed place is exact in the middle: `across` turns around between two texels.
            let middle = line((lane.r * 2.0 - 1.0) * BESIDE_THE_MIDDLE, pixel) * dash;
            let lines = max(middle, line(across - SIDE_LINE, pixel)) * (1.0 - new_tar);
            let left = smoothstep(0.35, 0.6, wide.r * 0.6 + fine.r * 0.2 + grains.y * 0.25);
            tar = mix(tar, water.paint.rgb * (0.7 + 0.3 * grains.x), lines * left * kept * 0.9);
            // The rim is dark where the asphalt broke.
            let rim = 1.0 - smoothstep(0.0, 0.07 + blur, edge);
            tar *= 1.0 - 0.5 * rim * mix(1.0, 0.4, kept);
        }
        if stones > 0.0 {
            // Interlocking stones of grey concrete. The earth of the place fills the joints, and
            // rain and feet leave a film of it on the stones.
            let block = photo(PAVING, PAVING_WIDE, place, step_right, step_down);
            let joint = smoothstep(0.42, 0.16, block.y);
            var stone_color = water.paving.rgb * block.x * (0.82 + 0.3 * wide.r + 0.3 * (broad.r - 0.5));
            stone_color *= 1.0 + 0.3 * wheels;
            let film = smoothstep(0.35, 0.8, broad.r * 0.6 + wide.r * 0.45) * 0.35;
            stone_color = mix(stone_color, around * block.x, film);
            // Moss grows in the joints where nobody rides.
            let moss = smoothstep(2.6, 4.2, across) * smoothstep(0.45, 0.6, wide.r);
            let filling = mix(around * 0.42, water.grass.rgb * 0.7, moss);
            stone_color = mix(stone_color, filling, joint * 0.9);
            tar = mix(tar, stone_color, stones);
            lies = mix(lies, block.zw * 1.5, stones);
            high = mix(high, block.y, stones);
            rough = mix(rough, 0.82, stones);
        }
        let settles = clamp(dusty * mix(0.7, 0.95, kept) * (1.5 - high), 0.0, 0.92);
        tar = mix(tar, around * (0.75 + 0.35 * grit.x), settles);
        lies *= 1.0 - 0.6 * settles;
        // A row of concrete holds paving stones and good asphalt together, in pieces of a metre.
        let cared = smoothstep(0.86, 0.96, kept);
        let row = smoothstep(-pixel, pixel, edge) * (1.0 - smoothstep(KERB - pixel, KERB + pixel, edge)) * cared;
        let gutter = (1.0 - smoothstep(0.0, 0.05 + pixel, abs(edge - KERB - 0.03))) * cared;
        let along = fract(atan2(lane.b - 0.5, lane.g - 0.5) / 6.2831853 * 9.0);
        let gap = 1.0 - smoothstep(0.012, 0.02 + pixel, min(along, 1.0 - along));
        let cement = water.paving.rgb * (1.35 + 0.5 * (wide.r - 0.5) + 0.3 * (fine.a - 0.5)) * (1.0 - 0.55 * gap);
        tar = mix(tar * (1.0 - 0.45 * gutter), mix(cement * mix(1.0, grit.x, 0.5), around, (0.05 + 0.35 * wide.r) * (1.0 - tended)), row);
        lies *= 1.0 - row;

        color = mix(color, tar * shade, paved);
        leans = mix(leans, lies, paved);
        rough = mix(1.0, rough, paved);
        // Water runs over the edge, so it never ends there in a line.
        drinks = mix(drinks, TAR_DRINKS, smoothstep(0.0, 1.6, edge + (broad.r - 0.5)));
        sticks *= 1.0 - paved;
        // Its edge stands above the earth.
        height = mix(height, 0.03, paved);
    }

    let soaked = smoothstep(0.35, 0.65, wet + (wide.r - 0.5) * 0.5 + (fine.r - 0.5) * 0.2);
    let brush = -wet * smoothstep(0.3, 0.42, wide.r * 0.5 + fine.r * 0.35 + fine.a * 0.15);
    color = mix(color, water.paint.rgb * (0.85 + 0.3 * wide.r) * shade, clamp(brush, 0.0, 1.0) * 0.9);
    leans *= 1.0 - soaked;
    return vec4(mix(color, soup, soaked), height * near * (1.0 - soaked));
}
