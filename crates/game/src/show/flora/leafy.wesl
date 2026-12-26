// The wind in the leaves, and the shade between them. Everything else is the standard material.
//
// The mesh says how far the wind moves each corner, in metres, and when, from 0 to 1, in its second
// texture coordinates. Its shadow stays still: it moves less than a hand.
//
// A grove is one mesh with several copies of each plant, one for each step of detail. The alpha of
// the corner colours says between which distances a copy shows: `Span` in `flora/span.rs` writes it.

import benskin::show::flora::breeze::{blown, early, shows};
import benskin::show::sun_map::under_the_sun;
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The share of the sunlight that the shade takes away, from 0 to 1, then how the map lies in the country.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shade: vec4<f32>;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    let moved = blown(still.xyz, vertex.uv_b.y, vertex.uv_b.x, shade.yzw);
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
        let level = shows(vertex.color.a, distance(still.xz, view.lod_view_world_position.xz));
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

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    var out: FragmentOutput;
    out.color = under_the_sun(apply_pbr_lighting(pbr_input), pbr_input, shade.x);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
