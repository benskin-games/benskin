// The water of the rivers and of the sea. A river is brown and flows. The sea is green, and its waves
// break on the beach. Everything else is the standard material. `water.wesl` draws the puddles.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import benskin::show::street_water::{
    beaten, blurred, glitter, mirror_fits, mirror_place, mirrors, noise, overcast, sky_in, stirred, street_in, waves_reach,
};

struct Surface {
    // How hard it rains, from 0 to 1.
    rain: f32,
    // How strong the wind is, from 0 to 1.
    wind: f32,
    // 1 for finer waves, clouds and houses in the water, 0 for a weak chip.
    fine: f32,
    riders_used: f32,
    riders: array<vec4<f32>, 4>,
    // Width of the square where the water moves, in metres: 0 without one.
    span: f32,
    // 1 when the picture of the mirror is there, else 0, and the height of the water it is for.
    mirrors: f32,
    level: f32,
    unused: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> surface: Surface;
// What a camera under the water sees.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var mirror_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var mirror_sampler: sampler;
// The waves around the player: how the water tips, and what something stirred up.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var waves_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var waves_sampler: sampler;

// Beyond this distance, a small wave is thinner than a pixel, in metres.
const DETAIL_SEEN: f32 = 60.0;
// How fast a river flows, in metres per second.
const FLOWS: f32 = 0.7;
// The small waves of a river move this long with it, then start again where they were, in seconds.
const CARRIED: f32 = 5.0;
// The light that comes back from the water: from shallow and from deep water. Leaves and earth
// colour the rivers of the forest brown.
const RIVER_SHALLOW: vec3<f32> = vec3<f32>(0.27, 0.145, 0.05);
const RIVER_DEEP: vec3<f32> = vec3<f32>(0.17, 0.1, 0.035);
// Mud lies as high as this over the bed beside the bank of a river, in metres, so its water has no
// even edge.
const MUD: f32 = 0.24;
// The sea near Kribi is grey and green, and carries sand.
const SEA_SHALLOW: vec3<f32> = vec3<f32>(0.13, 0.15, 0.12);
const SEA_DEEP: vec3<f32> = vec3<f32>(0.03, 0.075, 0.085);
// How quickly a river hides its bed, per metre. The bank under the water turns away from who stands
// above it, so one would see through it in clear water.
const MURKY: f32 = 7.0;
// The brown water also tints the sky in it.
const TINT: vec3<f32> = vec3<f32>(0.78, 0.62, 0.42);
const FOAM: vec3<f32> = vec3<f32>(0.8, 0.82, 0.8);
// From one breaking wave to the next, in metres, and how many come in each second.
const BREAKERS: f32 = 7.5;
const COMES: f32 = 0.13;

// How the small waves tip the water, along x and z.
fn small_waves(at: vec2<f32>) -> vec2<f32> {
    var tip = noise(at * 1.3).yz * 0.55 + noise(at.yx * 3.1 + 7.0).zy * 0.45;
    if surface.fine > 0.5 {
        tip += noise(at * 7.3 + 3.0).yz * 0.3;
    }
    return tip;
}

// The same, carried by a river. Two copies take turns, so that nobody sees one jump back.
fn carried(at: vec2<f32>, flow: vec2<f32>, seconds: f32) -> vec2<f32> {
    let turn = fract(seconds / CARRIED);
    let other = fract(turn + 0.5);
    let one = small_waves(at - flow * turn * CARRIED);
    let two = small_waves(at + 23.7 - flow * other * CARRIED);
    return mix(one, two, abs(1.0 - 2.0 * turn));
}

// The long waves of the sea. They come from far out, along z, and get steeper near the beach.
fn swell(at: vec2<f32>, out: f32, seconds: f32) -> vec2<f32> {
    let bend = noise(at * 0.021).x * 9.0;
    let long = cos(at.y * 0.42 + bend + seconds * 0.82);
    let short = cos(at.y * 0.97 + at.x * 0.31 + bend * 1.7 + seconds * 1.3);
    let steep = mix(0.022, 0.07, 1.0 - smoothstep(5.0, 26.0, out));
    return vec2(short * 0.012, long * steep + short * 0.016);
}

// The foam of the waves that break, from 0 to 1.
fn surf(at: vec2<f32>, out: f32, seconds: f32) -> f32 {
    let bend = noise(at * 0.06).x * 1.6 + noise(at * 0.23 + 3.0).x * 0.35;
    let along = out / BREAKERS + bend + seconds * COMES;
    // A white front, and lace behind it that dissolves.
    let behind = fract(along);
    let own = noise(vec2(floor(along) * 7.7, at.x * 0.045)).x;
    let front = smoothstep(0.0, 0.05, behind) * (1.0 - smoothstep(0.1, 0.24, behind));
    let lace = (1.0 - smoothstep(0.1, 0.95, behind))
        * smoothstep(0.46, 0.66, noise(at * 1.5 + seconds * 0.1).x * 0.6 + noise(at * 4.3).x * 0.4);
    let breaks = (1.0 - smoothstep(9.0, 21.0, out)) * smoothstep(0.22, 0.5, own + 0.25);
    let grain = 0.65 + 0.35 * noise(at * 9.0).x;
    return clamp((front * grain + lace * 0.7) * breaks, 0.0, 1.0);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = in.world_position.xz;
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let far = length(to_eye);
    let eye = to_eye / far;
    let seconds = globals.time;

    // `banks_view.rs` writes how deep the water is, how far out it is from the beach, and where it
    // flows.
    let out = in.uv.y;
    let salt = smoothstep(-22.0, -2.0, out);
    // Each wave runs up the sand and back.
    let run = salt * (0.09 * sin(seconds * COMES * 6.2831853 + noise(place * 0.06).x * 9.0) - 0.05);
    let bays = noise(place * 0.55 + 5.0).x * 0.55 + noise(place * 1.7).x * 0.3 + noise(place * 6.1).x * 0.15;
    let mud = MUD * smoothstep(0.28, 0.72, bays) * (1.0 - smoothstep(0.2, 0.7, in.uv.x)) * (1.0 - salt);
    let depth = in.uv.x - mud + run * (1.0 - smoothstep(2.0, 9.0, out));
    if depth <= 0.0 {
        discard;
    }

    var pushed = vec3(0.0);
    if surface.span > 0.0 {
        let pixel = textureSampleLevel(waves_picture, waves_sampler, place / surface.span, 0.0);
        pushed = stirred(pixel) * waves_reach(place, surface.span);
    }
    let near = 1.0 - smoothstep(0.3, 1.0, far / DETAIL_SEEN);
    var tip = vec2(0.0);
    var white = 0.0;
    if near > 0.0 {
        let flow = in.uv_b * FLOWS + vec2(0.0, -0.5) * salt;
        tip = carried(place, flow, seconds) * mix(0.07, 0.085, salt) * (1.0 + 0.7 * surface.wind) * near;
        if surface.rain > 0.0 {
            let seen = surface.rain * (1.0 - smoothstep(0.15, 0.45, far / DETAIL_SEEN));
            let beats = beaten(place, seconds, seen, surface.fine);
            tip += beats.xy;
            white = beats.z;
        }
    }
    var foam = 0.0;
    if salt > 0.0 {
        // Far away, many waves lie in one pixel.
        tip += swell(place, out, seconds) * salt * (1.0 - smoothstep(60.0, 260.0, far));
        foam = surf(place, out, seconds) * salt;
        // The thin water that runs up the sand is white at its edge.
        foam = max(foam, salt * (1.0 - smoothstep(0.015, 0.06, depth)) * 0.75);
    }
    tip *= smoothstep(0.0, 0.25, depth);
    tip += pushed.xy;
    // What moves in the water leaves foam for a moment.
    foam = max(foam, smoothstep(0.55, 0.95, noise(place * 11.0 + pushed.xy * 4.0).x * 0.7 + 0.5 * pushed.z)
        * pushed.z * 0.6);
    foam = max(foam, 0.6 * white);
    pbr_input.N = normalize(vec3(-tip.x, 1.0, -tip.y));

    // The way of the light through the water.
    let way = depth / max(eye.y, 0.3);
    let drift = noise(place * vec2(0.35, 0.22) + tip * 2.0 - in.uv_b * 0.2 * seconds).x;
    // Clouds of mud draw long streaks along the river.
    let side = vec2(-in.uv_b.y, in.uv_b.x);
    let on_it = vec2(dot(place, in.uv_b) - FLOWS * seconds, dot(place, side));
    let streaks = noise(on_it * vec2(0.05, 0.42) + tip).x * 0.6 + noise(on_it * vec2(0.16, 1.5)).x * 0.4;
    let river = mix(RIVER_SHALLOW, RIVER_DEEP, smoothstep(0.1, 1.6, depth + (streaks - 0.5) * 1.6))
        * (0.72 + 0.3 * drift + 0.26 * streaks);
    let sea = mix(SEA_SHALLOW, SEA_DEEP, smoothstep(0.3, 3.2, depth + (drift - 0.5) * 0.8));
    // The brown water of a river goes on into the sea.
    let own = mix(river, sea, smoothstep(0.3, 0.75, salt + (drift - 0.5) * 0.4));
    let thick = 1.0 - exp(-way * mix(MURKY, 1.1, salt));
    pbr_input.material.base_color = vec4(mix(own, FOAM, foam), 1.0);
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.9, foam);
    // Mud in the water makes it dull, so a river shows its own colour more than the sky.
    pbr_input.material.reflectance *= mix(0.45, 1.0, salt);
    pbr_input.material.perceptual_roughness = mix(max(pbr_input.material.perceptual_roughness, 0.34),
        pbr_input.material.perceptual_roughness, salt);
    var out_color: FragmentOutput;
    out_color.color = apply_pbr_lighting(pbr_input);

