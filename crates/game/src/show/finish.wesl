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

// From one rib of a sheet to the next, in metres.
const RIB: f32 = 0.16;
// The dust that the rain splashes up a wall, and rust, both linear.
const DUST: vec3<f32> = vec3(0.45, 0.19, 0.08);
const RUST: vec3<f32> = vec3(0.27, 0.085, 0.03);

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

    if finish.detail > 0.0 && kind > 0 {
        var color = pbr_input.material.base_color.rgb;
        let is_upright = 1.0 - smoothstep(0.3, 0.6, abs(pbr_input.N.y));
        if kind == SHEET || kind == RIBBED_SHEET {
            let turn = place.x / RIB * 6.2832;
            // Some models have their own ribs.
            let has_none = f32(kind == SHEET);
            let seen = shows(1.0 / RIB, along.x) * finish.detail * has_none;
            let across = east * steps.x + south * steps.y;
            let length = max(length(across), 1e-6);
            pbr_input.N = normalize(pbr_input.N + across / length * sin(turn) * 0.42 * seen);
            color *= 1.0 + 0.10 * cos(turn) * seen;
            let old = noise(place * vec2(2.3, 0.7)) * 0.7 + noise(place * vec2(9.0, 2.6)) * 0.3;
            color = mix(color, RUST, smoothstep(0.64, 0.84, old) * 0.72 * finish.detail);
            color *= 1.0 + 0.14 * (noise(place * vec2(1.1, 0.5) + 7.0) - 0.5);
        } else if kind == WOOD {
            let fine = noise(place * vec2(70.0, 2.4)) - 0.5;
            let wide = noise(place * vec2(19.0, 0.9) + 3.0) - 0.5;
            color *= 1.0 + finish.detail
                * (0.34 * fine * shows(70.0, along.x) + 0.30 * wide * shows(19.0, along.x));
        } else if kind == WALL {
            let wide = noise(place * 0.55) * 0.6 + noise(place * 1.9 + 5.0) * 0.4 - 0.5;
            let fine = noise(place * 34.0) - 0.5;
            color *= 1.0 + finish.detail * (0.20 * wide + 0.10 * fine * shows(34.0, pixel));
            let reach = 0.16 + 0.42 * noise(vec2(place.x * 1.7, 2.0))
                + 0.14 * noise(vec2(place.x * 8.0, 4.0));
            let splash = (1.0 - smoothstep(0.15 * reach, reach, place.y)) * is_upright;
            color = mix(color, DUST, 0.4 * splash * finish.detail);
            let run = noise(vec2(place.x * 5.5, place.y * 0.35 + 9.0));
            color *= 1.0 - 0.16 * smoothstep(0.62, 0.9, run) * is_upright * finish.detail;
        } else if kind == LEAVES {
            // Through the air, not over the face: a crown shows no seam from one face to the next.
            let through = in.world_position.xz + in.world_position.y * vec2(0.7, 0.9);
            let wide = noise(through * 3.1) - 0.5;
            let fine = noise(through * 11.0) - 0.5;
            color *= 1.0 + finish.detail * (0.34 * wide + 0.34 * fine * shows(11.0, pixel));
        } else if kind == CONCRETE {
            let wide = noise(place * 1.3) - 0.5;
            let fine = noise(place * 42.0) - 0.5;
            color *= 1.0 + finish.detail * (0.26 * wide + 0.20 * fine * shows(42.0, pixel));
            color = mix(color, DUST, 0.35 * smoothstep(0.35, 0.8, noise(place * 0.8 + 2.0)) * finish.detail);
        }
        pbr_input.material.base_color = vec4(color, 1.0);
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
