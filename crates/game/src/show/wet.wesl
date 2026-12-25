// The ground, and the water on it. The ground is asphalt, dust, red earth and the wet earth of a
// hole, with stones, cracks, stains and old paint. On a wet street, brown water stands in the ruts
// of the wheels and in small hollows, and mirrors the sky. Everything else is the standard
// material. `water.wesl` draws the puddles.

import benskin::show::beams::{Beams, gleaming, streak, thrown};
import benskin::show::street_water::{
    glitter, mirror_fits, mirror_place, mirrors, noise, overcast, ring, sky_in, stirred, waves_reach,
};
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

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
    unused: vec2<f32>,
    dust: vec4<f32>,
    asphalt: vec4<f32>,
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
// What covers each metre of the map. `ground_look.rs` makes these pictures.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var cover_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var cover_sampler: sampler;
// Stains in red, stones in green, cracks in blue and sand in alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var grain_sampler: sampler;
// The waves around the player, and what a camera under the water sees.
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var waves_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var waves_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var mirror_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var mirror_sampler: sampler;
// The place across the nearest road, from one side to the other, then the turn of the dashes along
// it as a cosine and a sine, then the grass.
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var lanes: texture_2d<f32>;
// How much of each kind of earth lies where.
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var soil_map: texture_2d<f32>;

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
// Beyond this distance, a ring is thinner than a pixel.
const RINGS_SEEN: f32 = 22.0;

// How much of a pixel a line covers, when its middle is `away` metres from here.
fn line(away: f32, pixel: f32) -> f32 {
    let half = max(LINE, pixel * 0.5);
    return (1.0 - smoothstep(half - pixel * 0.5, half + pixel * 0.5, abs(away))) * LINE / half;
}

