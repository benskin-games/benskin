// Water on the ground: a thin film on a wet street, or a puddle. It mirrors the colour of the sky,
// and falling drops leave rings on it. Everything else is the standard material.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{fog, globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Water {
    // How wet the ground is, from 0 to 1.
    film: f32,
    // How hard it rains, from 0 to 1.
    rain: f32,
    // 1 for a puddle, 0 for the ground.
    puddle: f32,
    unused: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: Water;

// Width of the square that one drop at a time falls in, in metres.
const DROPS_APART: f32 = 0.55;
// Drops in one square, each second.
const DROPS: f32 = 1.4;
// Beyond this distance, a ring is thinner than a pixel.
const RINGS_SEEN: f32 = 22.0;

fn hash(at: vec2<f32>) -> vec3<f32> {
    // Small numbers only: the chips of weak phones lose the rest.
    var p = fract(vec3<f32>(at.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yzz) * p.zyx);
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = fract(at);
    let ease = part * part * (3.0 - 2.0 * part);
    let near = mix(hash(cell).x, hash(cell + vec2(1.0, 0.0)).x, ease.x);
    let far = mix(hash(cell + vec2(0.0, 1.0)).x, hash(cell + vec2(1.0, 1.0)).x, ease.x);
    return mix(near, far, ease.y);
}

// How far the ring of the drop in this square tips the water, along x and z.
fn ring(at: vec2<f32>, seconds: f32) -> vec2<f32> {
    let cell = floor(at / DROPS_APART);
    let own = hash(cell);
    let turns = seconds * DROPS + own.z * 7.0;
    let age = fract(turns);
    // Another place for each drop.
    let place = hash(cell + floor(turns) % 61.0).xy;
    let away = at - (cell + 0.25 + 0.5 * place) * DROPS_APART;
    let distance = length(away);
    let wave = distance - age * 0.24;
    let height = sin(wave * 90.0) * exp(-wave * wave * 900.0) * (1.0 - age);
    return away / max(distance, 0.01) * height;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = in.world_position.xz;
    let to_eye = view.world_position.xyz - in.world_position.xyz;

    // Water stays longer in some places than in others.
    var cover = water.puddle;
    if water.puddle < 0.5 && water.film > 0.0 {
        let low = noise(place * 0.3) * 0.75 + noise(place * 0.9) * 0.25;
        cover = water.film * smoothstep(0.9 - water.film, 1.7 - water.film, low);
    }
    if water.rain > 0.0 && cover > 0.05 {
        let near = 1.0 - smoothstep(0.4, 1.0, length(to_eye) / RINGS_SEEN);
        if near > 0.0 {
            let tip = ring(place, globals.time)
                + ring(place.yx + 17.3, globals.time * 1.13).yx;
            let strength = near * water.rain * cover * mix(0.2, 0.8, water.puddle);
            pbr_input.N = normalize(pbr_input.N + vec3(tip.x, 0.0, tip.y) * strength);
        }
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // The flatter the look on the water, the more it mirrors. The haze has the colour of the sky.
    // The water keeps some of its own colour: at night the sky is too dark to show a puddle.
    let facing = clamp(dot(pbr_input.N, normalize(to_eye)), 0.0, 1.0);
    let away = 1.0 - facing;
    let mirror = cover * mix(
        0.02 + 0.45 * away * away * away * away,
        0.12 + 0.6 * away * away * away,
        water.puddle,
    );
    let seen = out.color.rgb * (1.0 - 0.7 * mirror) + fog.base_color.rgb * mirror;
    out.color = vec4(seen, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
