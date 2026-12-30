// What floats down a river. `open_water.wesl` draws the water under it.

import benskin::show::street_water::hash;

// A lane of leaves is this wide, and one leaf or none has this much of it, in metres.
const LANE: f32 = 0.7;
const LEAF_EVERY: f32 = 2.6;
// Leaves are seen up to here, in metres.
const LEAVES_SEEN: f32 = 26.0;
const LEAF_GREEN: vec3<f32> = vec3<f32>(0.09, 0.14, 0.03);
const LEAF_DRY: vec3<f32> = vec3<f32>(0.3, 0.17, 0.05);

// Leaves that float down a river: their share of the pixel, and which colour they have. `pace` is the
// speed of the fastest water.
fn leaves(place: vec4<f32>, pace: f32, seconds: f32) -> vec2<f32> {
    let lane = floor(place.y / LANE);
    let own = hash(vec2(lane, 3.7));
    // The whole lane goes at one speed.
    let steady = pace * (0.55 + 0.35 * own.x);
    let way = (place.x - steady * seconds) / LEAF_EVERY + own.y * 40.0;
    let one = hash(vec2(floor(way), lane));
    if one.x > 0.4 || abs(place.z) > 0.92 {
        return vec2(0.0);
    }
    let from_it = vec2(
        (fract(way) - 0.2 - 0.6 * one.y) * LEAF_EVERY,
        (fract(place.y / LANE) - 0.3 - 0.4 * one.z) * LANE,
    );
    let turn = one.y * 40.0 + seconds * (one.z - 0.5) * 0.5;
    let ahead = vec2(cos(turn), sin(turn));
    let lies = vec2(dot(from_it, ahead), dot(from_it, vec2(-ahead.y, ahead.x)));
    let size = 0.05 + 0.07 * one.z;
    let round = length(lies * vec2(1.0, 2.3)) / size;
    return vec2(1.0 - smoothstep(0.8, 1.0, round), one.y);
}