// The colour of the ground at `place`, and how many metres its grain stands up. `wet` is how wet the earth of a hole is, or -1 where a
// speed bump was painted. `worn` is how much cars wore a rut.
fn ground(place: vec2<f32>, wet: f32, worn: f32) -> vec4<f32> {
    let on_the_map = (place - water.cover_from + 0.5) / water.cover_size;
    let cover = textureSample(cover_map, cover_sampler, on_the_map);
    let lane = textureSample(lanes, cover_sampler, on_the_map);
    let inside = cover.r * 4.0 - 2.0;
    let across = cover.b * 8.0;
    let kept = cover.a;
    let grass = lane.a;
    let fine = textureSample(grain, grain_sampler, place / FINE);
    // Turned, so that the repeats of one do not lie on those of the other.
    let turned = vec2(place.x * 0.8 - place.y * 0.6, place.x * 0.6 + place.y * 0.8);
    let wide = textureSample(grain, grain_sampler, turned / WIDE);
    let broad = textureSample(grain, grain_sampler, turned.yx / BROAD);
    // Thin streaks along the road, where wheels passed. They are the same on both sides.
    let streak = textureSample(grain, grain_sampler, vec2(across / 1.9, (place.x + place.y) / 23.0));
    let wheels = (streak.r - 0.5) * (1.0 - smoothstep(2.6, 4.4, across + (wide.r - 0.5) * 1.5));

    let near = 1.0 - smoothstep(0.012, 0.05, max(fwidth(place.x), fwidth(place.y)));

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
    color *= 1.0 + (wide.r - 0.5) * 0.22 + lumps + (fine.a - 0.5) * mix(0.16, 0.26, soft);
    var height = lumps * 0.03 + (wide.r - 0.5) * 0.05 * soft;

    // Pebbles roll out of the tracks and lie together. Stones as large as a fist stick out.
    let gather = smoothstep(0.35, 0.65, wide.r * 0.55 + broad.r * 0.45) * (1.0 - 0.85 * packed);
    let pebbles = smoothstep(0.08, 0.2, fine.g) * loose.a * (0.2 + 0.8 * gather);
    let rocks = smoothstep(0.1, 0.16, wide.g) * firm.a * (1.0 - packed) * step(0.45, broad.r + firm.a * 0.2);
    let shown = max(pebbles, rocks);
    color = mix(color, stone.rgb * (0.65 + 0.7 * fine.r + 0.3 * (fine.a - 0.5)), shown * 0.8);
    height += pebbles * fine.g * 0.02 + rocks * sqrt(wide.g) * 0.05;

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
    // It has the colour of the earth it came from, bleached.
    let washed = mix(loose.rgb, water.sand.rgb, 0.4) * (0.92 + 0.16 * fine.a) * shade;
    color = mix(color, washed, drift * 0.7);
    // Grass: thick in the middle of a patch, and single tufts at its border. The sun dries some.
    let tufts = grass + (wide.r - 0.5) * 0.9 + (fine.r - 0.5) * 0.5 + (fine.a - 0.5) * 0.25;
    let green = smoothstep(0.42, 0.62, tufts) * step(0.01, grass);
    let blades = 0.62 + 0.5 * fine.a + (fine.r - 0.5) * 0.7;
    let dry = smoothstep(0.35, 0.7, broad.r * 0.6 + wide.r * 0.4) * 0.6;
    let leaves = mix(water.grass.rgb, water.dust.rgb * vec3(0.85, 0.95, 0.6), dry) * blades * shade;
    color = mix(color, leaves, green * 0.88);
    height *= 1.0 - green;
    drinks = mix(drinks, GRASS_DRINKS, green);
    sticks *= 1.0 - green;

    // Asphalt: the edge breaks off, more on a road that nobody cares for.
    let ragged = (wide.r - 0.5) * mix(1.5, 0.45, kept) + (fine.r - 0.5) * mix(0.5, 0.25, kept);
    let edge = inside + ragged;
    let blur = max(fwidth(edge), 0.02);
    let pixel = fwidth(across) + 0.001;
    let paved = smoothstep(-blur, blur, edge);
    if paved > 0.0 {
        var tar = water.asphalt.rgb;
        tar *= 1.0 + (wide.r - 0.5) * 0.4 + (fine.a - 0.5) * 0.35 + (broad.r - 0.5) * 0.3 + wheels * 0.5;
        // Light stones show in old asphalt.
        tar += vec3(0.05, 0.048, 0.045) * smoothstep(0.1, 0.5, fine.g);
        // Someone filled some holes with fresh tar.
        let mended = smoothstep(0.66, 0.68, broad.r) * mix(1.0, 0.4, kept);
        tar *= 1.0 - 0.35 * mended;
        // It cracks in some places first.
        let old = smoothstep(0.62, 0.38, broad.r + (wide.r - 0.5) * 0.4 + 0.12 * kept);
        tar *= 1.0 - wide.b * old * mix(0.75, 0.6, kept);
        // Old paint, which the wheels wear off.
        let turn = atan2(lane.b - 0.5, lane.g - 0.5) / 6.2831853;
        let dash = step(abs(turn), 0.2);
        // Only the signed place is exact in the middle: `across` turns around between two texels.
        let middle = line((lane.r * 2.0 - 1.0) * BESIDE_THE_MIDDLE, pixel) * dash;
        let lines = max(middle, line(across - SIDE_LINE, pixel));
        let left = smoothstep(0.32, 0.55, wide.r * 0.6 + fine.r * 0.25 + fine.a * 0.15);
        tar = mix(tar, water.paint.rgb, lines * left * kept * 0.85);
        // The dust of the place lies along the edges, and the rim is dark where the asphalt broke.
        let dusty = (1.0 - smoothstep(0.0, 1.3, edge + (broad.r - 0.5))) * (0.35 + 0.5 * wide.r);
        tar = mix(tar, mix(firm.rgb, loose.rgb, 0.5), dusty * mix(0.45, 0.75, kept));
        let rim = 1.0 - smoothstep(0.0, 0.07 + blur, edge);
        tar *= 1.0 - 0.5 * rim * mix(1.0, 0.4, kept);
        color = mix(color, tar * shade, paved);
        drinks = mix(drinks, TAR_DRINKS, paved);
        sticks *= 1.0 - paved;
        // Its edge stands above the earth.
        height = mix(height, 0.03 + smoothstep(0.1, 0.5, fine.g) * 0.003 - wide.b * old * 0.008, paved);
    }

    let soaked = smoothstep(0.35, 0.65, wet + (wide.r - 0.5) * 0.5 + (fine.r - 0.5) * 0.2);
    let brush = -wet * smoothstep(0.3, 0.42, wide.r * 0.5 + fine.r * 0.35 + fine.a * 0.15);
    color = mix(color, water.paint.rgb * (0.85 + 0.3 * wide.r) * shade, clamp(brush, 0.0, 1.0) * 0.9);
    return vec4(mix(color, soup, soaked), height * near * (1.0 - soaked));
}

// No grain is steeper than this.
const STEEPEST: f32 = 0.25;

