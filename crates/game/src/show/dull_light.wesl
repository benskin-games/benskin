// The light on dull things, for a phone. The engine works out how each lamp and the sky shine on a
// surface as smooth as glass, for every pixel. Walls, earth and leaves are too dull to show that, so here
// they only get what comes from the sun, the sky, the ground and the lamps.
//
// `dull_light.rs` says where this takes the place of the light of the engine. Leaves have a light of their
// own on every other level: `leaf_light`.

import bevy_pbr::render::{
    clustered_forward as clustering,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{clustered_lights, light_probes, lights, view},
    mesh_view_types::{
        DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE,
    },
    pbr_lighting::{D_GGX, EnvBRDFApprox, F_AB, F_Schlick, V_SmithGGXCorrelated, getDistanceAttenuation},
    pbr_types::PbrInput,
    shadows::fetch_directional_shadow,
};
@if(SHADOW_FILTER_METHOD_HARDWARE_2X2)
import bevy_pbr::render::{
    shadow_sampling::sample_shadow_map_hardware,
    shadows::{get_cascade_index, world_to_directional_light_local},
};

const PI: f32 = 3.14159265;
// The share of the light of the sky that the engine gives back from a dull surface.
const FROM_THE_SKY: f32 = 0.4524;
// The colour of the light that comes back from the ground, linear: as `below` in `bounce.rs`.
const FROM_THE_GROUND: vec3<f32> = vec3(0.818, 0.635, 0.519);

// The light of one lamp on a surface at `place` that faces along `normal`.
fn of_a_lamp(number: u32, place: vec3<f32>, normal: vec3<f32>, is_spot: bool) -> vec3<f32> {
    let lamp = &clustered_lights.data[number];
    let way = (*lamp).position_radius.xyz - place;
    let to_lamp = normalize(way);
    var strength = getDistanceAttenuation(dot(way, way), (*lamp).color_inverse_square_range.w)
        * max(dot(normal, to_lamp), 0.0);
    if is_spot {
        let shape = (*lamp).light_custom_data;
        var ahead = vec3(shape.x, sqrt(max(0.0, 1.0 - shape.x * shape.x - shape.y * shape.y)), shape.y);
        if ((*lamp).flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u {
            ahead.y = -ahead.y;
        }
        let inside = saturate(dot(-ahead, to_lamp) * shape.z + shape.w);
        strength *= inside * inside;
    }
    return (*lamp).color_inverse_square_range.rgb * strength;
}

// How much of the light of the sun comes past what stands in its way, from 0 to 1. The engine reads its map
// nine times or more for each pixel and mixes two steps of the shadows. This reads it once. Only the level
// whose camera asks for this filter has sharp shadows, so `quality.rs` decides.
@if(SHADOW_FILTER_METHOD_HARDWARE_2X2)
fn past_the_houses(number: u32, it: PbrInput, deep: f32) -> f32 {
    let light = &lights.directional_lights[number];
    if ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) == 0u
        || (it.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) == 0u {
        return 1.0;
    }
    let step = get_cascade_index(number, deep);
    if step >= (*light).num_cascades {
        return 1.0;
    }
    let off = (*light).shadow_normal_bias * (*light).cascades[step].texel_size * it.world_normal
        + (*light).shadow_depth_bias * (*light).direction_to_light;
    let at = world_to_directional_light_local(number, step, vec4(it.world_position.xyz + off, 1.0));
    if at.w == 0.0 {
        return 1.0;
    }
    return sample_shadow_map_hardware(at.xy, at.z, i32((*light).depth_texture_base_index + step));
}

// How far this place lies along the view. It is below 0 in front of the camera.
fn depth_of(it: PbrInput) -> f32 {
    return dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z,
        view.view_from_world[2].z, view.view_from_world[3].z), it.world_position);
}

// The light of all lamps near this place.
fn of_the_lamps(it: PbrInput, deep: f32) -> vec3<f32> {
    var all = vec3(0.0);
    let cluster = clustering::view_fragment_cluster_index(it.frag_coord.xy, deep, it.is_orthographic);
    let near = clustering::unpack_clusterable_object_index_ranges(cluster);
    for (var at = near.first_point_light_index_offset; at < near.first_rect_light_index_offset; at++) {
        let number = clustering::get_clusterable_object_id(at);
        all += of_a_lamp(number, it.world_position.xyz, it.N, at >= near.first_spot_light_index_offset);
    }
    return all;
}

// What comes from the whole sky and back from the ground.
fn from_around(it: PbrInput) -> vec3<f32> {
    return lights.ambient_color.rgb * FROM_THE_SKY
        + FROM_THE_GROUND * (0.5 - 0.5 * it.N.y) * light_probes.intensity_for_view;
}

