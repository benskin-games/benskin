// Rain and dust in the air. A drop next to the camera would cross the whole picture as a thick bar,
// so the nearest ones fade out. Everything else is the standard material without light.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};

// The share of the streaks that show, as its first number. A light rain has few of them.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shown: vec4<f32>;

// Nearer than the first distance nothing shows, and from the second one everything, in metres.
const HIDDEN: f32 = 1.5;
const SHOWN: f32 = 7.0;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // `showers.rs` gives each streak its own number.
    if in.uv.x > shown.x {
        discard;
    }
    let pbr_input = pbr_input_from_standard_material(in, is_front);
    var color = pbr_input.material.base_color;
    color.a *= smoothstep(HIDDEN, SHOWN, distance(view.world_position.xyz, in.world_position.xyz));
    // A streak is a drop that moved while one looked: it has no hard end and no hard edge.
    let along = in.uv.y;
    color.a *= smoothstep(0.0, 0.35, along) * (1.0 - smoothstep(0.55, 0.95, along));
    let aside = abs(in.uv_b.x) / max(1.0 - along, 0.001);
    color.a *= 1.0 - smoothstep(0.2, 1.0, aside);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
