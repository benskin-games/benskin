// The water of the rivers and of the sea. A river is brown and flows. The sea is green, and its waves
// break on the beach. Everything else is the standard material. `water.wesl` draws the puddles.

@if(DULL)
import benskin::show::dull_light::glossy_light;
import benskin::show::haze::developed;
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::apply_pbr_lighting,
    view_transformations::position_world_to_clip,
};
import benskin::show::street_water::{
    beaten, blurred, glitter, hash, mirrors, noise, overcast, sky_in, stirred, street_in, waves_reach,
};

import benskin::show::eddies::{Eddies, behind_posts, fans_out, joins};
import benskin::show::adrift::{LEAF_DRY, LEAF_GREEN, LEAVES_SEEN, leaves};
import benskin::show::still_water::{
    LAKE_DEEP, LAKE_MURKY, LAKE_SHALLOW, LAKE_TINT, breath, fits_far, is_lake, lake_waves, mirrored_far,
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
    // 1 on a graphics card that pays for more, else 0.
    rich: f32,
    eddies: Eddies,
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
// How fast the fastest water flows, in metres per second: in a deep calm river, and in a shallow wild
// one.
const FLOWS: vec2<f32> = vec2<f32>(0.5, 2.1);
// The small waves of a river move this long with it, then start again where they were, in seconds: the
// same two rivers.
const CARRIED: vec2<f32> = vec2<f32>(4.0, 1.4);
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
const TINT: vec3<f32> = vec3<f32>(0.88, 0.79, 0.65);
// A bubble of foam has a square this wide, in metres.
const BUBBLE: f32 = 0.055;
// The water of a brook carries less mud than the large river that it joins: its colour against the
// one of the river.
const BROOK: vec3<f32> = vec3<f32>(0.72, 0.95, 1.15);
const FOAM_ON_RAPIDS: vec3<f32> = vec3<f32>(0.76, 0.71, 0.61);
const FOAM_ON_MUD: vec3<f32> = vec3<f32>(0.62, 0.52, 0.38);
const FOAM: vec3<f32> = vec3<f32>(0.8, 0.82, 0.8);
// From one breaking wave to the next, in metres, and how many come in each second.
const BREAKERS: f32 = 7.5;
const COMES: f32 = 0.13;
// So far out from the beach, in metres, a river starts to take the level of the sea, and so far out it
// has it. `flood.rs` of the rules has it too.
const AT_SEA: vec2<f32> = vec2<f32>(-22.0, -2.0);
// The simple copy from far lies on the ground and never rises. It has this much more for how wild it
// is. `sheet.rs` has it too.
const COPY: f32 = 2.0;
// A flood carries the earth of the fields.
const RIVER_IN_FLOOD: vec3<f32> = vec3<f32>(0.31, 0.155, 0.05);

// How the small waves tip the water, along x and z.
fn small_waves(at: vec2<f32>) -> vec2<f32> {
    var tip = noise(at * 1.3).yz * 0.55 + noise(at.yx * 3.1 + 7.0).zy * 0.45;
    if surface.fine > 0.5 {
        tip += noise(at * 7.3 + 3.0).yz * 0.3;
    }
    return tip;
}

// The same, carried by a river. Two copies take turns, so that nobody sees one jump back.
fn carried(at: vec2<f32>, flow: vec2<f32>, wild: f32, seconds: f32) -> vec2<f32> {
    let lasts = mix(CARRIED.x, CARRIED.y, wild);
    // Not all of the water starts again at the same time, or it would seem to breathe.
    let turn = fract(seconds / lasts + noise(at * 0.13).x * 2.0);
    let other = fract(turn + 0.5);
    let one = small_waves(at - flow * turn * lasts);
    let two = small_waves(at + 23.7 - flow * other * lasts);
    return mix(one, two, abs(1.0 - 2.0 * turn));
}

// How far down the river the water of this place was when the clock started.
fn drifted(place: vec4<f32>, seconds: f32) -> f32 {
    return place.x - 0.8 * mix(FLOWS.x, FLOWS.y, place.w) * seconds;
}

// Where a shallow river rushes over the stones of its bed. The humps of the water stay over their
// stones, and white water runs down from them. How the water tips along the river and aside, then how
// white it is.
fn rapids(place: vec4<f32>, seconds: f32) -> vec3<f32> {
    let sways = 0.16 * noise(place.xy * 0.9 + vec2(-seconds * 1.7, seconds * 0.4)).x;
    let hump = noise(place.xy * vec2(1.0, 1.7) + sways + 40.0);
    let small = noise(place.xy * vec2(2.7, 4.1) + vec2(-seconds * 0.8, sways * 3.0) + 11.0);
    // Between two rapids, a stretch is calmer.
    let stretch = mix(0.25, 1.0, smoothstep(0.32, 0.55, noise(place.xy * vec2(0.12, 0.3) + 70.0).x));
    // White water has long threads that wind, with holes where one sees the brown water.
    let runs = vec2(drifted(place, seconds), place.y + sways);
    let winds = runs.y + 0.5 * noise(runs * vec2(1.1, 2.5) + 3.0).x;
    let thread = 1.0 - abs(noise(vec2(runs.x * 0.8, winds * 5.0)).x * 2.0 - 1.0);
    let fine = 1.0 - abs(noise(vec2(runs.x * 2.3, winds * 11.0) + 5.0).x * 2.0 - 1.0);
    let holes = smoothstep(0.22, 0.6, noise(runs * vec2(13.0, 19.0) + 19.0).x);
    let falls = smoothstep(0.5, 0.85, hump.x);
    let lowest = 0.86 - 0.18 * falls;
    let white = smoothstep(lowest, lowest + 0.18, thread * 0.55 + fine * 0.45) * holes * (0.3 + 0.7 * falls) * stretch;
    return vec3((hump.yz * 0.16 + small.yz * 0.1) * stretch, white) * place.w;
}

// Foam and mud on a river. `place` is how far along the river it is, and how far aside. Each lane of
// water carries its own, so nothing is ever pulled apart. The first number is the foam, the second
// one is how light the water is.
fn carries(place: vec4<f32>, tip: vec2<f32>, pixel: f32, seconds: f32) -> vec2<f32> {
    let way = vec2(drifted(place, seconds), place.y) + tip * 0.4;
    let mud = noise(way * vec2(0.07, 0.5)).x * 0.6 + noise(way * vec2(0.23, 1.7) + 9.0).x * 0.4;
    // Foam gathers in thin lines where fast water passes slow water. It is made of bubbles.
    let edge = smoothstep(0.25, 0.55, abs(place.z)) * (1.0 - smoothstep(0.8, 1.0, abs(place.z)));
    let bends = place.y + (noise(way * vec2(0.09, 0.3) + 31.0).x - 0.5) * 1.6;
    let line = 1.0 - smoothstep(0.0, 0.16, abs(noise(vec2(way.x * 0.05, bends * 0.9)).x - 0.5));
    let patches = smoothstep(0.45, 0.7, noise(way * vec2(0.17, 0.4) + 5.0).x);
    let thick = clamp(line * patches * (0.15 + 0.85 * edge), 0.0, 1.0);
    // Each small square has one bubble or none. From far, one sees only how many there are.
    let square = way / BUBBLE;
    let one = hash(fract(floor(square) / 256.0) * 256.0);
    let from_it = length(fract(square) - 0.3 - 0.4 * one.yz);
    // Fewer than half of the squares have one, of any size: full rows of squares look like a grid.
    let wide = 0.5 + 0.5 * fract(one.x * 61.0);
    let bubble = (1.0 - smoothstep(0.2, 0.34, from_it / wide)) * step(one.x, thick * 0.42);
    // The film between them has holes, or it would look like paint on a road.
    let film = thick * smoothstep(0.3, 0.7, noise(way * vec2(1.1, 5.0) + 13.0).x);
    let foam = mix(max(bubble * 0.8, film * 0.3), film * 0.4, smoothstep(0.25, 0.8, pixel / BUBBLE));
    return vec2(foam, mud);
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

// How much higher than usual the water is, `out` metres from the beach. A lake never rises.
fn risen(out: f32, share: f32) -> f32 {
    return surface.eddies.flood.x * (1.0 - is_lake(share)) * (1.0 - smoothstep(AT_SEA.x, AT_SEA.y, out));
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    let corner = decompress_vertex(packed, packed.instance_index);
    let to_world = mesh_functions::get_world_from_local(packed.instance_index);
    var out: VertexOutput;
    out.world_position = mesh_functions::mesh_position_local_to_world(to_world, vec4(corner.position, 1.0));
    let is_copy = corner.color.w > COPY - 0.5;
    if !is_copy {
        out.world_position.y += risen(corner.uv.y, corner.color.z);
    }
    out.position = position_world_to_clip(out.world_position.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(corner.normal, packed.instance_index);
    out.uv = corner.uv;
    out.uv_b = corner.uv_b;
    out.color = corner.color;
    if is_copy {
        out.color.w -= COPY;
    }
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(packed.instance_index, to_world[3]);
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = in.world_position.xz;
    let to_eye = view.world_position.xyz - in.world_position.xyz;
    let far = length(to_eye);
    let eye = to_eye / far;
    let seconds = globals.time;
    // The clock of the rivers: a flood makes them faster.
    let flowed = seconds + surface.eddies.flood.y;

    // `banks_view.rs` writes how deep the water is, how far out it is from the beach, and where it
    // flows.
    let out = in.uv.y;
    let salt = smoothstep(AT_SEA.x, AT_SEA.y, out);
    let bed = in.uv.x + risen(out, in.color.z);
    let lake = is_lake(in.color.z);
    let pixel = max(length(dpdx(place)), length(dpdy(place)));
    // Each wave runs up the sand and back.
    let run = salt * (0.09 * sin(seconds * COMES * 6.2831853 + noise(place * 0.06).x * 9.0) - 0.05);
    let bays = noise(place * 0.55 + 5.0).x * 0.55 + noise(place * 1.7).x * 0.3 + noise(place * 6.1).x * 0.15;
    let mud = MUD * smoothstep(0.28, 0.72, bays) * (1.0 - smoothstep(0.2, 0.7, bed)) * (1.0 - salt);
    let depth = bed - mud + run * (1.0 - smoothstep(2.0, 9.0, out));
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
    var rapid = 0.0;
    var turned = 0.0;
    let pace = mix(FLOWS.x, FLOWS.y, in.color.w);
    let wild = in.color.w;
    if near > 0.0 {
        let flow = in.uv_b * mix(FLOWS.x, FLOWS.y, wild) * (1.0 + surface.eddies.flood.z) + vec2(0.0, -0.5) * salt;
        // Water boils up from the bed in smooth patches. Between them, fast water is rough.
        let smooth_here = noise(vec2(drifted(in.color, flowed), in.color.y) * vec2(0.22, 0.45) + 17.0).x;
        let rough = mix(0.03, mix(0.07, 0.17, wild), smoothstep(0.35, 0.65, smooth_here) * length(in.uv_b));
        if lake < 1.0 {
            tip = carried(place, flow, wild, seconds) * mix(rough, 0.085, salt) * (1.0 + 0.7 * surface.wind) * near;
        }
        if wild > 0.05 && salt < 1.0 {
            let rushes = rapids(in.color, flowed) * (1.0 - salt);
            let ahead = normalize(in.uv_b + vec2(1e-5, 0.0));
            tip += (ahead * rushes.x + vec2(-ahead.y, ahead.x) * rushes.y) * near;
            rapid = rushes.z;
        }
        if surface.eddies.bridge.w > 0.0 && salt < 1.0 {
            let turns = behind_posts(surface.eddies, place, normalize(in.uv_b + vec2(1e-5, 0.0)), pace, wild, flowed);
            tip += turns.xy * near;
            turned = turns.z * near;
        }
        if surface.rain > 0.0 {
            let seen = surface.rain * (1.0 - smoothstep(0.15, 0.45, far / DETAIL_SEEN));
            let beats = beaten(place, seconds, seen, surface.fine);
            tip += beats.xy;
            white = beats.z;
        }
    }
    var foam = 0.0;
    // The water of a river in the sea.
    var fan = vec2(0.0);
    if salt > 0.0 {
        fan = fans_out(surface.eddies, place, seconds) * vec2(salt, salt * (1.0 - smoothstep(120.0, 320.0, far)));
        // Far away, many waves lie in one pixel.
        tip += swell(place, out, seconds) * salt * (1.0 - smoothstep(60.0, 260.0, far));
        foam = max(surf(place, out, seconds) * salt * (1.0 - 0.5 * fan.x), fan.y * 0.75);
        // The thin water that runs up the sand is white at its edge.
        foam = max(foam, salt * (1.0 - smoothstep(0.015, 0.06, depth)) * 0.75);
    }
    // What the wind does to a lake, and how rough that is beyond what one sees.
    var rough_far = 0.0;
    if lake > 0.0 {
        let waves = lake_waves(place, seconds, breath(place, seconds, surface.wind), pixel);
        tip += waves.xy * lake;
        rough_far = waves.z * lake;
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
    var carried_here = vec2(0.0, 0.5);
    if lake < 1.0 {
        carried_here = mix(carries(in.color, tip, pixel, flowed), carried_here, lake);
    }
    let streaks = carried_here.y;
    let calm = mix(RIVER_SHALLOW, RIVER_DEEP, smoothstep(0.1, 1.6, depth + (streaks - 0.5) * 1.6));
    let river = mix(calm, RIVER_IN_FLOOD, 0.7 * surface.eddies.flood.w)
        * (0.62 + 0.24 * drift + 0.5 * streaks) * clamp(1.0 + 4.0 * dot(tip, in.uv_b), 0.5, 1.6);
    let joined = joins(surface.eddies, place, in.color, pace, flowed);
    let two_rivers = mix(river, river * BROOK, joined.x * (1.0 - surface.eddies.flood.w));
    turned = max(turned, joined.y * near);
    // The mirror brings light of its own, so calm brown water is darker.
    let dark = mix(0.55, 1.0, max(wild, surface.eddies.flood.w));
    let still = mix(LAKE_SHALLOW, LAKE_DEEP, smoothstep(0.1, 1.5, depth)) * (0.9 + 0.2 * drift);
    let sea = mix(SEA_SHALLOW, SEA_DEEP, smoothstep(0.3, 3.2, depth + (drift - 0.5) * 0.8));
    // The brown water of a river goes on into the sea.
    let own = mix(mix(two_rivers * dark, still, lake), sea, smoothstep(0.3, 0.75, salt + (drift - 0.5) * 0.4) * (1.0 - 0.9 * fan.x));
    let clear = salt * (1.0 - fan.x);
    let thick = 1.0 - exp(-way * mix(mix(MURKY, LAKE_MURKY, lake), 1.1, clear));
    var colour = mix(own, FOAM, foam);
    let floats = carried_here.x * (1.0 - 0.8 * wild) * (1.0 - salt) * smoothstep(0.02, 0.2, depth) * (1.0 - smoothstep(40.0, 130.0, far));
    colour = mix(colour, FOAM_ON_MUD, floats * 0.7);
    foam = max(foam, floats * 0.6);
    let rushes = rapid * smoothstep(0.02, 0.12, depth);
    colour = mix(colour, FOAM_ON_RAPIDS, rushes * 0.85);
    foam = max(foam, rushes * 0.8);
    let turns = turned * (1.0 - salt) * smoothstep(0.02, 0.2, depth);
    colour = mix(colour, FOAM_ON_MUD, turns * 0.8);
    foam = max(foam, turns * 0.7);
    if surface.fine > 0.5 && far < LEAVES_SEEN && salt < 0.5 {
        let leaf = leaves(in.color, pace, flowed);
        let shown = leaf.x * smoothstep(0.03, 0.08, depth) * (1.0 - smoothstep(0.6, 1.0, far / LEAVES_SEEN));
        colour = mix(colour, mix(LEAF_GREEN, LEAF_DRY, smoothstep(0.35, 0.5, leaf.y * 2.5)), shown);
        foam = max(foam, shown);
    }
    pbr_input.material.base_color = vec4(colour, 1.0);
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.9, foam);
    // Mud in the water makes it dull, so a river shows its own colour more than the sky.
    pbr_input.material.reflectance *= mix(0.3, 1.0, clear);
    pbr_input.material.perceptual_roughness = mix(max(pbr_input.material.perceptual_roughness, 0.34),
        pbr_input.material.perceptual_roughness, max(salt, lake));
    var out_color: FragmentOutput;
@if(DULL)
    out_color.color = glossy_light(pbr_input);
@if(!DULL)
    out_color.color = apply_pbr_lighting(pbr_input);

    // Rough water never lies quite flat to the eye. A calm river mirrors more than a wild one.
    var mirror = mirrors(dot(pbr_input.N, eye) + 0.8 * rough_far) * (1.0 - 0.85 * foam) * smoothstep(0.0, 0.12, depth)
        * mix(mix(mix(0.85, 0.3, wild), 0.95, lake), 0.62, salt * (1.0 - 0.6 * fan.x));
@if(DULL)
    mirror *= mix(0.75, 1.0, salt);
    let ray = reflect(-eye, pbr_input.N);
    var above = sky_in(ray);
    // Trees and houses stand on both sides of a river, and only the sky over the sea.
    if surface.fine > 0.5 && salt < 0.5 {
        above = street_in(ray);
    }
    if surface.mirrors > 0.5 {
        let picture = mirrored_far(mirror_picture, mirror_sampler, in.position.xy, tip, rough_far, surface.rich);
        let fits = fits_far(in.world_position.y, surface.level, far) * (1.0 - 0.7 * salt);
        above = mix(above * overcast(ray, far), picture, fits);
    } else {
        above *= overcast(ray, far);
    }
@if(DULL)
    // Without a picture, the pale light of the horizon would make all of it white.
    above *= mix(vec3(0.5, 0.63, 0.72), vec3(1.0), salt);
    above = blurred(above, surface.rain, far);
    // The sea lies wide open: its light changes less from one wave to the next.
    let shine = above * mix(mix(TINT, LAKE_TINT, lake), vec3(1.0), clear) * mix(glitter(eye, pbr_input.N, ray), 1.0, max(0.45 * salt, 0.75 * lake));
    // One sees the bed through what is left.
    let covers = 1.0 - (1.0 - max(thick, foam)) * (1.0 - mirror);
    let seen = out_color.color.rgb * (1.0 - mirror) + shine * mirror / max(covers, 0.05);
    out_color.color = vec4(seen, covers);
    out_color.color = developed(out_color.color, pbr_input.world_position.xyz);
    return out_color;
}