// All that reaches this place from every side.
fn falls_on(it: PbrInput) -> vec3<f32> {
    let deep = depth_of(it);
    var direct = vec3(0.0);
    for (var number = 0u; number < lights.n_directional_lights; number++) {
        let light = &lights.directional_lights[number];
        var sun = (*light).color.rgb * max(dot(it.N, (*light).direction_to_light), 0.0);
@if(SHADOW_FILTER_METHOD_HARDWARE_2X2)
        sun *= past_the_houses(number, it, deep);
        direct += sun;
    }

    return ((direct + of_the_lamps(it, deep)) / PI + from_around(it)) * view.exposure;
}

fn dull_light(it: PbrInput) -> vec4<f32> {
    let color = it.material.base_color;
    return vec4(color.rgb * falls_on(it), color.a);
}

// The light on leaves and grass on every other level. Blades lie over each other many times, so a pixel in
// high grass is worked out 25 times and more. The sun is as in the engine, with its shadows and the pale
// shine that a low sun leaves on grass. The lamps and the sky leave no shine that one can see.
fn leaf_light(it: PbrInput) -> vec4<f32> {
    let color = it.material.base_color;
    let deep = depth_of(it);
    let rough = it.material.perceptual_roughness * it.material.perceptual_roughness;
    let mirrors = 0.16 * it.material.reflectance.x * it.material.reflectance.x;
    let facing = max(dot(it.N, it.V), 0.0001);
    var sun = vec3(0.0);
    let to_sun = lights.directional_lights[0].direction_to_light;
    let lit = max(dot(it.N, to_sun), 0.0);
    // The sun and its scattered part shine from the same side. A leaf that faces away gets none of it.
    if lights.n_directional_lights > 0u && lit > 0.0 {
        for (var number = 0u; number < lights.n_directional_lights; number++) {
            let light = &lights.directional_lights[number];
            var past = 1.0;
            @if(!PROBE_NOSHADOW)
            if ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u
                && (it.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u {
                past = fetch_directional_shadow(number, it.world_position, it.world_normal, deep, it.frag_coord.xy);
            }
            sun += (*light).color.rgb * past;
        }
        let between = normalize(to_sun + it.V);
        let across = saturate(dot(to_sun, between));
        let most = 0.5 + 2.0 * rough * across * across;
        let dull = F_Schlick(1.0, most, lit) * F_Schlick(1.0, most, facing) / PI;
        let shine = D_GGX(rough, saturate(dot(it.N, between))) * V_SmithGGXCorrelated(rough, facing, lit)
            * F_Schlick(mirrors, saturate(49.5 * mirrors), across);
        sun *= lit * (color.rgb * dull + shine);
    }
    let sky = lights.ambient_color.rgb
        * EnvBRDFApprox(vec3(mirrors), F_AB(it.material.perceptual_roughness, facing));
    @if(!PROBE_NOLAMPS)
    let around = color.rgb * (of_the_lamps(it, deep) / PI + from_around(it));
    @if(PROBE_NOLAMPS)
    let around = color.rgb * from_around(it);
    return vec4((sun + around + sky) * view.exposure, color.a);
}

// The same for what may shine: people, bikes and small things. The sun leaves a bright spot on paint and
// metal, and they mirror the sky a little. A lamp leaves no spot.
fn glossy_light(it: PbrInput) -> vec4<f32> {
    let color = it.material.base_color;
    let metal = it.material.metallic;
    let mirrored = mix(0.16 * it.material.reflectance * it.material.reflectance, color.rgb, metal);
    let rough = max(it.material.perceptual_roughness, 0.1);
    let wide = rough * rough * rough * rough;
    var spot = 0.0;
    var sun = vec3(0.0);
    if lights.n_directional_lights > 0u {
        let light = &lights.directional_lights[0];
        let to_sun = (*light).direction_to_light;
        let between = normalize(to_sun + it.V);
        let along = max(dot(it.N, between), 0.0);
        let near = along * along * (wide - 1.0) + 1.0;
        let across = max(dot(to_sun, between), 0.0);
        // A short form of the light of the engine: Karis, Optimizing PBR for Mobile, 2015.
        spot = wide / (4.0 * near * near * max(across * across, 0.1) * (rough + 0.5) * PI);
        sun = (*light).color.rgb * max(dot(it.N, to_sun), 0.0);
    }
    let up = 0.5 + 0.5 * reflect(-it.V, it.N).y;
    let sky = lights.ambient_color.rgb * FROM_THE_SKY * up
        + FROM_THE_GROUND * (1.0 - up) * light_probes.intensity_for_view;
    let shine = mirrored * (sun * spot + sky * (1.0 - 0.5 * rough)) * view.exposure;
    let own = it.material.emissive.rgb * mix(1.0, view.exposure, it.material.emissive.a);
    return vec4(color.rgb * (1.0 - metal) * falls_on(it) + shine + own * color.a, color.a);
}
