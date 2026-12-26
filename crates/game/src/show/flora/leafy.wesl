// The wind in the leaves. Everything else is the standard material.
//
// The mesh says how far the wind moves each corner, in metres, and when, from 0 to 1, in its second
// texture coordinates. Its shadow stays still: it moves less than a hand.
//
// A grove is one mesh with several copies of each plant, one for each step of detail. The alpha of
// the corner colours says between which distances a copy shows: `Span` in `flora/span.rs` writes it.

import benskin::show::flora::breeze::{blown, early, shows};
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    let moved = blown(still.xyz, vertex.uv_b.y, vertex.uv_b.x);
    out.world_position = vec4(moved, 1.0);
    out.position = position_world_to_clip(moved);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
    out.uv = vertex.uv;
    out.uv_b = vertex.uv_b;
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = early(mesh_functions::get_visibility_range_dither_level(
        packed.instance_index, world_from_local[3]));
    if (vertex.color.a >= 1024.0) {
        out.color.a = 1.0;
@if(VISIBILITY_RANGE_DITHER)
        out.visibility_range_dither =
            shows(vertex.color.a, distance(still.xz, view.lod_view_world_position.xz));
    }
    return out;
}