    let mirror = mirrors(dot(pbr_input.N, eye)) * (1.0 - 0.85 * foam) * smoothstep(0.0, 0.12, depth)
        * mix(0.2, 0.62, salt);
    let ray = reflect(-eye, pbr_input.N);
    var above = sky_in(ray);
    // Trees and houses stand on both sides of a river, and only the sky over the sea.
    if surface.fine > 0.5 && salt < 0.5 {
        above = street_in(ray);
    }
    if surface.mirrors > 0.5 {
        let picture = textureSampleLevel(
            mirror_picture, mirror_sampler, mirror_place(in.position.xy, tip, far), 0.0,
        ).rgb;
        let fits = mirror_fits(in.world_position.y, surface.level, far) * (1.0 - 0.7 * salt);
        above = mix(above * overcast(ray, far), picture, fits);
    } else {
        above *= overcast(ray, far);
    }
    above = blurred(above, surface.rain, far);
    // The sea lies wide open: its light changes less from one wave to the next.
    let shine = above * mix(TINT, vec3(1.0), salt) * mix(glitter(eye, pbr_input.N, ray), 1.0, 0.45 * salt);
    // One sees the bed through what is left.
    let covers = 1.0 - (1.0 - max(thick, foam)) * (1.0 - mirror);
    let seen = out_color.color.rgb * (1.0 - mirror) + shine * mirror / max(covers, 0.05);
    out_color.color = vec4(seen, covers);
    out_color.color = main_pass_post_lighting_processing(pbr_input, out_color.color);
    return out_color;
}
