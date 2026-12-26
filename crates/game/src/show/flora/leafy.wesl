// The wind in the leaves, and the shade between them. Everything else is the standard material.
//
// The mesh says how far the wind moves each corner, in metres, and when, from 0 to 1, in its second
// texture coordinates. Its shadow stays still: it moves less than a hand.
//
// A grove is one mesh with several copies of each plant, one for each step of detail. The alpha of
// the corner colours says between which distances a copy shows: `Span` in `flora/span.rs` writes it.

import benskin::show::sun_map::under_the_sun;
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The share of the sunlight that the shade takes away, from 0 to 1, then nothing.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shade: vec4<f32>;

// Where the wind blows to.
const WAY: vec3<f32> = vec3(0.83, 0.0, 0.55);

// From -1 to 1. Gusts cross the town, so two trees never move together.
fn wind(at: vec2<f32>, when: f32) -> vec2<f32> {
    let gust = 0.55 + 0.45 * sin(globals.time * 0.37 - dot(at, WAY.xz) * 0.045);
    let slow = sin(globals.time * 1.25 - dot(at, WAY.xz) * 0.21 + when * 1.6);
    let fast = sin(globals.time * 4.3 + when * 6.2832 + at.x * 0.7);
    return vec2(0.35 + 0.65 * slow, fast) * gust;
}

// How long a copy takes to come or go when the camera rides on, in metres. As in `Span::fade`.
fn fade(at: f32) -> f32 {
    return 1.0 + 0.1 * at;
}

// How much of a copy shows, as Bevy counts it: nothing at -16 and 16, and all of it at 0. The copy
// that comes shows in exactly the pixels that the one before it leaves.
fn shows(code: f32, away: f32) -> i32 {
    let until = floor(code / 1024.0);
    let start = code - until * 1024.0;
    if (away >= until) {
        return i32(round(clamp((away - until) / fade(until), 0.0, 1.0) * 16.0));
    }
    if (start == 0.0) {
        return 0;
    }
    return i32(round(clamp((away - start) / fade(start), 0.0, 1.0) * 16.0)) - 16;
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    let blows = wind(still.xz, vertex.uv_b.y) * vertex.uv_b.x;
    let moved = still.xyz + WAY * blows.x + vec3(0.0, 0.5, 0.0) * blows.y;
    out.world_position = vec4(moved, 1.0);
    out.position = position_world_to_clip(moved);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
    out.uv = vertex.uv;
    out.uv_b = vertex.uv_b;
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        packed.instance_index, world_from_local[3]);
    if (vertex.color.a >= 1024.0) {
        out.color.a = 1.0;
@if(VISIBILITY_RANGE_DITHER)
        out.visibility_range_dither =
            shows(vertex.color.a, distance(still.xz, view.lod_view_world_position.xz));
    }
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    var out: FragmentOutput;
    out.color = under_the_sun(apply_pbr_lighting(pbr_input), pbr_input, shade.x);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
