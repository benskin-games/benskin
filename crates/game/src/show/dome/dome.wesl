// The sky: its colour, the sun or the moon, the stars, high thin clouds, and low clouds with a flat
// bottom and a round top. The low clouds are a layer of air that the ray walks through, step by step.

import benskin::show::haze::on_film;
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};

struct Heaven {
    // The colour overhead, then how strong the stars are.
    zenith: vec4<f32>,
    // The colour above the roofs, then how much of the clouds the haze hides.
    horizon: vec4<f32>,
    // The colour under the clouds of the rain, then how far they came, from 0 to 1.
    storm: vec4<f32>,
    // The colour of the sun or the moon, then how sharp its disc is.
    sun: vec4<f32>,
    // The way to it, then 1 for the sun and 0 for the moon.
    to_the_sun: vec4<f32>,
    // The colour of a cloud in the light, then where the noise becomes a low cloud.
    lit: vec4<f32>,
    // The colour of a cloud in the shade, then the share of the sky that high clouds cover.
    shade: vec4<f32>,
    // How far the wind took the low clouds, then the high ones.
    drift: vec4<f32>,
    // How far the bends of the low clouds went, then their torn edges.
    living: vec4<f32>,
    // Steps through the low clouds, how strong a flash of lightning is, and where.
    steps: f32,
    flash: f32,
    flash_at: vec2<f32>,
    // How far the sky is turned over the map: a cosine and a sine.
    turn: vec4<f32>,
    // The colour of the haze over the land, then how much it hides of what is behind the furthest trees.
    haze: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> heaven: Heaven;
// Round clouds in red, their fine edges in green, thin streaks in blue, and wide patches in alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise_sampler: sampler;

// The bottom of the low clouds is at a height of 1. The Earth is small here, so that the clouds come
// down to the horizon while they still look large.
const EARTH: f32 = 45.0;
const THICK: f32 = 0.85;
const HIGH: f32 = 3.2;
// How far a bend pushes a low cloud aside.
const BEND: f32 = 2.2;
// The picture of the noise repeats after this distance.
const TILE: f32 = 9.0;
// The haze over the land hides the sky up to here, and ends there: as shares of the way up.
const HAZE_UP_TO: vec2<f32> = vec2<f32>(0.14, 0.36);
// The storm comes from here: ahead of a rider who leaves the start.
const STORM_FROM: vec2<f32> = vec2<f32>(0.35, -0.94);

// From the eye to a layer at this height, along a ray that climbs this much.
fn reach(up: f32, height: f32) -> f32 {
    let down = EARTH * up;
    return sqrt(down * down + 2.0 * EARTH * height + height * height) - down;
}

// Interleaved gradient noise: neighbours on the screen differ as much as they can.
fn grain(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
}

// Few steps would show the edge of a cloud as a pattern of dots, so it gets softer.
fn sharpness() -> f32 {
    return min(0.2 + heaven.steps * 0.35, 5.0);
}

// Another way through the same picture, so that its repeats do not lie on each other.
fn turned(place: vec2<f32>) -> vec2<f32> {
    return vec2(place.x * 0.8 - place.y * 0.6, place.x * 0.6 + place.y * 0.8);
}

// How thick the cloud is here, then the noise that made it. `up` goes from 0 at the bottom of the
// layer to 1 at its top. Clouds stand where the noise is higher than `cut`, and the higher the noise,
// the higher the cloud.
fn thickness(place: vec2<f32>, up: f32, cut: f32, lod: f32) -> vec2<f32> {
    // The air rises and leans, so the heaps are not the same at each height.
    let round = textureSampleLevel(noise, noise_sampler, (place + up * vec2(0.22, 0.13)) / TILE, lod).r;
    let filled = round * 0.6 - cut;
    if filled < 0.0 {
        return vec2(0.0, round);
    }
    let top = sqrt(min(filled * 2.6, 1.0));
    var torn = textureSampleLevel(
        noise, noise_sampler, turned(place) / (TILE * 0.36) + up * vec2(0.31, -0.23) + heaven.living.zw, lod + 1.4,
    ).g;
    // A strong chip also shows the small curls of a cloud nearby.
    if heaven.steps > 10.0 && lod < 1.5 {
        torn = torn * 0.68 + 0.32 * textureSampleLevel(
            noise, noise_sampler, place / (TILE * 0.13) + up * vec2(-0.6, 0.9), lod + 1.0,
        ).g;
    }
    let inside = (top - up - torn * 0.42 * (0.35 + up)) * sharpness();
    return vec2(clamp(inside, 0.0, 1.0) * smoothstep(0.0, 0.06, up + 0.02), round);
}

// How far the clouds here are pushed aside. The push moves on its own, so heaps grow, lean and melt while
// they pass, and the repeats of the picture never look alike.
fn bend(place: vec2<f32>) -> vec2<f32> {
    let slow = textureSampleLevel(noise, noise_sampler, (place + heaven.living.xy).yx / (TILE * 3.7), 5.0);
    return (slow.ra - 0.5) * BEND;
}

// The colour of the low clouds along this ray, and how much of the sky they hide.
fn low_clouds(ray: vec3<f32>, air: vec3<f32>, storm: f32, jitter: f32) -> vec4<f32> {
    let near = reach(ray.y, 1.0);
    let far = reach(ray.y, 1.0 + THICK);
    let lod = clamp(log2(near * 0.09), 0.0, 4.0);
    let steps = heaven.steps;
    // Long steps show as dots when each pixel starts elsewhere, so there the pixels differ less.
    let start = 0.5 + (jitter - 0.5) * min(0.2 + steps * 0.06, 1.0);
    let step_size = (far - near) / steps;
    // Wide patches change so slowly that one look for the whole ray is enough.
    let middle = turned(ray.xz * mix(near, far, 0.35) + heaven.drift.xy) / (TILE * 2.7);
    let patches = textureSampleLevel(noise, noise_sampler, middle, 0.0).a * 0.4;
    let cut = mix(heaven.lit.a, -0.35, storm) - patches;
    let moved = heaven.drift.xy + bend(ray.xz * mix(near, far, 0.35) + heaven.drift.xy);
    let sunward = normalize(heaven.to_the_sun.xz) * 0.24;
    // The light goes around the edge of a cloud in front of the sun.
    let towards = max(dot(ray, heaven.to_the_sun.xyz), 0.0);
    let silver = pow(towards, 10.0) * 0.8;
    let lit = mix(heaven.lit.rgb, heaven.storm.rgb * 1.3, storm);
    let shade = mix(heaven.shade.rgb, heaven.storm.rgb * 0.45, storm);
    var seen = vec3(0.0);
    var clear = 1.0;
    for (var i = 0.0; i < steps; i += 1.0) {
        let along = near + (i + start) * step_size;
        let above = sqrt(along * along + 2.0 * along * EARTH * ray.y + EARTH * EARTH) - EARTH;
        let up = clamp((above - 1.0) / THICK, 0.0, 1.0);
        let place = ray.xz * along + moved;
        let cloud = thickness(place, up, cut, lod);
        let here = cloud.x;
        if here > 0.01 {
            // More cloud between here and the sun leaves less light. A weak chip does not look.
            var between = 0.45;
            if heaven.steps > 6.0 {
                between = thickness(place + sunward, min(up + 0.12, 1.0), cut, lod + 1.0).x;
            }
            // From below, a thick cloud is darker than a thin one.
            let light = (1.0 - 0.62 * between) * smoothstep(-0.05, 0.5, up) + 0.5 * (0.75 - cloud.y);
            let color = mix(shade, lit, clamp(light + silver * (1.0 - here), 0.0, 1.0));
            let hides = 1.0 - exp(-here * step_size * 2.8 * sharpness());
            seen += color * hides * clear;
            clear *= 1.0 - hides;
            if clear < 0.02 {
                break;
            }
        }
    }
    let hidden = 1.0 - clear;
    // Damp air lies between the eye and the clouds that stand far away.
    let haze = 1.0 - exp(-near * heaven.horizon.a);
    return vec4(mix(seen, air * hidden, haze), hidden);
}

// Thin clouds of ice, far above the others.
fn high_clouds(ray: vec3<f32>) -> f32 {
    let along = reach(ray.y, HIGH);
    let place = (ray.xz * along + heaven.drift.zw) / (TILE * 2.6);
    let lod = clamp(log2(along * 0.05), 0.0, 4.0);
    let streaks = textureSampleLevel(noise, noise_sampler, place, lod);
    let fine = textureSampleLevel(noise, noise_sampler, place.yx * 2.7, lod + 1.4).b;
    let there = smoothstep(1.0 - heaven.shade.a, 1.25 - heaven.shade.a * 0.6, streaks.a * 0.6 + streaks.b * 0.4);
    return there * (0.45 + 0.55 * fine) * smoothstep(0.02, 0.2, ray.y) * 0.75;
}

fn stars(ray: vec3<f32>) -> f32 {
    let place = ray.xz / (abs(ray.y) + 0.6) * 90.0;
    let cell = floor(place);
    var p = fract(vec3(cell.xyx) * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    let own = fract((p.xxy + p.yzz) * p.zyx);
    let away = length(place - cell - 0.25 - 0.5 * own.xy);
    return step(0.9, own.z) * pow((own.z - 0.9) * 10.0, 3.0) * (1.0 - smoothstep(0.04, 0.16, away));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seen = normalize(in.world_position.xyz - view.world_position.xyz);
    let turn = heaven.turn.xy;
    let ray = vec3(seen.x * turn.x - seen.z * turn.y, seen.y, seen.x * turn.y + seen.z * turn.x);
    let up = max(ray.y, 0.0);
    let jitter = grain(in.position.xy);

    // The dark clouds come from one side, and then lie over the whole sky.
    let side = dot(normalize(ray.xz + vec2(0.0001)), STORM_FROM) * (1.0 - up);
    let storm = smoothstep(0.0, 1.0, clamp(heaven.storm.a * 2.6 - 1.2 + side * 0.8, 0.0, 1.0)
        * step(0.001, heaven.storm.a));

    // Pale above the roofs, and deeper overhead.
    let pale = exp(-up * 8.0);
    var color = mix(heaven.zenith.rgb, heaven.horizon.rgb, pale);
    let towards = max(dot(ray, heaven.to_the_sun.xyz), 0.0);
    // The air around the sun shines too, and the moon has a small ring.
    let ring = mix(pow(towards, 60.0) * 0.25, pow(towards, 6.0) * 0.16 + pow(towards, 90.0) * 0.4, heaven.to_the_sun.w);
    color += heaven.sun.rgb * ring * heaven.sun.a;
    color += vec3(0.8, 0.88, 1.0) * stars(ray) * heaven.zenith.a * smoothstep(0.03, 0.3, up);
    // The haze in front of a cloud has the colour of the air, without the disc of the sun.
    let air = color;
    let disc = mix(smoothstep(0.99986, 0.9999, towards), smoothstep(0.9997, 0.9998, towards), heaven.to_the_sun.w);
    color = mix(color, heaven.sun.rgb * 1.6, disc * heaven.sun.a);

    let thin = high_clouds(ray) * (1.0 - storm);
    color = mix(color, mix(heaven.lit.rgb, heaven.horizon.rgb, 0.25), thin);
    // Under the dark clouds, a paler band stays above the roofs.
    let dark = heaven.storm.rgb * (1.0 + 0.3 * pale);
    color = mix(color, dark, storm);

    let low = low_clouds(vec3(ray.x, up, ray.z), mix(air, dark, storm), storm, jitter);
    color = color * (1.0 - low.a) + low.rgb;
    // Rain hides the clouds above the roofs too. There the sky has the colour of the haze over the land, so
    // that no edge shows between them.
    let haze = mix(heaven.horizon.rgb, heaven.storm.rgb, heaven.storm.a);
    color = mix(color, haze, pale * storm);

    // The haze that hides the land also hides the sky up to over the trees. The film changes the colours of
    // the land and not of the sky, so this haze takes them as they are on the film.
    let hides = heaven.haze.a * (1.0 - smoothstep(HAZE_UP_TO.x, HAZE_UP_TO.y, up));
    if hides > 0.0 {
        color = mix(color, on_film(heaven.haze.rgb), hides);
    }

    // Lightning lights a part of the clouds from the inside.
    if heaven.flash > 0.0 {
        let near_it = max(dot(normalize(ray.xz + vec2(0.0001)), heaven.flash_at), 0.0);
        color += vec3(0.62, 0.7, 1.0) * heaven.flash * pow(near_it, 14.0) * (0.35 + low.a * 0.4) * exp(-up * 2.5);
    }
    // Without this grain, a sky with few colours shows bands.
    return vec4(max(color + (jitter - 0.5) / 255.0 * (0.3 + color), vec3(0.0)), 1.0);
}