// The direction of the ground, tipped by the height of its grain.
fn tipped(normal: vec3<f32>, place: vec3<f32>, height: f32) -> vec3<f32> {
    let right = dpdx(place);
    let down = dpdy(place);
    let one = cross(down, normal);
    let other = cross(normal, right);
    let size = dot(right, one);
    let slope = sign(size) * (dpdx(height) * one + dpdy(height) * other);
    // Two pixels next to each other can lie on two stones.
    let steep = slope / max(abs(size), 1e-9);
    let much = length(steep);
    return normalize(normal - steep * (STEEPEST / max(much, STEEPEST)));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = in.world_position.xz;
    // A step of `place` between two pixels decides how fine the grain is, so this is no branch.
    let earth = ground(place, in.uv.x, in.uv.y);
    pbr_input.N = tipped(pbr_input.N, in.world_position.xyz, earth.a);
    let bare = earth.rgb;
    if water.cover_size.x > 0.0 {
        pbr_input.material.base_color = vec4(
            pbr_input.material.base_color.rgb * bare, pbr_input.material.base_color.a,
        );
    }
    let to_eye = view.world_position.xyz - in.world_position.xyz;

    let far = length(to_eye);
    let eye = to_eye / far;

    // Water stands where the ground is low: in the ruts of the wheels, and in small hollows. The
    // more it rains and the less the ground drinks, the higher it stands.
    var stands = 0.0;
    var damp = 0.0;
    if water.film > 0.0 {
        let low = noise(place * vec2(0.3, 0.17)).x * 0.62 + noise(place * 1.1).x * 0.24
            + noise(place * 4.1).x * 0.11 + noise(place * 13.0).x * 0.03 + in.uv.y * 0.16
            - sticks * 0.03;
        // Sand drinks the rain until almost nothing stands. On clay it has nowhere to go.
        let level = 1.0 - water.film * mix(0.5, 0.12, smoothstep(0.0, 1.0, drinks));
        // Far away, a pixel is wider than the shore.
        let blur = 0.012 + 0.0016 * far;
        stands = smoothstep(level - blur, level + blur, low);
        damp = water.film * smoothstep(level - 0.2, level, low) * (1.0 - 0.7 * drinks);
        // A skin of water makes clay slick between the puddles. Wet sand is dark and dull.
        damp = max(damp, water.film * (1.0 - smoothstep(0.05, 0.5, drinks)) * 0.75);
        let dull = water.film * smoothstep(0.45, 0.9, drinks) * (1.0 - stands);
        pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.95, dull);
        pbr_input.material.reflectance *= 1.0 - 0.8 * dull;
    }
    var tip = vec2(0.0);
    if stands > 0.0 {
        tip = noise(place * 5.0 + 0.5 * globals.time).yz * 0.012;
        var pushed = vec3(0.0);
        if water.span > 0.0 {
            let pixel = textureSampleLevel(waves_picture, waves_sampler, place / water.span, 0.0);
            pushed = stirred(pixel) * waves_reach(place, water.span);
        }
        tip += pushed.xy;
        let near = 1.0 - smoothstep(0.4, 1.0, far / RINGS_SEEN);
        if near * water.rain > 0.0 {
            tip += (ring(place, globals.time) + ring(place.yx + 17.3, globals.time * 1.13).yx)
                * 0.3 * near * water.rain;
        }
        pbr_input.N = normalize(mix(pbr_input.N, vec3(-tip.x, 1.0, -tip.y), stands));
        let brown = mix(pbr_input.material.base_color.rgb, silt, 0.6) * (0.6 + 0.6 * pushed.z);
        pbr_input.material.base_color = vec4(
            mix(pbr_input.material.base_color.rgb, brown, stands), pbr_input.material.base_color.a,
        );
    }
    pbr_input.material.perceptual_roughness *= 1.0 - 0.35 * damp;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    let mirror = mirrors(dot(pbr_input.N, eye)) * max(stands, 0.12 * damp);
    let ray = reflect(-eye, pbr_input.N);
    var lamps = vec3(0.0);
    var streaks = vec3(0.0);
    for (var number = 0; number < i32(water.beams.used.x); number++) {
        let beam = water.beams.all[number];
        lamps += beam.color.rgb * thrown(beam, in.world_position.xyz, pbr_input.N);
        if damp > 0.0 {
            streaks += beam.color.rgb * streak(beam, in.world_position.xyz, ray);
        }
    }
    if damp > 0.0 {
        for (var number = 0; number < i32(water.beams.used.y); number++) {
            let gleam = water.beams.gleams[number];
            streaks += gleam.color.rgb * gleaming(gleam, in.world_position.xyz, ray);
        }
    }
    // Where the light of several lamps meets, the road never turns white.
    lamps /= 1.0 + 0.25 * lamps;
    out.color += vec4(pbr_input.material.base_color.rgb * lamps, 0.0);
    var above = sky_in(ray);
    if stands > 0.0 {
        above *= overcast(ray, far);
    }
    // The picture has the clouds of the sky, so only the water beside it needs others.
    if water.mirrors > 0.5 && stands > 0.0 {
        let picture = textureSampleLevel(
            mirror_picture, mirror_sampler, mirror_place(in.position.xy, tip, far), 0.0,
        ).rgb;
        above = mix(above, picture, mirror_fits(in.world_position.y, water.level, far));
    }
    out.color = vec4(mix(out.color.rgb, above * glitter(eye, pbr_input.N, ray), mirror), out.color.a);
    out.color += vec4(streaks * max(stands, 0.4 * damp), 0.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
