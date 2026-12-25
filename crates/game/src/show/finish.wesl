// The finish of everything that people built and of the plants: the ribs of a metal sheet, the grain
// of a plank, the stains of a wall. Everything else is the standard material.
//
// The mesh says what each triangle is made of, in the opacity of its colour, and its place on the
// surface in metres, in its texture coordinates: along the ribs and the grain, or up a wall.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Finish {
    // How much of the detail shows, from 0 to 1.
    detail: f32,
    unused_a: f32,
    unused_b: f32,
    unused_c: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> finish: Finish;

const SHEET: i32 = 1;
const WOOD: i32 = 2;
const WALL: i32 = 3;
const LEAVES: i32 = 4;
const CONCRETE: i32 = 5;
const RIBBED_SHEET: i32 = 6;
const BLOCKS: i32 = 7;
const BRICKS: i32 = 8;
const TILES: i32 = 9;
const BOARDS: i32 = 10;
const GLASS: i32 = 11;
const STEEL: i32 = 12;

// From one rib of a sheet to the next, in metres.
const RIB: f32 = 0.16;
// The sizes of a block of concrete, of a brick and of a tile, in metres.
const BLOCK: vec2<f32> = vec2(0.42, 0.21);
const BRICK: vec2<f32> = vec2(0.30, 0.125);
const TILE: vec2<f32> = vec2(0.24, 0.34);
// The dust that the rain splashes up a wall, rust, mortar and bare concrete, all linear.
const DUST: vec3<f32> = vec3(0.45, 0.19, 0.08);
const RUST: vec3<f32> = vec3(0.27, 0.085, 0.03);
const MORTAR: vec3<f32> = vec3(0.33, 0.27, 0.21);
const CEMENT: vec3<f32> = vec3(0.27, 0.25, 0.22);

// What a surface looks like in one place.
struct Surface {
    color: vec3<f32>,
    // How high it is there, in metres. The light sees its slopes.
    height: f32,
    roughness: f32,
}

fn hash(at: vec2<f32>) -> f32 {
    var p = fract(vec3<f32>(at.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = fract(at);
    let ease = part * part * (3.0 - 2.0 * part);
    let near = mix(hash(cell), hash(cell + vec2(1.0, 0.0)), ease.x);
    let far = mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), ease.x);
    return mix(near, far, ease.y);
}

// How much of a pattern shows whose details are this many to a metre. Below a pixel, it would crawl.
fn shows(per_metre: f32, pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.7, per_metre * pixel);
}

// Stones in rows, each one half a stone further than the one below: how much of the joint shows here
// from 0 to 1, and a number for the stone.
fn stones(place: vec2<f32>, size: vec2<f32>, joint: f32, pixel: f32) -> vec2<f32> {
    let row = floor(place.y / size.y);
    let shifted = vec2(place.x / size.x + 0.5 * (row - 2.0 * floor(row / 2.0)), place.y / size.y);
    let part = fract(shifted);
    let edge = min(part, 1.0 - part) * size;
    // Wider than a pixel, so that a joint fades and does not crawl.
    let soft = max(joint * 0.6, pixel);
    let near = min(edge.x, edge.y);
    let gap = (1.0 - smoothstep(joint * 0.5, joint * 0.5 + soft, near)) * min(joint * 1.6 / soft, 1.0);
    return vec2(gap * shows(0.5 / size.y, pixel), hash(floor(shifted) + 17.0));
}

// The rain throws dust at the foot of a wall.
fn splash(place: vec2<f32>) -> f32 {
    let reach = 0.18 + 0.5 * noise(vec2(place.x * 1.7, 2.0)) + 0.14 * noise(vec2(place.x * 8.0, 4.0));
    return 1.0 - smoothstep(0.1 * reach, reach, place.y);
}

