// The light on dull things, for a phone. The engine works out how each lamp and the sky shine on a
// surface as smooth as glass, for every pixel. Walls, earth and leaves are too dull to show that, so here
// they only get what comes from the sun, the sky, the ground and the lamps.
//
// `dull_light.rs` says where this takes the place of the light of the engine.

import bevy_pbr::render::{
    clustered_forward as clustering,
    mesh_view_bindings::{clustered_lights, light_probes, lights, view},
    mesh_view_types::POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE,
    pbr_lighting::getDistanceAttenuation,
    pbr_types::PbrInput,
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

// All that reaches this place from every side.
fn falls_on(it: PbrInput) -> vec3<f32> {
    var direct = vec3(0.0);
    for (var number = 0u; number < lights.n_directional_lights; number++) {
        let light = &lights.directional_lights[number];
        direct += (*light).color.rgb * max(dot(it.N, (*light).direction_to_light), 0.0);
    }

    let deep = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z,
        view.view_from_world[2].z, view.view_from_world[3].z), it.world_position);
    let cluster = clustering::view_fragment_cluster_index(it.frag_coord.xy, deep, it.is_orthographic);
    let near = clustering::unpack_clusterable_object_index_ranges(cluster);
    for (var at = near.first_point_light_index_offset; at < near.first_rect_light_index_offset; at++) {
        let number = clustering::get_clusterable_object_id(at);
        direct += of_a_lamp(number, it.world_position.xyz, it.N, at >= near.first_spot_light_index_offset);
    }

    let around = lights.ambient_color.rgb * FROM_THE_SKY
        + FROM_THE_GROUND * (0.5 - 0.5 * it.N.y) * light_probes.intensity_for_view;
    return (direct / PI + around) * view.exposure;
}

fn dull_light(it: PbrInput) -> vec4<f32> {
    let color = it.material.base_color;
    return vec4(color.rgb * falls_on(it), color.a);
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
