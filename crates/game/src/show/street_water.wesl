// What all water on the street has in common: rings of drops, small waves, and the sky in it.
// `water.wesl` draws the puddles with it, and `wet.wesl` the water on the road.

import benskin::show::country::corner;
import bevy_pbr::render::mesh_view_bindings::{fog, view};

fn hash(at: vec2<f32>) -> vec3<f32> {
    // Small numbers only: the chips of weak phones lose the rest.
    var p = fract(vec3<f32>(at.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yzz) * p.zyx);
}

// Its height, from 0 to 1, then how it tips along x and z.
fn noise(at: vec2<f32>) -> vec3<f32> {
    let cell = floor(at);
    let part = at - cell;
    let ease = part * part * (3.0 - 2.0 * part);
    let tips = 6.0 * part * (1.0 - part);
    let a = corner(cell);
    let b = corner(cell + vec2(1.0, 0.0));
    let c = corner(cell + vec2(0.0, 1.0));
    let d = corner(cell + vec2(1.0, 1.0));
    let twist = a - b - c + d;
    return vec3(
        a + (b - a) * ease.x + (c - a) * ease.y + twist * ease.x * ease.y,
        tips * (vec2(b - a, c - a) + twist * ease.yx),
    );
}

// One drop at a time hits each square of the water, which is `apart` metres wide. How far its ring
// tips the water along x and z, then how white the water is where it hit. A ring is thin, runs out,
// and has a smaller one behind it.
fn drop(at: vec2<f32>, seconds: f32, apart: f32, each_second: f32) -> vec3<f32> {
    let cell = floor(at / apart);
    let own = hash(cell);
    let turns = seconds * each_second * (0.8 + 0.4 * own.x) + own.z * 7.0;
    let age = fract(turns);
    // Another place for each drop.
    let place = hash(cell + floor(turns) % 61.0).xy;
    let away = (at - (cell + 0.3 + 0.4 * place) * apart) / apart;
    let distance = length(away);
    let wave = distance - age * 0.3;
    let height = sin(wave * 48.0) * exp(-wave * wave * 420.0) * (1.0 - age) * (1.0 - age);
    // The water jumps up in a small crown, and falls back at once.
    let crown = exp(-distance * distance * 110.0) * (1.0 - smoothstep(0.05, 0.3, age));
    return vec3(away / max(distance, 0.02) * height, crown);
}

// How the rain beats the water: how it tips along x and z, then how white it is, from 0 to 1. The
// first drops leave single rings. In a downpour there is no still spot between them, and the water
// boils. A weak chip leaves the largest and the smallest drops out.
fn beaten(at: vec2<f32>, seconds: f32, rain: f32, fine: f32) -> vec3<f32> {
    let pours = smoothstep(0.3, 1.0, rain);
    let first = drop(at, seconds, 0.3, 2.6);
    let second = drop(at.yx + 17.3, seconds, 0.18, 3.4).yxz;
    var hits = first * vec3(0.62, 0.62, 0.9) * sqrt(rain) + second * vec3(0.62, 0.62, 0.9) * pours;
    if fine > 0.5 {
        hits += drop(at * mat2x2(0.8, 0.6, -0.6, 0.8) + 5.1, seconds, 0.53, 1.7) * vec3(0.6, 0.6, 1.0) * pours;
        hits += drop(at * mat2x2(0.6, -0.8, 0.8, 0.6) + 31.7, seconds, 0.16, 3.7) * vec3(0.5, 0.5, 0.8) * pours;
    }
    // Between the rings, short waves run against each other.
    let boils = noise(at * 10.0 + vec2(3.1, 1.7) * seconds).yz + noise(at.yx * 13.0 - vec2(2.3, 3.9) * seconds).zy;
    return vec3(hits.xy + boils * 0.05 * pours, min(hits.z, 1.0));
}

// Where the wind blows, along x and z: the way of the dust in `sky/moving.rs`.
const DOWNWIND: vec2<f32> = vec2<f32>(0.992, 0.124);
// How steep the ripples of the strongest gust are.
const GUST: f32 = 0.19;

// How the wind tips the water, along x and z. Gusts run over the water and wrinkle it: short waves
// lie across their way. Between two gusts, the water is almost calm. A weak chip leaves the finest
// ripples out.
fn blown(at: vec2<f32>, seconds: f32, wind: f32, fine: f32) -> vec2<f32> {
    let aside = vec2(-DOWNWIND.y, DOWNWIND.x);
    let own = vec2(dot(at, DOWNWIND), dot(at, aside));
    let gust = smoothstep(0.3, 0.75, noise(own * vec2(0.28, 0.4) - vec2(1.1 * seconds, 0.0)).x);
    // A wave across the wind is longer than the way from one to the next.
    var tip = noise(own * vec2(9.0, 1.7) - vec2(4.5 * seconds, 0.0)).yz * vec2(1.0, 0.2);
    if fine > 0.5 {
        tip += noise(own * vec2(19.0, 3.8) - vec2(7.5 * seconds, 0.4 * seconds)).yz * vec2(0.6, 0.12);
    }
    return (DOWNWIND * tip.x + aside * tip.y) * GUST * wind * mix(0.2, 1.0, gust);
}

