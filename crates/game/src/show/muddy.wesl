// Mud that dries on the bike and on the shoes of those who ride it. Everything else is the standard
// material.
//
// `mud_view.rs` writes two things in the colour of each corner: its place on the bike or on the body,
// in metres, and in its opacity how much of the mud reaches it.

@if(DULL)
import benskin::show::dull_light::glossy_light;
import benskin::show::haze::developed;
@if(!DULL)
import benskin::show::sun_map::under_the_clouds;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::apply_pbr_lighting,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Mud {
    // The colour of the soaked earth, then how much of it there is, from 0 to 1.
    soaked: vec4<f32>,
    // The colour of the same earth once it is dry, then how wet it is now, from 0 to 1.
    dry: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> mud: Mud;

fn hash(at: vec3<f32>) -> f32 {
    var p = fract(at * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn noise(at: vec3<f32>) -> f32 {
    let cell = floor(at) + 64.0;
    let part = fract(at);
    let ease = part * part * (3.0 - 2.0 * part);
    let step = vec2(0.0, 1.0);
    let low = mix(
        mix(hash(cell), hash(cell + step.yxx), ease.x),
        mix(hash(cell + step.xyx), hash(cell + step.yyx), ease.x),
        ease.y,
    );
    let high = mix(
        mix(hash(cell + step.xxy), hash(cell + step.yxy), ease.x),
        mix(hash(cell + step.xyy), hash(cell + step.yyy), ease.x),
        ease.y,
    );
    return mix(low, high, ease.z);
}

// How much of a pattern shows whose details are this many to a metre. Below a pixel, it would crawl.
fn shows(per_metre: f32, pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.7, per_metre * pixel);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var plain = in;
    let place = in.color;
    plain.color = vec4(1.0);
    var pbr_input = pbr_input_from_standard_material(plain, is_front);
    // Always asked for, because a chip only knows it outside of a condition.
    let along = fwidth(place.xyz);
    let reach = mud.soaked.a * place.a;
    if reach > 0.001 {
        let pixel = max(along.x, max(along.y, along.z));
        // It runs down a little before it dries.
        let runs = place.xyz * vec3(1.0, 0.6, 1.0);
        let patches = noise(runs * 8.0);
        let spots = mix(0.5, noise(runs * 75.0), shows(75.0, pixel));
        let grains = mix(0.5, noise(place.xyz * 210.0), shows(210.0, pixel));
        // Splashes first, then they run together.
        let pattern = 0.48 * patches + 0.3 * spots + 0.22 * grains;
        let starts = 0.8 - 0.42 * reach;
        let splash = smoothstep(starts - 0.1, starts + 0.1, pattern);
        // Under the splashes, a thin veil.
        let cover = max(splash * (0.78 + 0.16 * grains), reach * (0.4 + 0.45 * patches));
        let wet = mud.dry.a;
        let earth = mix(mud.dry.rgb, mud.soaked.rgb, wet) * (0.72 + 0.4 * patches + 0.45 * (spots - 0.5) + 0.3 * (grains - 0.5));
        let base = pbr_input.material.base_color;
        pbr_input.material.base_color = vec4(mix(base.rgb, earth, cover), base.a);
        pbr_input.material.metallic *= 1.0 - cover;
        let rough = mix(0.96, 0.42, wet);
        pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, rough, cover);
    }

    var out: FragmentOutput;
@if(DULL)
    out.color = glossy_light(pbr_input);
@if(!DULL)
    out.color = under_the_clouds(apply_pbr_lighting(pbr_input), pbr_input);
    out.color = developed(out.color, pbr_input.world_position.xyz);
    return out;
}