// Paint over plaster: hollows of the trowel, stains, thin cracks, and places where it has come off
// the blocks. `age` goes from 0 for a house that somebody keeps to 1 for an old one.
fn plaster(at: vec2<f32>, color: vec3<f32>, is_upright: f32, age: f32, pixel: f32) -> Surface {
    let wide = noise(at * 0.55) * 0.6 + noise(at * 1.9 + 5.0) * 0.4;
    let middle = noise(at * 7.0 + 3.0);
    let fine = (noise(at * 46.0) - 0.5) * shows(46.0, pixel);
    var it: Surface;
    it.color = color * (0.90 + 0.17 * wide + 0.06 * (middle - 0.5) + 0.10 * fine);
    it.height = 0.0022 * middle * shows(7.0, pixel) + 0.0006 * fine;
    it.roughness = 0.92;
    // A crack runs where a slow noise crosses its middle, and only in some places.
    let bend = noise(at * 1.15 + 0.12 * middle + 21.0) - 0.5;
    let crack = (1.0 - smoothstep(0.0, 0.004 + 1.6 * pixel, abs(bend)))
        * smoothstep(0.60, 0.76, wide) * is_upright * age * min(0.008 / max(pixel, 0.001), 1.0);
    it.color *= 1.0 - 0.45 * crack;
    it.height -= 0.002 * crack;
    // Water that ran down left thin grey lines.
    let run = noise(vec2(at.x * 13.0, at.y * 0.45 + 9.0)) * 0.6 + noise(vec2(at.x * 3.1, at.y * 0.2)) * 0.4;
    it.color *= 1.0 - (0.08 + 0.10 * age) * smoothstep(0.56, 0.82, run) * is_upright * shows(13.0, pixel);
    // Most of the plaster falls near the ground, where the wall is wet.
    let low = 1.0 - smoothstep(0.1, 1.5, at.y);
    let off = noise(at * vec2(0.8, 1.1) + 40.0) * 0.82 + middle * 0.18 + 0.13 * low + 0.12 * age;
    let bare = smoothstep(0.905, 0.912 + 2.0 * pixel, off) * is_upright;
    if bare > 0.0 {
        let stone = stones(at, BLOCK, 0.014, pixel);
        let under = CEMENT * (0.9 + 0.35 * stone.y + 0.3 * fine) * (1.0 - 0.3 * stone.x);
        it.color = mix(it.color, under, bare);
        it.height -= bare * (0.006 + 0.003 * stone.x);
    }
    it.color = mix(it.color, DUST, (0.24 + 0.2 * age) * splash(at) * is_upright);
    return it;
}

fn concrete(at: vec2<f32>, color: vec3<f32>, has_joints: bool, pixel: f32) -> Surface {
    let wide = noise(at * 1.3);
    let fine = (noise(at * 48.0) - 0.5) * shows(48.0, pixel);
    var it: Surface;
    it.color = color * (0.87 + 0.26 * wide + 0.22 * fine);
    it.height = 0.0009 * fine;
    it.roughness = 0.95;
    if has_joints {
        let stone = stones(at, BLOCK, 0.014, pixel);
        it.color *= (0.88 + 0.24 * stone.y) * (1.0 + 0.28 * stone.x);
        it.height -= 0.004 * stone.x;
        it.color = mix(it.color, DUST, 0.4 * splash(at));
    }
    it.color = mix(it.color, DUST, 0.3 * smoothstep(0.4, 0.85, noise(at * 0.8 + 2.0)));
    return it;
}

fn bricks(at: vec2<f32>, color: vec3<f32>, pixel: f32) -> Surface {
    let stone = stones(at, BRICK, 0.016, pixel);
    let wide = noise(at * 0.9);
    let fine = (noise(at * 40.0) - 0.5) * shows(40.0, pixel);
    var it: Surface;
    // Each brick had its own place in the fire.
    let burnt = mix(1.0, 0.72 + 0.5 * stone.y, shows(0.5 / BRICK.y, pixel));
    it.color = color * burnt * (0.88 + 0.24 * wide + 0.3 * fine);
    it.color = mix(it.color, MORTAR * mix(vec3(1.0), color * 2.2, 0.45), 0.75 * stone.x);
    it.height = 0.0016 * fine - 0.006 * stone.x;
    it.roughness = 0.96;
    it.color = mix(it.color, DUST, 0.34 * splash(at));
    return it;
}