// The light of the sky in this direction. The haze has the colour of the sky at the horizon.
fn sky_in(ray: vec3<f32>) -> vec3<f32> {
    // At night the sky is so dark that nobody would see the water: it shines a little more.
    let brightness = dot(fog.base_color.rgb, vec3(0.2126, 0.7152, 0.0722));
    let horizon = fog.base_color.rgb * mix(4.5, 1.0, smoothstep(0.0, 0.2, brightness));
    return horizon * mix(vec3(1.08), vec3(0.55, 0.7, 0.92), sqrt(clamp(ray.y, 0.0, 1.0)));
}

// The sky with clouds, and with houses and trees along the street as a dark band above the horizon.
fn street_in(ray: vec3<f32>) -> vec3<f32> {
    let up = clamp(ray.y, 0.0, 1.0);
    let clouds = noise(ray.xz / (up + 0.25) * 2.2 + 40.0).x;
    let sky = mix(sky_in(ray), sky_in(vec3(0.0)) * 1.2, 0.55 * smoothstep(0.45, 0.8, clouds));
    let roofs = 0.1 + 0.28 * noise(normalize(ray.xz + 0.0001) * 5.0 + 9.0).x;
    return sky * mix(0.4, 1.0, smoothstep(roofs - 0.02, roofs + 0.02, up));
}

// How bright the clouds make the water here, around 1. The clouds of the game are few, and still
// water without any looks like a flat plate. The haze hides them far away.
fn overcast(ray: vec3<f32>, far: f32) -> f32 {
    let at = ray.xz / (max(ray.y, 0.0) + 0.3);
    let clouds = noise(at * 1.6 + 40.0).x * 0.6 + noise(at * 4.3 + 11.0).x * 0.4;
    return mix(1.0, 0.72 + 0.62 * smoothstep(0.25, 0.75, clouds), 1.0 - smoothstep(18.0, 40.0, far));
}

// The same light above water that a downpour beats: too rough to show more than the grey of the sky.
fn blurred(above: vec3<f32>, rain: f32, far: f32) -> vec3<f32> {
    return mix(above, sky_in(vec3(0.0, 0.3, 0.0)), smoothstep(0.3, 1.0, rain) * mix(0.25, 0.6, smoothstep(6.0, 30.0, far)));
}

// The colour of the drops that jump up from the water, in the light of the sky.
fn spatter() -> vec3<f32> {
    return sky_in(vec3(0.0)) * 1.25;
}

// The share of the light that the water mirrors. The flatter the look on it, the more.
fn mirrors(facing: f32) -> f32 {
    let away = 1.0 - clamp(facing, 0.0, 1.0);
    return 0.05 + 0.92 * away * away * sqrt(away);
}

// The middle of the moving water is this far ahead of the camera, in metres.
const AHEAD: f32 = 9.0;
// The steepest wave in the picture of the waves.
const STEEPEST: f32 = 0.5;
// Beyond this distance, the water mirrors only the sky, in metres.
const MIRRORS_UNTIL: f32 = 32.0;

// How much the picture of the waves counts here, from 0 to 1. It repeats beyond its border.
fn waves_reach(at: vec2<f32>, span: f32) -> f32 {
    let ahead = normalize(-view.world_from_view[2].xz + vec2(0.0, 0.00001)) * AHEAD;
    let away = abs(at - view.world_position.xz - ahead);
    return 1.0 - smoothstep(0.38, 0.47, max(away.x, away.y) / max(span, 0.001));
}

// How the water tips along x and z, and how much something stirred it, from a pixel of the waves.
fn stirred(pixel: vec4<f32>) -> vec3<f32> {
    return vec3((pixel.xy * 255.0 - 128.0) / 127.0 * STEEPEST, pixel.z);
}

// Where in the picture of the mirror to look. The waves move it, more where the water is close.
fn mirror_place(on_screen: vec2<f32>, tip: vec2<f32>, far: f32) -> vec2<f32> {
    let shift = clamp(tip * vec2(0.3, 0.5), vec2(-0.07), vec2(0.07)) / (1.0 + 0.12 * far);
    return clamp(on_screen / view.viewport.zw + shift, vec2(0.002), vec2(0.998));
}

// How well the picture of the mirror fits water of this height, from 0 to 1.
fn mirror_fits(height: f32, level: f32, far: f32) -> f32 {
    return (1.0 - smoothstep(0.7, 1.0, far / MIRRORS_UNTIL))
        * (1.0 - smoothstep(0.25, 0.7, abs(height - level)));
}

// The sky is brighter on one side than on the other, so each side of a wave has another light.
const BRIGHT_SIDE: vec2<f32> = vec2<f32>(0.8, 0.6);

fn glitter(eye: vec3<f32>, normal: vec3<f32>, ray: vec3<f32>) -> f32 {
    return clamp(1.0 + 3.5 * (eye.y - ray.y) + 5.0 * dot(normal.xz, BRIGHT_SIDE), 0.3, 2.2);
}

// The share of the sun or the moon that still shines back from wet ground. Clouds hide both while it
// rains: without this, the moon turns a whole street white.
fn through_the_clouds(rain: f32) -> f32 {
    return 1.0 - 0.8 * smoothstep(0.0, 0.3, rain);
}
