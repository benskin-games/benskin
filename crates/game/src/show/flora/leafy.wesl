// The wind in the leaves, and the shade between them. Everything else is the standard material.
//
// The mesh says how far the wind moves each corner, in metres, and when, from 0 to 1, in its second
// texture coordinates. Its shadow stays still: it moves less than a hand.
//
// A grove is one mesh with several copies of each plant, one for each step of detail. The alpha of
// the corner colours says between which distances a copy shows: `Span` in `flora/span.rs` writes it.

@if(DULL)
import benskin::show::dull_light::dull_light;
@if(!DULL)
import benskin::show::dull_light::leaf_light;
import benskin::show::flora::breeze::{NOWHERE, blown, early, in_the_country, is_away, is_of_the_other, shows, unpacked};
import benskin::show::flora::wood::{Skin, carved, worn};
import benskin::show::haze::developed;
import benskin::show::sun_map::{under_the_sun, without_needless_shadows};
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// As `Wind` in `flora/leafy.rs` says.
struct Wind {
    // The share of the sunlight that the shade takes away, from 0 to 1, then how the map lies in the
    // country.
    shade: vec4<f32>,
    // 1 where bark has a relief, then how far the player is from a camera that follows them, or 0.
    bark: vec4<f32>,
    around: vec4<f32>,
    trail: array<vec4<f32>, 8>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> wind: Wind;

// Where a place of a plant is, when the player goes through it: along with the wheel, away from its
// way to both sides, and lower.
fn touched(at: vec3<f32>) -> vec3<f32> {
    let beside = wind.around.w;
    if (distance(at.xz, wind.around.xy) >= wind.around.z) {
        return at;
    }
    var most = 0.0;
    var push = vec2(0.0);
    var ground = 0.0;
    for (var number = 0; number < 7; number++) {
        let front = wind.trail[number];
        let back = wind.trail[number + 1];
        let way = back.xz - front.xz;
        let along = clamp(dot(at.xz - front.xz, way) / max(dot(way, way), 0.0001), 0.0, 1.0);
        let here = mix(front, back, along);
        let away = at.xz - here.xz;
        let press = here.w * (1.0 - smoothstep(0.1 * beside, beside, length(away)));
        if (press > most) {
            most = press;
            // In the middle of the way, it changes sides little by little. Else a blade there breaks.
            push = 0.7 * away / max(length(away), 0.5 * beside) - 0.55 * way / max(length(way), 0.3);
            ground = here.y;
        }
    }
    // The foot of a plant stays where it is, and so does what is higher than a rider.
    let high = clamp(at.y - ground, 0.0, 1.8);
    let low = 1.0 - smoothstep(1.7, 2.4, at.y - ground);
    // A blade bends as a bow, mostly near its tip. A straight one breaks where only its middle is near.
    let bends = high * clamp(1.6 * high, 0.3, 1.0) * low;
    return at + vec3(push.x, -0.72, push.y) * bends * most;
}

// Below this, the second number of `uv_b` says that it is wood: `Paint::wood`.
const WOOD: f32 = -0.5;

// A direction of the map, in the country, or back with the other sign.
fn turned(way: vec3<f32>, by: f32) -> vec3<f32> {
    let flat = in_the_country(way.xz, vec3(by, 0.0, 0.0));
    return vec3(flat.x, way.y, flat.y);
}

// A place of the map in the country, so that a trunk keeps its bark when the next map takes over. It
// starts again after this many metres, because large numbers have no room for the small grooves.
const AGAIN: f32 = 1024.0;
fn on_the_net(place: vec3<f32>) -> vec3<f32> {
    let zero = wind.shade.zw - AGAIN * floor(wind.shade.zw / AGAIN);
    let flat = in_the_country(place.xz, vec3(wind.shade.y, zero));
    let near = flat - AGAIN * floor(flat / AGAIN);
    return vec3(near.x, place.y, near.y);
}

// How far leaves go beside the way from the camera to the player, in metres: at the camera, and at the
// player. In the last part of that, they go little by little.
const BESIDE_THE_CAMERA: f32 = 2.6;
const BESIDE_THE_PLAYER: f32 = 0.5;
const STAYS: f32 = 0.6;

// How much of a place stays, from 0 to 1: less where it covers the player, or stands right before the
// camera. The camera looks at the player.
fn stays(at: vec3<f32>) -> f32 {
    let far = wind.bark.y;
    let from_camera = at - view.world_position.xyz;
    let ahead = -normalize(view.world_from_view[2].xyz);
    let along = max(dot(from_camera, ahead), 0.0);
    if (along >= far) {
        return 1.0;
    }
    let beside = length(from_camera - ahead * along);
    let wide = mix(BESIDE_THE_CAMERA, BESIDE_THE_PLAYER, along / far);
    return smoothstep(STAYS * wide, wide, beside);
}

// How much of this pixel a leaf covers when only this share of it stays. The samples of the pixel show
// the share. They know only a few steps, so pixels side by side take a little more or less.
@if(!MAY_DISCARD)
fn thinned(share: f32, pixel: vec2<f32>) -> f32 {
    let grain = fract(52.9829189 * fract(dot(floor(pixel), vec2(0.06711056, 0.00583715))));
    return saturate(share + select(0.0, 0.25 * (grain - 0.5), share < 1.0));
}

// The `VertexOutput` of the engine, with a place that comes out the same in both drawings of a plant,
// whatever else their shaders need: `hidden.rs`.
struct Corner {
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    @location(6) @interpolate(flat) instance_index: u32,
    @if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
}

@vertex
fn vertex(packed: Vertex) -> Corner {
    var out: Corner;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    var moved = blown(still.xyz, max(vertex.uv_b.y, 0.0), vertex.uv_b.x, wind.shade.yzw);
    // Nobody bends a trunk.
    if (vertex.uv_b.y > WOOD) {
        moved = touched(moved);
    }
    out.world_position = vec4(moved, 1.0);
    out.position = position_world_to_clip(moved);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
    out.uv = vertex.uv;
    out.uv_b = vertex.uv_b;
    let color = unpacked(vertex.color);
    out.color = color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = early(mesh_functions::get_visibility_range_dither_level(
        packed.instance_index, world_from_local[3]));
    if (color.a >= 1024.0) {
        out.color.a = 1.0;
        let away = distance(still.xz, view.lod_view_world_position.xz);
        let level = shows(color.a, away);
        if (is_away(color.a, away)) {
            out.position = NOWHERE;
        }
@if(VISIBILITY_RANGE_DITHER)
        out.visibility_range_dither = level;
        // Without fades, one copy takes the place of the other where both are whole.
@if(!VISIBILITY_RANGE_DITHER)
        out.color.a = select(0.0, 1.0, level == 0);
    }
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    let share = stays(in.world_position.xyz);
    if (share <= 0.0) {
        discard;
    }
    // With one sample in a pixel, a leaf covers all of it or nothing.
    @if(MAY_DISCARD) {
        if (is_of_the_other(in.position.xy, i32(round(16.0 - 16.0 * share)))) {
            discard;
        }
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let right = dpdx(in.world_position.xyz);
    let down = dpdy(in.world_position.xyz);
    // Nothing shows between the leaves. With several samples in a pixel, the engine still works out the
    // light there.
    if (pbr_input.material.base_color.a <= 0.0) {
        discard;
    }
    @if(!MAY_DISCARD) {
        pbr_input.material.base_color.a *= thinned(share, in.position.xy);
    }
    // The first of two drawings: `hidden.rs`.
    @if(SHAPES) {
        var shape: FragmentOutput;
        shape.color = vec4(vec3(0.0), alpha_discard(pbr_input.material.flags,
            pbr_input.material.alpha_cutoff, pbr_input.material.base_color).a);
        return shape;
    }
    if (in.uv_b.y < WOOD) {
        let kind = i32(round(-in.uv_b.y));
        // Where it is without the wind, or the spots would wander over the bark.
        let still = 2.0 * in.world_position.xyz
            - blown(in.world_position.xyz, 0.0, in.uv_b.x, wind.shade.yzw);
        let at = on_the_net(still);
        let turn = wind.shade.y;
        var bark = pbr_input.material.base_color;
        if (wind.bark.x > 0.5) {
            // The usual colour of `rough` in `flora/bark.rs`.
            let mean = in.color.rgb * vec3(0.17, 0.115, 0.07);
            let skin = carved(Skin(bark.rgb, turned(pbr_input.N, turn)), mean, at,
                turned(right, turn), turned(down, turn), kind);
            bark = vec4(skin.color, bark.a);
            pbr_input.N = turned(skin.faces, -turn);
        }
        let color = worn(bark.rgb, at, turned(normalize(in.world_normal), turn), kind < 3);
        pbr_input.material.base_color = vec4(color, bark.a);
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    pbr_input.flags = without_needless_shadows(pbr_input.flags, pbr_input.N);
    var out: FragmentOutput;
@if(DULL)
    let lit = dull_light(pbr_input);
@if(!DULL)
    let lit = leaf_light(pbr_input);
    out.color = under_the_sun(lit, pbr_input, wind.shade.x);
    out.color = developed(out.color, pbr_input.world_position.xyz);
    return out;
}
