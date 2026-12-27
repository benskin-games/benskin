// Small helpers for the patterns that a shader draws on a surface.

import benskin::show::sun_map::hash;

// How much of a pattern shows whose details are this many to a metre. Below a pixel, it would crawl.
fn shows(per_metre: f32, pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.7, per_metre * pixel);
}

// Stones in rows, each one half a stone further than the one below: how much of the joint shows here
// from 0 to 1, and a number for the stone.
fn stones(place: vec2<f32>, size: vec2<f32>, joint: f32, pixel: f32) -> vec2<f32> {
    let row = floor(place.y / size.y);
    let shifted = vec2(place.x / size.x + 0.5 * (row - 2.0 * floor(row / 2.0)), place.y / size.y);
    let part = fract(shifted);
    let edge = min(part, 1.0 - part) * size;
    // Wider than a pixel, so that a joint fades and does not crawl.
    let soft = max(joint * 0.6, pixel);
    let near = min(edge.x, edge.y);
    let gap = (1.0 - smoothstep(joint * 0.5, joint * 0.5 + soft, near)) * min(joint * 1.6 / soft, 1.0);
    return vec2(gap * shows(0.5 / size.y, pixel), hash(floor(shifted) + 17.0));
}

// The normal of a surface with these slopes, in metres to a pixel to the east and to the south.
fn bumped(normal: vec3<f32>, east: vec3<f32>, south: vec3<f32>, slope: vec2<f32>) -> vec3<f32> {
    let one = cross(south, normal);
    let other = cross(normal, east);
    let area = dot(east, one);
    let turned = abs(area) * normal - sign(area) * (slope.x * one + slope.y * other);
    return normalize(select(normal, turned, abs(area) > 1e-12));
}