// Rows of half pipes, each one over the edge of the one below. `at.y` goes up the roof.
fn tiles(at: vec2<f32>, color: vec3<f32>, pixel: f32) -> Surface {
    let turn = cos(at.x / TILE.x * 6.2832);
    let row = at.y / TILE.y;
    let up = fract(row);
    let seen = shows(1.0 / TILE.x, pixel);
    let own = hash(vec2(floor(at.x / TILE.x + 0.5), floor(row)));
    var it: Surface;
    it.color = color * (0.84 + 0.3 * mix(0.5, own, seen)) * (1.0 + 0.16 * turn * seen);
    // The shadow under the edge of the next row.
    it.color *= 1.0 - 0.45 * smoothstep(0.86, 0.97, up) * seen;
    it.color *= 0.86 + 0.28 * noise(at * 0.8);
    // Moss and soot, where the rain stays.
    let old = noise(at * vec2(2.4, 0.8) + 13.0) * 0.6 + noise(at * 6.5) * 0.4;
    it.color = mix(it.color, vec3(0.055, 0.045, 0.035), 0.5 * smoothstep(0.56, 0.84, old));
    it.height = (0.017 * turn - 0.022 * up) * seen;
    it.roughness = 0.85;
    return it;
}

fn wood(at: vec2<f32>, color: vec3<f32>, pixel: f32) -> Surface {
    // A knot bends the grain around it.
    let bent = at.x + 0.012 * noise(at * vec2(9.0, 2.0));
    let fine = (noise(vec2(bent * 95.0, at.y * 2.6)) - 0.5) * shows(95.0, pixel);
    let wide = (noise(vec2(bent * 24.0, at.y * 0.9 + 3.0)) - 0.5) * shows(24.0, pixel);
    let old = noise(at * vec2(2.2, 0.6) + 31.0);
    var it: Surface;
    it.color = color * (0.92 + 0.15 * old + 0.30 * fine + 0.34 * wide);
    it.height = 0.0016 * fine + 0.0012 * wide;
    it.roughness = 0.88;
    return it;
}

fn sheet(at: vec2<f32>, color: vec3<f32>, pixel: f32) -> Surface {
    let old = noise(at * vec2(2.3, 0.7)) * 0.62 + noise(at * vec2(11.0, 2.6)) * 0.38;
    var it: Surface;
    it.color = color * (0.93 + 0.14 * noise(at * vec2(1.1, 0.5) + 7.0));
    // Two sheets lie over each other: rust starts under the edge, and a line of nails holds them.
    let far = abs(fract(at.y / 1.9 + 0.35) - 0.5) * 1.9;
    let edge = 1.0 - smoothstep(0.0, 0.012 + pixel, far);
    let near_edge = 1.0 - smoothstep(0.0, 0.35, far);
    let rust = smoothstep(0.62 - 0.12 * near_edge, 0.86 - 0.1 * near_edge, old);
    it.color = mix(it.color, RUST * (0.7 + 0.8 * noise(at * 17.0)), 0.78 * rust);
    it.color *= 1.0 - 0.45 * edge * min(0.02 / max(pixel, 0.001), 1.0);
    let nail = length((fract(vec2(at.x / (2.0 * RIB), at.y / 0.95)) - 0.5) * vec2(2.0 * RIB, 0.95));
    it.color *= 1.0 - 0.5 * (1.0 - smoothstep(0.008, 0.013 + pixel, nail)) * shows(24.0, pixel);
    it.height = 0.0;
    it.roughness = mix(0.5, 0.95, rust);
    return it;
}

// Zinc has pale and dark flakes. Rain and dust dull it, and rust starts at the foot. `up` is the
// height above the ground, in metres.
fn steel(at: vec3<f32>, up: f32, color: vec3<f32>, pixel: f32) -> Surface {
    // Through the air, for the sides of a pole have no common place on their surface.
    let through = at.xz + at.y * vec2(0.83, 0.57);
    let flakes = noise(through * 55.0) - 0.5;
    let runs = noise(vec2(dot(at.xz, vec2(23.0, 31.0)), at.y * 0.8)) - 0.5;
    let foot = 1.0 - smoothstep(0.1, 1.1, up);
    // Longer than wide, for the water carries it down.
    let around = dot(at.xz, vec2(17.0, 21.0));
    let old = noise(vec2(around, at.y * 5.0)) * 0.6 + noise(vec2(around * 3.1, at.y * 11.0)) * 0.4;
    let rust = smoothstep(0.74, 0.86, old + 0.20 * foot) * 0.7;
    let dust = foot * (0.22 + 0.2 * noise(through * 9.0));
    var it: Surface;
    it.color = color * (1.0 + 0.16 * flakes * shows(55.0, pixel) + 0.20 * runs);
    it.color = mix(it.color, DUST, dust);
    it.color = mix(it.color, RUST, rust);
    it.height = 0.0;
    it.roughness = mix(0.42, 0.95, max(rust, dust));
    return it;
}

