// The wind in the leaves. Everything else is the standard material.
//
// The mesh says how far the wind moves each corner, in metres, and when, from 0 to 1, in its second
// texture coordinates. Its shadow stays still: it moves less than a hand.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

// Where the wind blows to.
const WAY: vec3<f32> = vec3(0.83, 0.0, 0.55);

// From -1 to 1. Gusts cross the town, so two trees never move together.
fn wind(at: vec2<f32>, when: f32) -> vec2<f32> {
    let gust = 0.55 + 0.45 * sin(globals.time * 0.37 - dot(at, WAY.xz) * 0.045);
    let slow = sin(globals.time * 1.25 - dot(at, WAY.xz) * 0.21 + when * 1.6);
    let fast = sin(globals.time * 4.3 + when * 6.2832 + at.x * 0.7);
    return vec2(0.35 + 0.65 * slow, fast) * gust;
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
    return out;
}
