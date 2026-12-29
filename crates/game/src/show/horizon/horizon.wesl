// The mountains on the horizon: grass and forest on their slopes, and the air in front of them.

import benskin::show::country::corner;
import benskin::show::haze::on_film;
import bevy_pbr::render::{
    mesh_functions::{get_world_from_local, mesh_position_local_to_world},
    view_transformations::position_world_to_clip,
};

struct Look {
    // The light of the sun or the moon, and the way to it.
    sun: vec4<f32>,
    to_the_sun: vec4<f32>,
    // The light of the sky, then 1 when the town lies on a slope, high above the low land.
    sky: vec4<f32>,
    // The colour of the air above the ground, then how far one sees through it, in kilometres.
    air: vec4<f32>,
    // The colour of the air in front of a summit.
    high_air: vec4<f32>,
    // The share of the pixels that show it, then 1 where it goes and the others show the next one, then how
    // much the haze hides that ends the view.
    shown: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: Look;

struct Corner {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // Where it is in the country, in kilometres, its height in hundreds of metres, and how far away.
    @location(2) place: vec4<f32>,
}

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) place: vec4<f32>,
}

@vertex
fn vertex(corner: Corner) -> Seen {
    var seen: Seen;
    let world = mesh_position_local_to_world(get_world_from_local(corner.instance), vec4(corner.position, 1.0));
    seen.position = position_world_to_clip(world.xyz);
    seen.normal = corner.normal;
    seen.place = corner.place;
    return seen;
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = at - cell;
    let ease = part * part * (3.0 - 2.0 * part);
    let near = mix(corner(cell), corner(cell + vec2(1.0, 0.0)), ease.x);
    let far = mix(corner(cell + vec2(0.0, 1.0)), corner(cell + vec2(1.0, 1.0)), ease.x);
    return mix(near, far, ease.y);
}

// Noise with this many waves in a kilometre. Where a wave is smaller than a pixel, it is all grey.
fn waves(at: vec2<f32>, many: f32, pixel: f32) -> f32 {
    return mix(noise(at * many), 0.5, smoothstep(0.25, 0.8, pixel * many));
}

@fragment
fn fragment(seen: Seen) -> @location(0) vec4<f32> {
    let pixel_of = fract(52.9829189 * fract(dot(floor(seen.position.xy), vec2(0.06711056, 0.00583715))));
    if mix(pixel_of, 1.0 - pixel_of, look.shown.y) >= look.shown.x {
        discard;
    }
    let high = seen.place.y;
    // A slope is taller than it is deep on the map, so its height moves the pattern too.
    let at = seen.place.xz + vec2(0.37, -0.29) * high * 0.1;
    let pixel = max(length(dpdx(at)), length(dpdy(at)));
    let wide = waves(at, 1.6, pixel);
    let patches = waves(at, 6.0, pixel);
    let crowns = waves(at, 34.0, pixel) * 0.6 + waves(at, 90.0, pixel) * 0.4;

    // Forest in the folds and on the high slopes, and fields and grass between.
    let steep = 1.0 - seen.normal.y;
    let wooded = smoothstep(0.36, 0.6, wide * 0.5 + patches * 0.4 + steep * 0.35 + high * 0.012);
    let grass = mix(vec3(0.135, 0.175, 0.04), vec3(0.2, 0.19, 0.07), waves(at, 11.0, pixel));
    let forest = mix(vec3(0.016, 0.045, 0.014), vec3(0.05, 0.1, 0.027), crowns);
    let green = mix(grass * (0.75 + 0.5 * crowns), forest, wooded);
    // No tree grows high on the highest mountain: dry grass, then black lava and cinders.
    let bare = smoothstep(13.0, 18.0, high + 5.0 * (wide - 0.5) + 3.0 * (patches - 0.5));
    let lava = smoothstep(0.42, 0.62, wide * 0.4 + patches * 0.35 + high * 0.012 - 0.1);
    let dry = mix(vec3(0.17, 0.15, 0.07), vec3(0.045, 0.04, 0.038), lava);
    let ground = mix(green, dry * (0.8 + 0.4 * crowns), bare);

    // The crowns lean this way and that, so the light on a forest is never even.
    let normal = normalize(seen.normal + vec3(crowns - 0.5, 0.0, patches - 0.5) * vec3(0.7, 0.0, 0.45));
    let sunny = max(dot(normal, look.to_the_sun.xyz), 0.0);
    let lit = ground * (look.sun.rgb * sunny + look.sky.rgb * (0.6 + 0.4 * normal.y));

    // Air lies in front of it, and more of it over the valleys.
    let through = exp(-seen.place.w / look.air.a * (0.75 + 0.6 * exp(-max(high, 0.0) * 0.45)));
    // From a slope one looks down on the low land. The haze around the player has hidden the land in front
    // of it, so it comes out of that same haze little by little, and no edge shows.
    let near = (1.0 - smoothstep(0.6, 6.0, seen.place.w)) * (1.0 - smoothstep(0.5, 2.0, high));
    let shows = through * (1.0 - near * look.sky.a) * (1.0 - look.shown.z);
    let air = mix(look.air.rgb, look.high_air.rgb, smoothstep(0.0, 6.0, high));
    // The haze that ends the view has the colour that the film gives it on the land.
    let ends = mix(air, on_film(look.air.rgb), look.shown.z);
    return vec4(mix(ends, lit, shows), 1.0);
}
