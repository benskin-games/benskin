// Drops of rain on the picture. Each one shows the street behind it upside down, as a real drop does.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct LensDrops {
    // How many there are, from 0 to 1.
    amount: f32,
    seconds: f32,
    // How many times wider than high the picture is.
    aspect: f32,
    padding: f32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var nearest: sampler;
@group(0) @binding(2) var<uniform> drops: LensDrops;

// Small drops for each height of the picture, how long one stays in seconds, and its largest radius as
// a share of its square.
const SMALL: f32 = 13.0;
const STAYS: f32 = 5.0;
const SMALL_RADIUS: f32 = 0.3;
// Columns of drops that run down for each height of the picture, how many squares are above each other,
// and how long a drop needs for its square, in seconds.
const COLUMNS: f32 = 9.0;
const SQUARES: f32 = 2.0;
const RUNS: f32 = 3.2;
// Share of the squares that hold a drop, at the edge of the picture.
const FULL: vec2<f32> = vec2(0.55, 0.65);
// How far a drop moves what is behind it, in heights of the picture.
const BENDS: f32 = 0.07;

fn chance(at: vec3<f32>) -> vec4<f32> {
    var p = fract(at.xyzx * vec4(0.1031, 0.1030, 0.0973, 0.1099));
    p += dot(p, p.wzxy + 33.33);
    return fract((p.xxyz + p.yzzw) * p.zywx);
}

// The player looks at the road in the middle, and at the signs for the thumbs at the lower edge. No drop
// hides them.
fn room(place: vec2<f32>) -> f32 {
    let uv = vec2(place.x / drops.aspect, place.y);
    let from_road = length((uv - vec2(0.5, 0.55)) * vec2(1.5, 1.25));
    return smoothstep(0.24, 0.72, from_road) * (1.0 - smoothstep(0.62, 0.78, uv.y));
}

// No drop is quite round. This makes it narrower and wider around its middle.
fn uneven(inside: vec2<f32>, dice: f32) -> f32 {
    let turn = atan2(inside.y, inside.x + 0.0001);
    return 1.12 + 0.1 * sin(turn * 2.0 + dice * 40.0) + 0.07 * sin(turn * 3.0 + dice * 90.0);
}

// The place inside a drop, from -1 to 1 on each axis, and how much of a drop is here.
fn small(place: vec2<f32>) -> vec3<f32> {
    let square = floor(place * SMALL);
    let first = chance(vec3(square, 1.0));
    let life = drops.seconds / STAYS + first.x;
    let dice = chance(vec3(square, floor(life) + 2.0));
    let middle = square + 0.5 + (dice.xy - 0.5) * 0.4;
    if dice.z > FULL.x * drops.amount * room(middle / SMALL) {
        return vec3(0.0);
    }
    let age = fract(life);
    let radius = SMALL_RADIUS * mix(0.35, 1.0, dice.w) * min(age * 14.0, 1.0) * (1.0 - age * age);
    let inside = (place * SMALL - middle) / max(radius, 0.001);
    return vec3(inside, 1.0 - smoothstep(0.8, 1.0, length(inside) * uneven(inside, dice.w)));
}

// The same for a drop that runs down, with the thin wet line that it leaves above it.
fn running(place: vec2<f32>) -> vec3<f32> {
    let column = floor(place.x * COLUMNS);
    let shifted = place.y * SQUARES + chance(vec3(column, 7.0, 3.0)).x;
    let square = vec2(column, floor(shifted));
    let life = drops.seconds / RUNS + chance(vec3(square, 4.0)).x;
    let dice = chance(vec3(square, floor(life) + 5.0));
    let top = vec2((column + 0.5) / COLUMNS, place.y - fract(shifted) / SQUARES);
    if dice.z > FULL.y * drops.amount * room(top + vec2(0.0, 0.5 / SQUARES)) {
        return vec3(0.0);
    }
    // It waits, runs, and waits again.
    let age = fract(life);
    let down = mix(0.12, 0.88, smoothstep(0.15, 0.9, age + 0.05 * sin(age * 25.0)));
    let here = vec2(fract(place.x * COLUMNS) - 0.5, (fract(shifted) - down) * COLUMNS / SQUARES);
    let aside = (dice.x - 0.5) * 0.4 + 0.05 * sin(shifted * 21.0 + dice.y * 6.0);
    let fades = min(age * 10.0, 1.0) * (1.0 - smoothstep(0.88, 1.0, age));
    let away = here - vec2(aside, 0.0);
    let radius = mix(0.13, 0.2, dice.w) * fades;
    let inside = away / max(vec2(radius, radius * 1.35), vec2(0.001));
    let drop = 1.0 - smoothstep(0.8, 1.0, length(inside));
    let line = (1.0 - smoothstep(0.4, 1.0, abs(away.x) / max(radius * 0.4, 0.001)))
        * smoothstep(-1.6, 0.0, away.y) * step(away.y, 0.0) * step(0.1, fract(shifted));
    if drop > 0.0 {
        return vec3(inside, drop);
    }
    return vec3(away.x / max(radius * 0.4, 0.001) * 0.4, 0.0, line * 0.6);
}

// Water blurs what is behind it.
fn soft(uv: vec2<f32>) -> vec4<f32> {
    let pixel = 1.5 / vec2<f32>(textureDimensions(picture));
    var sum = vec4(0.0);
    for (var i = 0; i < 4; i++) {
        let side = vec2(f32(i & 1), f32(i >> 1)) * 2.0 - 1.0;
        sum += textureSampleLevel(picture, nearest, clamp(uv + side * pixel, vec2(0.001), vec2(0.999)), 0.0);
    }
    return sum / 4.0;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let clear = textureSampleLevel(picture, nearest, in.uv, 0.0);
    let place = vec2(in.uv.x * drops.aspect, in.uv.y);
    let runs = running(place);
    let stays = small(place);
    let drop = select(stays, runs, runs.z >= stays.z);
    if drop.z <= 0.0 {
        return clear;
    }
    let far = length(drop.xy);
    let aside = -drop.xy * (0.4 + 0.6 * far) * BENDS;
    var water = soft(in.uv + vec2(aside.x / drops.aspect, aside.y)).rgb;
    // The sky is upside down in it too: its lower edge is light, and its upper edge dark.
    water *= 1.0 + 0.35 * drop.y * smoothstep(0.3, 1.0, far);
    water += 0.1 * (1.0 - smoothstep(0.0, 0.25, length(drop.xy - vec2(-0.35, -0.45))));
    return vec4(mix(clear.rgb, water, drop.z), clear.a);
}
