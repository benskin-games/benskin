// The water of a lake: wind that wrinkles it in patches, and a wide mirror. `open_water.wesl` draws the
// rivers and the sea, and takes this for the lakes and for the calm parts of its rivers.

import bevy_pbr::render::mesh_view_bindings::view;
import benskin::show::street_water::{DOWNWIND, noise};

// The lake carries less earth than a river: the light that comes back from shallow and from deep water.
const LAKE_SHALLOW: vec3<f32> = vec3<f32>(0.2, 0.135, 0.06);
const LAKE_DEEP: vec3<f32> = vec3<f32>(0.075, 0.068, 0.036);
// How it tints what it mirrors.
const LAKE_TINT: vec3<f32> = vec3<f32>(0.93, 0.9, 0.83);
// How quickly it hides its bed, per metre.
const LAKE_MURKY: f32 = 2.4;
// Up to here open water mirrors the houses, and from here on only the sky, in metres.
const MIRRORS_FAR: vec2<f32> = vec2<f32>(220.0, 320.0);
// How far in the picture of the mirror a wave of a slope of 1 looks, aside and up.
const SHIFTS: vec2<f32> = vec2<f32>(0.3, 0.8);

// `banks_view/sheet.rs` writes a share of this much for a lake: no river is that far aside.
fn is_lake(share: f32) -> f32 {
    return smoothstep(4.0, 8.0, share);
}

// Where a breath of wind touches the water, from 0 to 1. Between these patches it lies as smooth as glass.
fn breath(at: vec2<f32>, seconds: f32, wind: f32) -> f32 {
    let own = vec2(dot(at, DOWNWIND), dot(at, vec2(-DOWNWIND.y, DOWNWIND.x)));
    let wide = noise(own * vec2(0.016, 0.034) - vec2(0.02 * seconds, 0.0)).x;
    let small = noise(own * vec2(0.055, 0.12) - vec2(0.05 * seconds, 3.0)).x;
    return smoothstep(0.62 - 0.4 * wind, 0.82 - 0.3 * wind, wide * 0.65 + small * 0.35);
}

// One kind of wave: how it tips the water, then how steep the part is that is thinner than a pixel.
// `each` says how many are in a metre along the wind, and `pixel` how many metres are in a pixel.
fn wave(own: vec2<f32>, each: f32, runs: f32, steep: f32, pixel: f32) -> vec3<f32> {
    let seen = 1.0 - smoothstep(0.35, 1.0, pixel * each);
    let tip = noise(vec2(own.x * each - runs, own.y * each * 0.42 + each * 9.0)).yz * vec2(1.0, 0.42);
    return vec3(tip * steep * seen, steep * (1.0 - seen));
}

// How the wind tips the water of a lake, along x and z, then how rough it is beyond what one sees.
fn lake_waves(at: vec2<f32>, seconds: f32, touched: f32, pixel: f32) -> vec3<f32> {
    let aside = vec2(-DOWNWIND.y, DOWNWIND.x);
    let own = vec2(dot(at, DOWNWIND), dot(at, aside));
    // The rows bend, or they would look combed.
    let bent = own + (noise(own * 0.21).yz * 0.5);
    // Two rows of long waves cross, so that no pattern shows.
    let crossed = vec2(own.x * 0.86 + own.y * 0.51, own.y * 0.86 - own.x * 0.51);
    let all = wave(bent, 0.45, 0.35 * seconds, 0.016 + 0.012 * touched, pixel)
        + wave(crossed, 1.1, 0.75 * seconds, 0.014 + 0.03 * touched, pixel)
        + wave(bent, 2.9, 1.6 * seconds, 0.008 + 0.055 * touched, pixel)
        + wave(crossed, 7.0, 3.1 * seconds, 0.05 * touched, pixel);
    return vec3(DOWNWIND * all.x + aside * all.y, all.z);
}

// How well the picture of the mirror fits open water of this height, from 0 to 1.
fn fits_far(height: f32, level: f32, far: f32) -> f32 {
    return (1.0 - smoothstep(MIRRORS_FAR.x, MIRRORS_FAR.y, far))
        * (1.0 - smoothstep(0.25, 0.7, abs(height - level)));
}

// What the water mirrors here. A wave that leans to the player shows what is higher up, so rough water
// draws a house out into a long stain. `rich` chips look at more than one place for that.
fn mirrored_far(
    picture: texture_2d<f32>, how: sampler, on_screen: vec2<f32>, tip: vec2<f32>, rough: f32, rich: f32,
) -> vec3<f32> {
    let right = normalize(view.world_from_view[0].xz + vec2(0.00001, 0.0));
    let ahead = vec2(right.y, -right.x);
    let leans = clamp(vec2(dot(tip, right), dot(tip, ahead)) * SHIFTS, vec2(-0.05), vec2(0.09));
    let at = on_screen / view.viewport.zw + leans + vec2(0.0, 0.2 * rough);
    if rich < 0.5 {
        return textureSampleLevel(picture, how, inside(at), 0.0).rgb;
    }
    let step = vec2(0.0, 0.0012 + 0.3 * rough);
    return textureSampleLevel(picture, how, inside(at), 0.0).rgb * 0.3
        + textureSampleLevel(picture, how, inside(at + step), 0.0).rgb * 0.23
        + textureSampleLevel(picture, how, inside(at - step), 0.0).rgb * 0.23
        + textureSampleLevel(picture, how, inside(at + 2.0 * step), 0.0).rgb * 0.12
        + textureSampleLevel(picture, how, inside(at - 2.0 * step), 0.0).rgb * 0.12;
}

// Turns back at the edges of the picture: a stretched edge would draw stripes.
fn inside(at: vec2<f32>) -> vec2<f32> {
    let back = vec2(0.998) - abs(vec2(0.998) - at);
    return clamp(abs(back), vec2(0.002), vec2(0.998));
}