// Glass shows the sky, or the street when it leans down. Its light is that of the hour, for the sun
// and the lamps shine on this colour like on any other.
fn glass(color: vec3<f32>, normal: vec3<f32>, to_eye: vec3<f32>) -> Surface {
    let mirrored = reflect(-to_eye, normal);
    let street = vec3(0.17, 0.21, 0.24);
    let sky = mix(vec3(0.62, 0.70, 0.76), vec3(0.25, 0.42, 0.62), smoothstep(0.1, 0.8, mirrored.y));
    let shown = mix(street, sky, smoothstep(-0.30, 0.12, mirrored.y));
    let flat_on = max(dot(normal, to_eye), 0.0);
    var it: Surface;
    it.color = mix(color * 0.38, shown, 0.28 + 0.62 * pow(1.0 - flat_on, 3.0));
    it.height = 0.0;
    it.roughness = 0.12;
    return it;
}

// The normal of a surface with these slopes, in metres to a pixel to the east and to the south.
fn bumped(normal: vec3<f32>, east: vec3<f32>, south: vec3<f32>, slope: vec2<f32>) -> vec3<f32> {
    let one = cross(south, normal);
    let other = cross(normal, east);
    let area = dot(east, one);
    let turned = abs(area) * normal - sign(area) * (slope.x * one + slope.y * other);
    return normalize(select(normal, turned, abs(area) > 1e-12));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let kind = i32(round(in.color.a));
    let place = in.uv;
    // Always asked for, because a chip only knows them outside of a condition.
    let along = fwidth(place);
    let pixel = max(along.x, along.y);
    let east = dpdx(in.world_position.xyz);
    let south = dpdy(in.world_position.xyz);
    let steps = vec2(dpdx(place.x), dpdy(place.x));

    let is_upright = 1.0 - smoothstep(0.3, 0.6, abs(pbr_input.N.y));
    let plain = pbr_input.material.base_color.rgb;
    var it = Surface(plain, 0.0, pbr_input.material.perceptual_roughness);
    if kind == SHEET || kind == RIBBED_SHEET {
        it = sheet(place, plain, pixel);
    } else if kind == WOOD || kind == BOARDS {
        it = wood(place, plain, along.x);
    } else if kind == WALL {
        // Neighbours are not of the same age.
        let age = smoothstep(0.25, 0.75, noise(in.world_position.xz * 0.045));
        it = plaster(place, plain, is_upright, age, pixel);
    } else if kind == CONCRETE || kind == BLOCKS {
        it = concrete(place, plain, kind == BLOCKS, pixel);
    } else if kind == BRICKS {
        it = bricks(place, plain, pixel);
    } else if kind == TILES {
        it = tiles(place, plain, pixel);
    } else if kind == STEEL {
        it = steel(in.world_position.xyz, place.y, plain, pixel);
    } else if kind == GLASS {
        it = glass(plain, pbr_input.N, pbr_input.V);
    } else if kind == LEAVES {
        // Through the air, not over the face: a crown shows no seam from one face to the next.
        let through = in.world_position.xz + in.world_position.y * vec2(0.7, 0.9);
        let wide = noise(through * 3.1) - 0.5;
        let fine = noise(through * 11.0) - 0.5;
        it.color *= 1.0 + (0.34 * wide + 0.34 * fine * shows(11.0, pixel));
    }
    // Also always asked for.
    let slope = vec2(dpdx(it.height), dpdy(it.height));
    // The models without the detail have glass too.
    let detail = select(finish.detail, 1.0, kind == GLASS);
    if detail > 0.0 && kind > 0 {
        pbr_input.material.base_color = vec4(mix(plain, it.color, detail), 1.0);
        pbr_input.material.perceptual_roughness = it.roughness;
        if kind == SHEET {
            // Some models have their own ribs.
            let turn = place.x / RIB * 6.2832;
            let seen = shows(1.0 / RIB, along.x) * detail;
            let across = east * steps.x + south * steps.y;
            pbr_input.N = normalize(
                pbr_input.N + across / max(length(across), 1e-6) * sin(turn) * 0.42 * seen
            );
            pbr_input.material.base_color *= vec4(vec3(1.0 + 0.10 * cos(turn) * seen), 1.0);
        }
        pbr_input.N = bumped(pbr_input.N, east, south, slope * detail);
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
