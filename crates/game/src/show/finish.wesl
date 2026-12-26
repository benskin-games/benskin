// The finish of everything that people built and of the plants: the ribs of a metal sheet, the grain
// of a plank, the stains of a wall. Everything else is the standard material.
//
// The mesh says what each triangle is made of, in the opacity of its colour, and its place on the
// surface in metres, in its texture coordinates: along the ribs and the grain, or up a wall.
//
// Photos of real walls, roofs and boards give the grain. The colours stay those of the model.

import benskin::show::aged::{age_at, dirty, luck_at, peeled, rusty, shows, splash};
import benskin::show::sun_map::{hash, noise, under_the_sun};
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Finish {
    // How much of the detail shows, from 0 to 1, then the dust that the rain splashes up a wall, linear.
    show: vec4<f32>,
    // The share of the sunlight that the shade takes away, from 0 to 1, then whether the rust and the dirt have
    // all their detail, then nothing.
    shade: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> finish: Finish;
// One photo on each layer: how light it is, how high it stands, and which way it leans to the right
// and down. `wall_photos.rs` loads them.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var photos: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var photo_sampler: sampler;
// The sides of whole models: the colour, and how much of it is glass. The whole part of `y` is the layer.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var facades: texture_2d_array<f32>;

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
const IRON: i32 = 13;

// From one rib of a sheet to the next, in metres.
const RIB: f32 = 0.16;
// The size of a block of concrete, in metres.
const BLOCK: vec2<f32> = vec2(0.42, 0.21);
// The layers of the photos, and how many metres each one covers before it repeats.
const PLASTER_PHOTO: i32 = 0;
const CONCRETE_PHOTO: i32 = 1;
const BRICKS_PHOTO: i32 = 2;
const TILES_PHOTO: i32 = 3;
const WOOD_PHOTO: i32 = 4;
const METAL_PHOTO: i32 = 5;
const PLASTER_WIDE: f32 = 1.5;
const CONCRETE_WIDE: f32 = 2.2;
const BRICKS_WIDE: f32 = 2.6;
const TILES_WIDE: f32 = 3.4;
const WOOD_WIDE: f32 = 1.1;
const METAL_WIDE: f32 = 2.6;
// Rust, mortar and bare concrete, all linear.
const RUST: vec3<f32> = vec3(0.27, 0.085, 0.03);
const MORTAR: vec3<f32> = vec3(0.33, 0.27, 0.21);
const CEMENT: vec3<f32> = vec3(0.27, 0.25, 0.22);

// What a surface looks like in one place.
struct Surface {
    color: vec3<f32>,
    // How high it is there, in metres. The light sees its slopes.
    height: f32,
    // How much it falls to the right and up, as a photo has it.
    falls: vec2<f32>,
    roughness: f32,
}

// The place on a surface, and its steps from a pixel to the one on the right and to the one below.
struct Place {
    at: vec2<f32>,
    right: vec2<f32>,
    down: vec2<f32>,
    // The larger step, in metres.
    pixel: f32,
}

// One photo: how light it is, around 1, its height from 0 to 1, and how much it falls to the right
// and up.
fn photo(layer: i32, wide: f32, it: Place) -> vec4<f32> {
    // Until the photos are there, the surface is smooth.
    if textureDimensions(photos).x < 2u {
        return vec4(1.0, 0.5, 0.0, 0.0);
    }
    let turn = vec2(1.0, -1.0) / wide;
    let texel = textureSampleGrad(photos, photo_sampler, it.at * turn, layer, it.right * turn, it.down * turn);
    let leans = (texel.ba - 0.5) * 2.0;
    return vec4(texel.r * texel.r * 4.0, texel.g, leans.x, -leans.y);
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

// Paint over plaster: hollows of the trowel, stains, thin cracks, and places where it has come off
// the blocks. `age` goes from 0 for a house that somebody keeps to 1 for an old one.
fn plaster(place: Place, color: vec3<f32>, is_upright: f32, age: f32, luck: f32) -> Surface {
    let at = place.at;
    let pixel = place.pixel;
    let grain = photo(PLASTER_PHOTO, PLASTER_WIDE, place);
    let wide = noise(at * 0.55) * 0.6 + noise(at * 1.9 + 5.0) * 0.4;
    let middle = noise(at * 7.0 + 3.0);
    var it: Surface;
    it.color = color * (0.90 + 0.17 * wide + 0.05 * (middle - 0.5));
    // Dust and soot stay in the hollows.
    it.color *= mix(1.0, grain.x, 0.9) * (0.90 + 0.2 * grain.y);
    it.height = 0.0022 * middle * shows(7.0, pixel);
    it.falls = grain.zw * (0.9 + 0.7 * age);
    it.roughness = 0.92;
    // A crack runs where a slow noise crosses its middle, and only in some places.
    let bend = noise(at * 1.15 + 0.12 * middle + 21.0) + 0.05 * (grain.y - 0.5) - 0.5;
    let crack = (1.0 - smoothstep(0.0, 0.004 + 1.6 * pixel, abs(bend)))
        * smoothstep(0.60, 0.76, wide) * is_upright * age * min(0.008 / max(pixel, 0.001), 1.0);
    it.color *= 1.0 - 0.45 * crack;
    it.height -= 0.002 * crack;
    if is_upright > 0.5 {
        it.color = dirty(at + vec2(0.0, 0.6 * luck), at.y, it.color, age, grain.y, pixel, finish.shade.y);
    }
    // Most of the plaster falls near the ground, where the wall is wet. It breaks along its grain.
    let low = 1.0 - smoothstep(0.1, 1.5, at.y);
    let off = noise(at * vec2(0.8, 1.1) + 40.0) * 0.82 + middle * 0.18 + 0.13 * low + 0.12 * age
        + 0.05 * (grain.y - 0.5) + 0.035 * (noise(at * 23.0) - 0.5);
    let bare = smoothstep(0.905, 0.912 + 2.0 * pixel, off) * is_upright;
    if bare > 0.0 {
        let stone = stones(at, BLOCK, 0.014, pixel);
        let rough = photo(CONCRETE_PHOTO, CONCRETE_WIDE, place);
        let under = CEMENT * rough.x * (0.7 + 0.4 * stone.y + 0.35 * rough.y) * (1.0 - 0.3 * stone.x);
        it.color = mix(it.color, under, bare);
        it.height -= bare * (0.008 + 0.003 * stone.x);
        it.falls = mix(it.falls, rough.zw * 2.0, bare);
    }
    it.color = mix(it.color, finish.show.yzw, (0.42 + 0.25 * age) * splash(at) * (0.7 + 0.6 * (1.0 - grain.y)) * is_upright);
    return it;
}

fn concrete(place: Place, color: vec3<f32>, has_joints: bool) -> Surface {
    let at = place.at;
    let grain = photo(CONCRETE_PHOTO, CONCRETE_WIDE, place);
    let fine = photo(PLASTER_PHOTO, PLASTER_WIDE, place);
    var it: Surface;
    it.color = color * mix(1.0, grain.x, 0.85) * (0.78 + 0.22 * grain.y + 0.16 * fine.y);
    it.color *= 0.9 + 0.2 * noise(at * 1.3);
    it.height = 0.0;
    it.falls = grain.zw * 2.0 + fine.zw * 0.6;
    it.roughness = 0.95;
    if has_joints {
        let stone = stones(at, BLOCK, 0.016, place.pixel);
        it.color *= (0.88 + 0.24 * stone.y) * (1.0 + 0.24 * stone.x);
        it.height -= 0.005 * stone.x;
        it.color = mix(it.color, finish.show.yzw, 0.4 * splash(at));
    }
    it.color = mix(it.color, finish.show.yzw, 0.3 * smoothstep(0.4, 0.85, noise(at * 0.8 + 2.0)));
    return it;
}

fn bricks(place: Place, color: vec3<f32>) -> Surface {
    let at = place.at;
    let grain = photo(BRICKS_PHOTO, BRICKS_WIDE, place);
    let clay = photo(PLASTER_PHOTO, PLASTER_WIDE, place);
    let joint = 1.0 - smoothstep(0.18, 0.5, grain.y);
    var it: Surface;
    it.color = color * mix(1.0, grain.x, 1.1) * (0.86 + 0.3 * noise(at * 0.9) + 0.14 * (clay.y - 0.5));
    let mortar = MORTAR * mix(vec3(1.0), color * 2.2, 0.45) * (0.65 + 0.5 * grain.x);
    it.color = mix(it.color, mortar, 0.8 * joint);
    it.height = 0.0;
    it.falls = grain.zw * 1.3 + clay.zw * 0.6;
    it.roughness = 0.96;
    it.color = mix(it.color, finish.show.yzw, 0.34 * splash(at));
    return it;
}

// Rows of half pipes, each one over the edge of the one below. `at.y` goes up the roof.
fn tiles(place: Place, color: vec3<f32>) -> Surface {
    let at = place.at;
    let grain = photo(TILES_PHOTO, TILES_WIDE, place);
    var it: Surface;
    it.color = color * mix(1.0, grain.x, 0.9) * (0.55 + 0.75 * grain.y);
    it.color *= 0.86 + 0.28 * noise(at * 0.8);
    // Moss and soot, where the rain stays.
    let old = noise(at * vec2(2.4, 0.8) + 13.0) * 0.6 + noise(at * 6.5) * 0.4;
    it.color = mix(it.color, vec3(0.055, 0.045, 0.035), 0.5 * smoothstep(0.56, 0.84, old) * (1.3 - grain.y));
    it.height = 0.0;
    it.falls = grain.zw * 1.2;
    it.roughness = 0.85;
    return it;
}

// The grain runs up the place, and to the right in the photo.
fn wood(place: Place, color: vec3<f32>, age: f32) -> Surface {
    let lying = Place(place.at.yx, place.right.yx, place.down.yx, place.pixel);
    let grain = photo(WOOD_PHOTO, WOOD_WIDE, lying);
    let old = noise(place.at * vec2(2.2, 0.6) + 31.0);
    var it: Surface;
    // Paint hides most of the grain. Bare wood is brown.
    let is_bare = smoothstep(0.12, 0.3, color.g / max(color.r, 0.001)) * smoothstep(1.0, 0.7, color.b / max(color.g, 0.001))
        * smoothstep(0.06, 0.16, color.b / max(color.r, 0.001));
    it.color = color * pow(grain.x, mix(0.5, 1.5, is_bare)) * (0.80 + 0.2 * old + 0.2 * grain.y);
    it.color = peeled(place.at, it.color, (1.0 - is_bare) * age, grain.xy, place.pixel);
    it.height = 0.0;
    it.falls = grain.wz * 1.5;
    it.roughness = 0.88;
    return it;
}

fn sheet(place: Place, color: vec3<f32>, age: f32, luck: f32) -> Surface {
    let at = place.at;
    let pixel = place.pixel;
    let grain = photo(METAL_PHOTO, METAL_WIDE, place);
    var it: Surface;
    // Two sheets lie over each other: rust starts under the edge, and a line of nails holds them.
    let far = abs(fract(at.y / 1.9 + 0.35) - 0.5) * 1.9;
    let edge = 1.0 - smoothstep(0.0, 0.012 + pixel, far);
    let near_edge = 1.0 - smoothstep(0.0, 0.35, far);
    // Somebody changed one sheet, and not the one beside it.
    let one = hash(vec2(floor(at.x / 0.85), floor(at.y / 1.9 + 0.85)) + 5.0);
    let from_a_nail = length((fract(vec2(at.x / (2.0 * RIB), at.y / 0.95)) - 0.5) * vec2(2.0 * RIB, 0.95));
    let at_a_nail = (1.0 - smoothstep(0.01, 0.07, from_a_nail)) * shows(12.0, pixel);
    let start = 0.65 - 0.12 * age - 0.24 * (luck - 0.5) - 0.20 * (one - 0.5) - 0.07 * near_edge - 0.10 * at_a_nail;
    let clean = color * mix(1.0, grain.x, 0.45) * (0.90 + 0.12 * noise(at * vec2(1.1, 0.5) + 7.0) + 0.08 * one);
    let rust = rusty(at, clean, start, grain.y, pixel, finish.shade.y);
    it.color = rust.rgb * (1.0 - 0.45 * edge * min(0.02 / max(pixel, 0.001), 1.0));
    it.color *= 1.0 - 0.5 * (1.0 - smoothstep(0.008, 0.013 + pixel, from_a_nail)) * shows(24.0, pixel);
    it.height = 0.0;
    it.falls = grain.zw * (0.8 + 0.8 * rust.a);
    it.roughness = mix(0.5, 0.95, rust.a);
    return it;
}

// Painted iron: gates, bars, drums and containers. Rust lifts the paint and eats it from the foot.
fn iron(place: Place, color: vec3<f32>, age: f32, luck: f32) -> Surface {
    let at = place.at;
    let grain = photo(METAL_PHOTO, METAL_WIDE, place);
    let foot = 1.0 - smoothstep(0.0, 0.55, at.y);
    let start = 0.64 - 0.10 * age - 0.18 * (luck - 0.5) - 0.12 * foot;
    let rust = rusty(at, color * (0.86 + 0.2 * noise(at * 1.3)) * mix(1.0, grain.x, 0.3), start, grain.y, place.pixel, finish.shade.y);
    let dust = foot * (0.18 + 0.2 * noise(at * 4.0));
    var it: Surface;
    it.color = mix(rust.rgb, finish.show.yzw, dust);
    // The paint is a skin: where it is gone, the surface lies deeper.
    it.height = -0.0012 * rust.a;
    it.falls = grain.zw * (0.15 + 1.3 * rust.a);
    it.roughness = mix(0.48, 0.95, max(rust.a, dust));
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
    it.color = mix(it.color, finish.show.yzw, dust);
    it.color = mix(it.color, RUST, rust);
    it.height = 0.0;
    it.falls = vec2(0.0);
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
    it.falls = vec2(0.0);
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
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let kind = i32(round(in.color.a));
    let at = in.uv;
    // Always asked for, because a chip only knows them outside of a condition.
    let along = fwidth(at);
    let place = Place(at, dpdx(at), dpdy(at), max(along.x, along.y));
    let east = dpdx(in.world_position.xyz);
    let south = dpdy(in.world_position.xyz);

    let is_upright = 1.0 - smoothstep(0.3, 0.6, abs(pbr_input.N.y));
    var plain = pbr_input.material.base_color.rgb;
    var pane = 0.0;
@if(VERTEX_UVS_B) {
    let shown = textureSample(facades, photo_sampler, vec2(in.uv_b.x, fract(in.uv_b.y)), max(i32(in.uv_b.y), 0));
    if in.uv_b.x >= 0.0 {
        plain *= shown.rgb;
        pane = shown.a;
    }
}
    pbr_input.material.base_color = vec4(plain, 1.0);
    var it = Surface(plain, 0.0, vec2(0.0), pbr_input.material.perceptual_roughness);
    // Neighbours are not of the same age.
    let has_marks = finish.shade.y >= 0.0;
    var age = 0.0;
    var luck = 0.5;
    if has_marks {
        age = age_at(in.world_position.xyz);
        luck = luck_at(in.world_position.xyz);
    }
    if kind == SHEET || kind == RIBBED_SHEET {
        it = sheet(place, plain, age, luck);
    } else if kind == IRON && has_marks {
        it = iron(place, plain, age, luck);
    } else if kind == WOOD || kind == BOARDS {
        it = wood(place, plain, age);
    } else if kind == WALL {
        it = plaster(place, plain, is_upright, age, luck);
    } else if kind == CONCRETE || kind == BLOCKS {
        it = concrete(place, plain, kind == BLOCKS);
    } else if kind == BRICKS {
        it = bricks(place, plain);
    } else if kind == TILES {
        it = tiles(place, plain);
    } else if kind == STEEL {
        it = steel(in.world_position.xyz, at.y, plain, place.pixel);
    } else if kind == GLASS {
        it = glass(plain, pbr_input.N, pbr_input.V);
    } else if kind == LEAVES {
        // Through the air, not over the face: a crown shows no seam from one face to the next.
        let through = in.world_position.xz + in.world_position.y * vec2(0.7, 0.9);
        let wide = noise(through * 3.1) - 0.5;
        let fine = noise(through * 11.0) - 0.5;
        it.color *= 1.0 + (0.34 * wide + 0.34 * fine * shows(11.0, place.pixel));
    }
    // Also always asked for.
    let slope = vec2(dpdx(it.height), dpdy(it.height))
        - vec2(dot(it.falls, place.right), dot(it.falls, place.down));
    // The models without the detail have glass too.
    let detail = select(finish.show.x, 1.0, kind == GLASS);
    if detail > 0.0 && kind > 0 {
        pbr_input.material.base_color = vec4(mix(plain, it.color, detail), 1.0);
        pbr_input.material.perceptual_roughness = it.roughness;
        if kind == SHEET {
            // Some models have their own ribs.
            let turn = at.x / RIB * 6.2832;
            let seen = shows(1.0 / RIB, along.x) * detail;
            let across = east * place.right.x + south * place.down.x;
            pbr_input.N = normalize(
                pbr_input.N + across / max(length(across), 1e-6) * sin(turn) * 0.42 * seen
            );
            pbr_input.material.base_color *= vec4(vec3(1.0 + 0.10 * cos(turn) * seen), 1.0);
        }
        pbr_input.N = bumped(pbr_input.N, east, south, slope * detail);
    }

    let window = glass(plain, pbr_input.N, pbr_input.V);
    pbr_input.material.base_color = mix(pbr_input.material.base_color, vec4(window.color, 1.0), pane);
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, window.roughness, pane);

    var out: FragmentOutput;
    out.color = under_the_sun(apply_pbr_lighting(pbr_input), pbr_input, finish.shade.x);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    out.color.a = 1.0;
    return out;
}
