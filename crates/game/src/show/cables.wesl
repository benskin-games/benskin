// A cable is a flat strip that always faces the camera, and never gets thinner than a pixel: far
// away it fades instead of flickering. `cables.rs` gives the middle of the strip, the way it goes in
// place of the normal, and in the texture coordinates its side and half its width.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

// The least width, in pixels.
const LEAST: f32 = 1.4;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    let in = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    var at = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(in.position, 1.0)).xyz;
    let towards = view.world_position - at;
    let away = max(length(towards), 0.05);
    let eye = towards / away;
    let across = cross(in.normal, eye);
    let side = across / max(length(across), 0.001) * in.uv.x;
    let pixel = 2.0 * away / (view.clip_from_view[1][1] * view.viewport.w);
    let half = max(in.uv.y, 0.5 * LEAST * pixel);
    at += side * half;

    var out: VertexOutput;
    out.world_position = vec4(at, 1.0);
    out.position = position_world_to_clip(at);
    // Round, as far as the light can tell.
    out.world_normal = normalize(eye + 0.9 * side);
    out.uv = in.uv;
    out.color = vec4(in.color.rgb, in.color.a * in.uv.y / half);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}
