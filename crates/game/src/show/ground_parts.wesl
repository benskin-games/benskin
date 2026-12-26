// Small parts of the ground that need no picture, and the numbers it works with: `ground.wesl` puts them together.

import benskin::show::beams::Beams;

// Each colour has a share of something else as its last number.
struct Soil {
    // Loose and dry, then how many pebbles.
    loose: vec4<f32>,
    // Packed and dry, then how many stones as large as a fist.
    firm: vec4<f32>,
    // Soaked, then how much it cracks when dry.
    mud: vec4<f32>,
    // Its stones, then how soft it is.
    stone: vec4<f32>,
    // The share of the rain that it drinks.
    rain: vec4<f32>,
};

struct Water {
    // How wet the ground is, from 0 to 1.
    film: f32,
    // How hard it rains, from 0 to 1.
    rain: f32,
    // How strong the wind is, from 0 to 1, then the share of the sunlight that the shade takes away.
    wind: f32,
    shade: f32,
    dust: vec4<f32>,
    asphalt: vec4<f32>,
    // The grey of concrete, then 1 once the photos of the ground are there.
    paving: vec4<f32>,
    paint: vec4<f32>,
    sand: vec4<f32>,
    grass: vec4<f32>,
    // The kinds of earth of the map: `soil_look.rs`.
    soils: array<Soil, 4>,
    // The place of the first texel of the cover, and its number of texels.
    cover_from: vec2<f32>,
    cover_size: vec2<f32>,
    // Width of the square where the water moves, in metres: 0 without one.
    span: f32,
    // 1 when the picture of the mirror is there, else 0, and the height of the water it is for.
    mirrors: f32,
    level: f32,
    // 1 for the finest ground, which only a graphics card can pay for, else 0.
    rich: f32,
    // The lamps that light the road or show on it.
    beams: Beams,
};

// Half the width of a painted line, in metres.
const LINE: f32 = 0.07;

// From `place` to the turned one, which hides where a picture repeats, and back.
fn turn(place: vec2<f32>) -> vec2<f32> {
    return vec2(place.x * 0.8 - place.y * 0.6, place.x * 0.6 + place.y * 0.8);
}

fn turn_back(turned: vec2<f32>) -> vec2<f32> {
    return vec2(turned.x * 0.8 + turned.y * 0.6, turned.y * 0.8 - turned.x * 0.6);
}

// How much of a pixel a line covers, when its middle is `away` metres from here.
fn line(away: f32, pixel: f32) -> f32 {
    let half = max(LINE, pixel * 0.5);
    return (1.0 - smoothstep(half - pixel * 0.5, half + pixel * 0.5, abs(away))) * LINE / half;
}

// `smoothstep`, but never sharper than one pixel. A stone with a sharper edge is there in one frame and
// gone in the next one while the camera moves, and the whole ground flickers.
fn edge_of(low: f32, high: f32, value: f32) -> f32 {
    let middle = (low + high) / 2.0;
    let half = max((high - low) / 2.0, 0.75 * fwidth(value));
    return smoothstep(middle - half, middle + half, value);
}

// Three numbers from 0 to 1 for a square of the ground.
fn dice(square: vec2<f32>) -> vec3<f32> {
    var it = fract(vec3(square.xyx) * vec3(0.1031, 0.1030, 0.0973));
    it += dot(it, it.yxz + 33.33);
    return fract((it.xxy + it.yzz) * it.zyx);
}

// How far inside a patch of new tar a place is, in metres. Workers cut a square around a hole and
// fill it. `often` is the share of the squares of the map that have one.
fn mended(place: vec2<f32>, often: f32) -> f32 {
    let square = floor(place / 6.0);
    let own = dice(square);
    let half = 0.5 + 1.1 * own.yz;
    let middle = 1.8 + 2.4 * own.zx;
    let away = abs(place - square * 6.0 - middle) - half;
    return select(-1.0, -max(away.x, away.y), own.x < often);
}
