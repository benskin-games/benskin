// A patch fades out with the distance of the thing on it, and so it never appears at once. The first
// texture coordinates say where on the ground that thing stands, and the second ones how far its patch
// shows, in metres.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

// From this share of the distance on, the patch gets paler.
const FADES_FROM: f32 = 0.5;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    let in = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let at = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(in.position, 1.0));
    let share = distance(view.world_position.xz, in.uv) / in.uv_b.x;

    var out: VertexOutput;
    out.world_position = at;
    out.position = position_world_to_clip(at.xyz);
    out.world_normal = in.normal;
    out.uv = in.uv;
    out.uv_b = in.uv_b;
    out.color = vec4(in.color.rgb, in.color.a * (1.0 - smoothstep(FADES_FROM, 1.0, share)));
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}
