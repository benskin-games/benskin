// The water of a puddle: small waves, rings of drops, mud, and the sky with the houses in it. The
// shore is uneven, and shallow water shows the ground. Everything else is the standard material.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{fog, globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Surface {
    // How hard it rains, from 0 to 1.
    rain: f32,
    // How strong the wind is, from 0 to 1.
    wind: f32,
    // 1 for finer waves, clouds and houses in the water, 0 for a weak chip.
    fine: f32,
    unused: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> surface: Surface;

// Width of the square that one drop at a time falls in, in metres.
const DROPS_APART: f32 = 0.7;
// Drops in one square, each second.
const DROPS: f32 = 1.5;
// Beyond this distance, a ring or a small wave is thinner than a pixel.
const DETAIL_SEEN: f32 = 30.0;
// How far the shore moves in and out, as a share of the radius of the puddle.
const UNEVEN: f32 = 0.34;
// The mud that floats in the water. The colour of the material is the one of deep water.
const SILT: vec3<f32> = vec3<f32>(0.3, 0.15, 0.065);

fn hash(at: vec2<f32>) -> vec3<f32> {
    // Small numbers only: the chips of weak phones lose the rest.
    var p = fract(vec3<f32>(at.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yzz) * p.zyx);
}

// Its height, from 0 to 1, then how it tips along x and z.
fn noise(at: vec2<f32>) -> vec3<f32> {
    let cell = floor(at);
    let part = at - cell;
    let ease = part * part * (3.0 - 2.0 * part);
    let tips = 6.0 * part * (1.0 - part);
    let a = hash(cell).x;
    let b = hash(cell + vec2(1.0, 0.0)).x;
    let c = hash(cell + vec2(0.0, 1.0)).x;
    let d = hash(cell + vec2(1.0, 1.0)).x;
    let twist = a - b - c + d;
    return vec3(
        a + (b - a) * ease.x + (c - a) * ease.y + twist * ease.x * ease.y,
        tips * (vec2(b - a, c - a) + twist * ease.yx),
    );
}

// How the wind tips the water, along x and z.
fn waves(at: vec2<f32>, seconds: f32) -> vec2<f32> {
    // The waves are longer along x than along z, as a breeze makes them.
    var tip = noise(at * vec2(1.1, 2.6) + vec2(0.25, 0.4) * seconds).yz * 0.6
        + noise(at.yx * vec2(5.5, 2.4) + vec2(-0.6, 0.35) * seconds).zy * 0.4;
    if surface.fine > 0.5 {
        tip += noise(at * vec2(5.0, 11.0) + vec2(0.7, -1.2) * seconds).yz * 0.2;
    }
    return tip;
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
    let wave = distance - age * 0.3;
    let height = sin(wave * 48.0) * exp(-wave * wave * 260.0) * (1.0 - age);
    return away / max(distance, 0.01) * height;
}

// What the water mirrors in this direction. The haze has the colour of the sky at the horizon.
fn mirrored(ray: vec3<f32>) -> vec3<f32> {
    // At night the sky is so dark that nobody would see the puddle: its water shines a little more.
    let brightness = dot(fog.base_color.rgb, vec3(0.2126, 0.7152, 0.0722));
    let horizon = fog.base_color.rgb * mix(2.6, 1.0, smoothstep(0.0, 0.2, brightness));
    let up = clamp(ray.y, 0.0, 1.0);
    var sky = horizon * mix(vec3(1.0), vec3(0.72, 0.9, 1.15), sqrt(up));
    if surface.fine > 0.5 {
        let clouds = noise(ray.xz / (up + 0.25) * 2.2 + 40.0).x;
        sky = mix(sky, horizon * 1.25, 0.55 * smoothstep(0.45, 0.8, clouds));
        // Houses and trees stand along the street: a dark band above the horizon.
        let roofs = 0.1 + 0.28 * noise(normalize(ray.xz + 0.0001) * 5.0 + 9.0).x;
        sky *= mix(0.45, 1.0, smoothstep(roofs - 0.02, roofs + 0.02, up));
    }
    return sky;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = in.world_position.xz;
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let far = length(to_eye);

    // From the shore, 0, to the middle, 1.
    let shore = noise(place * 0.9).x * 0.75 + noise(place * 2.7).x * 0.25;
    let inside = 1.0 - length(in.uv - 0.5) * 2.0 - UNEVEN * shore;
    if inside < 0.0 {
        discard;
    }
    let depth = smoothstep(0.0, 0.45, inside);
    let edge = smoothstep(0.0, 0.05, inside);

    let near = 1.0 - smoothstep(0.35, 1.0, far / DETAIL_SEEN);
    var tip = vec2(0.0);
    if near > 0.0 {
        tip = waves(place, globals.time) * (0.018 + 0.03 * surface.wind);
        if surface.rain > 0.0 {
            var rings = ring(place, globals.time);
            if surface.fine > 0.5 {
                rings += ring(place.yx + 17.3, globals.time * 1.13).yx;
            }
            tip += rings * 0.3 * surface.rain * (1.0 - smoothstep(0.25, 0.7, far / DETAIL_SEEN));
        }
        // The water at the shore is too shallow for waves.
        tip *= near * mix(0.35, 1.0, depth);
    }
    pbr_input.N = normalize(vec3(-tip.x, 1.0, -tip.y));

    // Mud drifts in long clouds, and there is more of it at the shore.
    let drift = noise(place * vec2(1.1, 0.6) + tip * 2.0 + 0.03 * globals.time).x;
    let mud = clamp(1.05 - 0.75 * depth + 0.9 * (drift - 0.5), 0.0, 1.0);
    let own = mix(pbr_input.material.base_color.rgb, SILT, mud);
    pbr_input.material.base_color = vec4(own, 1.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // The flatter the look on the water, the more it mirrors.
    let eye = to_eye / far;
    let facing = clamp(dot(pbr_input.N, eye), 0.0, 1.0);
    let mirror = 0.16 + 0.76 * pow(1.0 - facing, 3.0);
    let ray = reflect(-eye, pbr_input.N);
    let seen = out.color.rgb * (1.0 - mirror) + mirrored(ray) * mirror;
    // Shallow water shows the ground under it, unless it mirrors.
    let body = mix(0.45, 0.96, depth);
    out.color = vec4(seen, edge * (1.0 - (1.0 - body) * (1.0 - mirror)));
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
