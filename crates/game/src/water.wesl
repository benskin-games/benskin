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
    // 1 when the picture of the mirror is there, else 0, and the height of the water it is for.
    mirrors: f32,
    level: f32,
    // How many of the rings and of the riders below are used.
    rings_used: f32,
    riders_used: f32,
    unused: f32,
    // Where a wheel pushed the water, along x and z, how many seconds ago, and how hard.
    rings: array<vec4<f32>, 16>,
    // Where a rider is close to the water.
    riders: array<vec4<f32>, 4>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> surface: Surface;
// What a camera under the water sees.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var mirror_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var mirror_sampler: sampler;

// Seconds until the ring of a push is flat again.
const RING_LIFE: f32 = 2.4;
// Beyond this distance, the water mirrors only the sky, in metres.
const MIRRORS_UNTIL: f32 = 32.0;
// The clothes of a rider and the bike, in the simple water.
const RIDER: vec3<f32> = vec3<f32>(0.03, 0.035, 0.05);

// Width of the square that one drop at a time falls in, in metres.
const DROPS_APART: f32 = 0.7;
// Drops in one square, each second.
const DROPS: f32 = 1.5;
// Beyond this distance, a ring or a small wave is thinner than a pixel.
const DETAIL_SEEN: f32 = 30.0;
// How far the shore moves in and out, as a share of the radius of the puddle.
const UNEVEN: f32 = 0.34;
// The mud that floats in the water. The colour of the material is the one of deep water.
const SILT: vec3<f32> = vec3<f32>(0.21, 0.1, 0.042);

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
    var tip = noise(at * vec2(1.7, 2.3) + vec2(0.25, 0.4) * seconds).yz * 0.6
        + noise(at.yx * vec2(4.6, 3.6) + vec2(-0.6, 0.35) * seconds).zy * 0.4;
    if surface.fine > 0.5 {
        tip += noise(at * vec2(8.0, 10.0) + vec2(0.7, -1.2) * seconds).yz * 0.2;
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

// What the wheels did to the water here: how it tips along x and z, and how much it foams.
fn wake(at: vec2<f32>) -> vec3<f32> {
    var tip = vec2(0.0);
    var foam = 0.0;
    for (var i = 0; i < i32(surface.rings_used); i++) {
        let push = surface.rings[i];
        let away = at - push.xy;
        let distance = length(away);
        let left = 1.0 - push.z / RING_LIFE;
        let wave = distance - 0.15 - push.z * 1.25;
        let height = cos(wave * 9.0) * exp(-wave * wave * 6.0) * left * left * push.w;
        tip += away / max(distance, 0.05) * height;
        foam += push.w * push.w * exp(-distance * distance * 7.0) * max(1.0 - push.z * 1.1, 0.0);
    }
    return vec3(tip, min(foam, 1.0));
}

// How much of a rider the simple water mirrors in this direction, from 0 to 1.
fn rider_in(ray: vec3<f32>, at: vec3<f32>) -> f32 {
    var most = 0.0;
    let flat_way = max(dot(ray.xz, ray.xz), 0.0001);
    for (var i = 0; i < i32(surface.riders_used); i++) {
        let towards = surface.riders[i].xz - at.xz;
        let steps = dot(towards, ray.xz) / flat_way;
        let miss = length(towards - ray.xz * steps);
        let height = steps * ray.y + at.y - surface.riders[i].y;
        // The body of the bike is wider than the one on it, and the head is narrow.
        let half_width = mix(0.34, 0.16, smoothstep(0.75, 1.15, height));
        let body = (1.0 - smoothstep(half_width - 0.1, half_width + 0.06, miss))
            * (1.0 - smoothstep(1.05, 1.2, height)) * step(0.0, steps);
        most = max(most, body);
    }
    return most;
}

// What the water mirrors in this direction. The haze has the colour of the sky at the horizon.
fn mirrored(ray: vec3<f32>) -> vec3<f32> {
    // At night the sky is so dark that nobody would see the puddle: its water shines a little more.
    let brightness = dot(fog.base_color.rgb, vec3(0.2126, 0.7152, 0.0722));
    let horizon = fog.base_color.rgb * mix(4.5, 1.0, smoothstep(0.0, 0.2, brightness));
    let up = clamp(ray.y, 0.0, 1.0);
    var sky = horizon * mix(vec3(1.0), vec3(0.5, 0.72, 1.05), sqrt(up));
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

    let pushed = wake(place);
    let near = 1.0 - smoothstep(0.35, 1.0, far / DETAIL_SEEN);
    var tip = vec2(0.0);
    if near > 0.0 {
        tip = waves(place, globals.time) * (0.035 + 0.04 * surface.wind);
        if surface.rain > 0.0 {
            var rings = ring(place, globals.time);
            if surface.fine > 0.5 {
                rings += ring(place.yx + 17.3, globals.time * 1.13).yx;
            }
            tip += rings * 0.6 * surface.rain * (1.0 - smoothstep(0.25, 0.7, far / DETAIL_SEEN));
        }
        // The water at the shore is too shallow for waves.
        tip *= near * mix(0.35, 1.0, depth);
    }
    tip += pushed.xy * 0.24 * mix(0.5, 1.0, depth);
    pbr_input.N = normalize(vec3(-tip.x, 1.0, -tip.y));

    // Mud drifts in long clouds, and there is more of it at the shore.
    let drift = noise(place * vec2(1.1, 0.6) + tip * 2.0 + 0.03 * globals.time).x;
    let mud = clamp(1.05 - 0.75 * depth + 0.9 * (drift - 0.5), 0.0, 1.0);
    // A wheel stirs the mud up, and leaves foam for a moment.
    let foam = pushed.z * smoothstep(0.35, 0.75, noise(place * 9.0 + tip * 3.0).x + 0.35 * pushed.z);
    var own = mix(pbr_input.material.base_color.rgb, SILT, clamp(mud + 0.6 * pushed.z, 0.0, 1.0));
    own = mix(own, vec3(0.75, 0.66, 0.56), foam * 0.8);
    pbr_input.material.base_color = vec4(own, 1.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // The flatter the look on the water, the more it mirrors.
    let eye = to_eye / far;
    let facing = clamp(dot(pbr_input.N, eye), 0.0, 1.0);
    var mirror = 0.12 + 0.82 * pow(1.0 - facing, 2.6);
    mirror *= 1.0 - 0.7 * foam;
    let ray = reflect(-eye, pbr_input.N);
    var above = mirrored(ray);
    if surface.mirrors > 0.5 {
        // The waves move the picture, more where the water is close.
        let shift = clamp(tip * vec2(0.25, 0.4), vec2(-0.05), vec2(0.05)) / (1.0 + 0.12 * far);
        let moved = in.position.xy / view.viewport.zw + shift;
        let picture = textureSampleLevel(mirror_picture, mirror_sampler, clamp(moved, vec2(0.002), vec2(0.998)), 0.0).rgb;
        // The picture is right for one height of the water only.
        let fits = (1.0 - smoothstep(0.7, 1.0, far / MIRRORS_UNTIL))
            * (1.0 - smoothstep(0.25, 0.7, abs(in.world_position.y - surface.level)));
        // A wave that tips away shows another part of the sky, darker or brighter.
        let calm = reflect(-eye, vec3(0.0, 1.0, 0.0)).y;
        let waves = clamp(1.0 + 1.6 * (calm - ray.y), 0.6, 1.5);
        above = mix(above, picture * waves, fits);
    } else {
        above = mix(above, RIDER, 0.85 * rider_in(ray, in.world_position.xyz));
    }
    let seen = out.color.rgb * (1.0 - mirror) + above * mirror;
    // Shallow water shows the ground under it, unless it mirrors.
    let body = mix(0.45, 0.96, depth);
    out.color = vec4(seen, edge * (1.0 - (1.0 - body) * (1.0 - mirror)));
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
