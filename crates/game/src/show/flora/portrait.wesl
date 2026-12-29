// The pictures of a plant that stands far away. They turn to the camera, and show the side of the plant
// that it sees. `Plant::portrait` in `flora/plant.rs` writes the mesh, and `flora/portrait.rs` paints the
// pictures. Everything else is the standard material.

@if(DULL)
import benskin::show::dull_light::dull_light;
@if(!DULL)
import benskin::show::dull_light::leaf_light;
import benskin::show::flora::breeze::{NOWHERE, blown, early, in_the_country, is_of_the_other, shows};
import benskin::show::haze::developed;
import benskin::show::sun_map::{under_the_sun, without_needless_shadows};
import bevy_pbr::render::{
    forward_io::{FragmentOutput, Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The share of the sunlight that the shade takes away, from 0 to 1, then how the map lies in the country.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shade: vec4<f32>;

// Pictures of a plant in half a turn, as in `flora/portrait.rs`.
const VIEWS: f32 = 6.0;
// Between two sides, the one picture gives way to the other one over this share of the way.
const BLENDS: f32 = 0.3;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let is_second = vertex.color.g > 0.5;
    let along = select(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), is_second);
    let local_foot = vertex.position - along * vertex.uv_b.x - vec3(0.0, vertex.uv_b.y, 0.0);
    let foot = (world_from_local * vec4(local_foot, 1.0)).xyz;
    let axis = (world_from_local * vec4(vertex.normal, 0.0)).xyz;
    let up = (world_from_local * vec4(0.0, 1.0, 0.0, 0.0)).xyz;

    // The side of the plant that looks to the camera, in steps from one picture to the next.
    let to_eye = view.world_position.xz - foot.xz;
    let eye = to_eye / max(length(to_eye), 0.001);
    let ahead = normalize(axis.xz);
    let turn = atan2(dot(eye, vec2(-ahead.y, ahead.x)), dot(eye, ahead));
    let side = (turn / 3.14159265 + 2.0) * VIEWS;
    // One of the two shows the even pictures, and the other one the odd ones.
    let own = select(round(side / 2.0) * 2.0, floor(side / 2.0) * 2.0 + 1.0, is_second);
    let share = clamp((0.5 - abs(side - own)) / BLENDS + 0.5, 0.0, 1.0);
    let gone = i32(round((1.0 - share) * 16.0));

    let number = own - floor(own / (2.0 * VIEWS)) * 2.0 * VIEWS;
    let is_mirrored = number >= VIEWS;
    let picture = select(number, number - VIEWS, is_mirrored);
    let is_right = vertex.uv_b.x > 0.0;
    let across = select(0.0, 1.0, is_right != is_mirrored);
    out.uv = vec2(vertex.uv.x + (picture + across) * vertex.color.r, vertex.uv.y);

    let right = vec3(eye.y, 0.0, -eye.x);
    let still = foot + right * vertex.uv_b.x * length(axis) + up * vertex.uv_b.y;
    let root = in_the_country(foot.xz, shade.yzw);
    let moved = blown(still, fract(root.x * 0.37 + root.y * 0.61),
        0.0011 * vertex.uv_b.y * vertex.uv_b.y, shade.yzw);
    out.world_position = vec4(moved, 1.0);
    out.position = position_world_to_clip(moved);
    if (gone >= 16) {
        // Nothing of it shows, so it has no size.
        out.position = NOWHERE;
    }
    // The light falls on it as on something round.
    let rises = mix(-0.1, 1.1, vertex.color.b);
    out.world_normal = normalize(
        right * select(-0.75, 0.75, is_right) + vec3(eye.x, 0.0, eye.y) * 0.55 + vec3(0.0, rises, 0.0));
    // Which part of the pixels the other picture has.
    out.uv_b = vec2(f32(select(gone, -gone, is_second)), 0.0);
    out.color = vec4(1.0);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = early(mesh_functions::get_visibility_range_dither_level(
        packed.instance_index, world_from_local[3]));
    if (vertex.color.a >= 1024.0) {
        let level = shows(vertex.color.a, distance(foot.xz, view.lod_view_world_position.xz));
        if (abs(level) >= 16) {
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
    // Another place of the pattern, so that the two never leave the same pixels.
    if (is_of_the_other(in.position.xy + vec2(2.0, 1.0), i32(round(in.uv_b.x)))) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // Nothing shows between the leaves. With several samples in a pixel, the engine still works out the
    // light there.
    if (pbr_input.material.base_color.a <= 0.0) {
        discard;
    }
    @if(PROBE_CUT)
    if (pbr_input.material.base_color.a < 0.12) {
        discard;
    }
    @if(PROBE_FLAT) {
        var plain: FragmentOutput;
        plain.color = vec4(pbr_input.material.base_color.rgb * 0.3, pbr_input.material.base_color.a);
        return plain;
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    pbr_input.flags = without_needless_shadows(pbr_input.flags, pbr_input.N);
    var out: FragmentOutput;
@if(DULL)
    let lit = dull_light(pbr_input);
@if(!DULL)
    let lit = leaf_light(pbr_input);
    @if(!PROBE_NOMAP)
    out.color = under_the_sun(lit, pbr_input, shade.x);
    @if(PROBE_NOMAP)
    out.color = lit;
    @if(!PROBE_NOHAZE)
    out.color = developed(out.color, pbr_input.world_position.xyz);
    return out;
}
