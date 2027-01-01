// What the engine paints a `StandardMaterial` with, but with the haze of `haze.wesl`, and with a cheaper
// light where `DULL` says so. `engine_paint.rs` puts it in the place of `pbr.wesl` of the engine.
//
// It leaves out what this game never uses there: decals, meshlets and deferred light.

@if(DULL)
import benskin::show::dull_light::glossy_light;
import benskin::show::haze::developed;
@if(!DULL)
import benskin::show::sun_map::under_the_clouds;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting},
    pbr_types::{
        STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD, STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS,
        STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT, STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    },
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let flags = pbr_input.material.flags;
    pbr_input.material.base_color =
        alpha_discard(flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    var color = pbr_input.material.base_color;
    if (flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
@if(DULL)
        color = glossy_light(pbr_input);
@if(!DULL)
        color = under_the_clouds(apply_pbr_lighting(pbr_input), pbr_input);
    }
    // Something without haze is never far away for the haze.
    let is_in_the_haze = (flags & STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT) != 0u;
    color = developed(color, select(view.world_position, in.world_position.xyz, is_in_the_haze));
@if(BLEND_PREMULTIPLIED_ALPHA) {
    // What only adds light hides nothing behind it.
    if (flags & STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS) == STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ADD {
        color = vec4(color.rgb * color.a, 0.0);
    }
}
    var out: FragmentOutput;
    out.color = color;
    return out;
}
