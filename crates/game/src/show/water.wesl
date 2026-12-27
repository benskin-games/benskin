// The water of a puddle: small waves, rings of drops, mud, and the sky with the houses in it. The
// shore is uneven, and shallow water shows the ground. Everything else is the standard material.

import benskin::show::country::in_the_country;
@if(DULL)
import benskin::show::dull_light::glossy_light;
import benskin::show::haze::developed;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::apply_pbr_lighting,
};
import benskin::show::street_water::{
    beaten, blown, blurred, glitter, mirror_fits, mirror_place, mirrors, noise, overcast, sky_in, spatter, stirred, street_in,
    through_the_clouds, waves_reach,
};

struct Surface {
    // How hard it rains, from 0 to 1.
    rain: f32,
    // How strong the wind is, from 0 to 1.
    wind: f32,
    // 1 for finer waves, clouds and houses in the water, 0 for a weak chip.
    fine: f32,
    // How many of the riders below are used.
    riders_used: f32,
    // Where a rider is close to the water.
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

// The clothes of a rider and the bike, in the simple water.
const RIDER: vec3<f32> = vec3<f32>(0.03, 0.035, 0.05);

// Beyond this distance, a ring or a small wave is thinner than a pixel.
const DETAIL_SEEN: f32 = 30.0;
// How far the shore moves in and out, as a share of the radius of the puddle.
const UNEVEN: f32 = 0.44;
// Rain washes earth into the water. This light comes back from the grains in it: from deep water,
// and from the milky water at the shore.
const DEEP: vec3<f32> = vec3<f32>(0.012, 0.013, 0.01);
const SILT: vec3<f32> = vec3<f32>(0.05, 0.036, 0.02);

// How the wind tips the water, along x and z.
fn waves(at: vec2<f32>, seconds: f32) -> vec2<f32> {
    var tip = noise(at * vec2(1.7, 2.3) + vec2(0.25, 0.4) * seconds).yz * 0.6
        + noise(at.yx * vec2(4.6, 3.6) + vec2(-0.6, 0.35) * seconds).zy * 0.4;
    if surface.fine > 0.5 {
        tip += noise(at * vec2(8.0, 10.0) + vec2(0.7, -1.2) * seconds).yz * 0.3;
    }
    return tip;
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

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let on_the_map = in.world_position.xz;
    let place = in_the_country(on_the_map);
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    // `water.rs` packs the square root of the colour of the soaked earth, and how clear the water is.
    let own_earth = unpack4x8unorm(get_tag(in.instance_index));
    let earth = own_earth.rgb * own_earth.rgb;
    let clear = own_earth.a;
    let far = length(to_eye);

    // From the shore, 0, to the middle, 1. The shore has bays and tongues of land.
    let bend = noise(place * 0.75 + 5.0).yz * 0.05;
    let shore = noise(place * 0.8).x * 0.6 + noise(place * 2.3).x * 0.28 + noise(place * 7.0).x * 0.12;
    let inside = 1.0 - length(in.uv - 0.5 + bend) * 2.0 - UNEVEN * shore;
    if inside < 0.0 {
        discard;
    }
    // Wet earth lies around the water, and the water gets deeper without a step.
    let blur = max(fwidth(inside), 0.004);
    let covered = smoothstep(0.1 - blur, 0.1 + blur, inside);
    let depth = smoothstep(0.1, 0.5, inside);

    var pushed = vec3(0.0);
    if surface.span > 0.0 {
        let pixel = textureSampleLevel(waves_picture, waves_sampler, on_the_map / surface.span, 0.0);
        pushed = stirred(pixel) * waves_reach(on_the_map, surface.span);
    }
    let near = 1.0 - smoothstep(0.35, 1.0, far / DETAIL_SEEN);
    var tip = vec2(0.0);
    var white = 0.0;
    if near > 0.0 {
        tip = waves(place, globals.time) * (0.045 + 0.05 * surface.wind);
        if surface.wind > 0.0 {
            tip += blown(place, globals.time, surface.wind, surface.fine);
        }
        if surface.rain > 0.0 {
            let seen = surface.rain * (1.0 - smoothstep(0.35, 0.9, far / DETAIL_SEEN));
            let beats = beaten(place, globals.time, seen, surface.fine);
            tip += beats.xy;
            white = beats.z * covered;
        }
        // The water at the shore is too shallow for waves.
        tip *= near * mix(0.35, 1.0, depth);
    }
    tip += pushed.xy;
    pbr_input.N = normalize(vec3(-tip.x, 1.0, -tip.y));

    // Mud drifts in long clouds, and there is more of it at the shore.
    let drift = noise(place * vec2(1.1, 0.6) + tip * 2.0 + 0.03 * globals.time).x * 0.7
        + noise(place * vec2(3.1, 2.2) - 0.05 * globals.time).x * 0.3;
    let cloudy = 1.0 - clear;
    let mud = clamp(1.0 - 0.8 * depth + 1.1 * (drift - 0.5), 0.0, 1.0) * mix(0.45, 1.0, cloudy)
        + 0.35 * surface.rain * drift;
    // A wheel stirs the mud up, and leaves foam for a moment.
    let foam = smoothstep(0.55, 0.95, noise(place * 11.0 + pushed.xy * 4.0).x * 0.7 + 0.5 * pushed.z)
        * pushed.z;
    var own = mix(earth * 0.45 + DEEP, earth * 1.15 + SILT, clamp(mud + 0.5 * pushed.z * (0.5 + drift), 0.0, 1.0));
    own = mix(own, earth * 1.5 + vec3(0.4, 0.38, 0.33), foam * 0.6);
    // Shallow water shows the soaked ground under it.
    let bottom = earth * (0.45 + 0.5 * noise(place * 6.0 + tip * 1.5).x);
    let thick = clamp(mix(0.12, 0.95, depth) + 0.35 * cloudy * depth + foam, 0.0, 1.0);
    pbr_input.material.base_color = vec4(mix(bottom, own, thick * covered), 1.0);
    var out: FragmentOutput;
    pbr_input.material.reflectance *= through_the_clouds(surface.rain);
@if(DULL)
    out.color = glossy_light(pbr_input);
@if(!DULL)
    out.color = apply_pbr_lighting(pbr_input);

    let eye = to_eye / far;
    let mirror = mirrors(dot(pbr_input.N, eye)) * (1.0 - 0.6 * foam) * covered
        * mix(0.45, 1.0, smoothstep(0.0, 0.5, depth));
    let ray = reflect(-eye, pbr_input.N);
    var above = sky_in(ray);
    if surface.fine > 0.5 {
        above = street_in(ray);
    }
    if surface.mirrors > 0.5 {
        let picture = textureSampleLevel(
            mirror_picture, mirror_sampler, mirror_place(in.position.xy, tip, far), 0.0,
        ).rgb;
        let fits = mirror_fits(in.world_position.y, surface.level, far);
        // The picture has the clouds of the sky, so only the water beside it needs others.
        above = mix(above * overcast(ray, far), picture, fits);
    } else {
        above = mix(above, RIDER, 0.85 * rider_in(ray, in.world_position.xyz));
        above *= overcast(ray, far);
    }
    above = blurred(above, surface.rain, far);
    var seen = out.color.rgb * (1.0 - mirror) + above * glitter(eye, pbr_input.N, ray) * mirror;
    seen = mix(seen, spatter(), 0.7 * white);
    // The soaked earth fades into the ground, or into the water in the ruts around it.
    out.color = vec4(seen, max(0.4 * smoothstep(0.03, 0.1, inside), covered));
    out.color = developed(out.color, pbr_input.world_position.xyz);
    return out;
}
