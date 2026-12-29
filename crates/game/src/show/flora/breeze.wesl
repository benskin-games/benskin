// What `leafy.wesl` and `portrait.wesl` share: the wind, and how a plant comes and goes with the
// distance.

import bevy_pbr::render::mesh_view_bindings::globals;

// Where the wind blows to in the country.
const WAY: vec3<f32> = vec3(0.83, 0.0, 0.55);

// From -1 to 1. Gusts cross the town, so two trees never move together.
fn wind(at: vec2<f32>, when: f32) -> vec2<f32> {
    let gust = 0.55 + 0.45 * sin(globals.time * 0.37 - dot(at, WAY.xz) * 0.045);
    let slow = sin(globals.time * 1.25 - dot(at, WAY.xz) * 0.21 + when * 1.6);
    let fast = sin(globals.time * 4.3 + when * 6.2832 + at.x * 0.7);
    return vec2(0.35 + 0.65 * slow, fast) * gust;
}

// How long a copy takes to come or go when the camera rides on, in metres. As in `Span::fade`.
fn fade(at: f32) -> f32 {
    return 1.0 + 0.1 * at;
}

// Two steps of detail never have the same holes between their leaves. So all of the one that comes is
// there halfway, and only then the other one begins to go, or the sky would shine through both.
fn early(level: i32) -> i32 {
    if (level < 0) {
        return min(2 * level + 16, 0);
    }
    return max(2 * level - 16, 0);
}

// The colour of a corner as `Plant` wrote it. `flora/packed.rs` packs it: no such corner has an alpha of 1
// or more, and every other one stays as it is.
fn unpacked(color: vec4<f32>) -> vec4<f32> {
    if (color.a >= 1.0) {
        return color;
    }
    let both = round(color.a * 65535.0);
    let until = floor(both / 256.0);
    let distances = vec2(both - until * 256.0, until);
    let metres = distances + max(distances - 96.0, vec2(0.0))
        + max(distances - 176.0, vec2(0.0)) * 10.0;
    let code = metres.x + metres.y * 1024.0;
    return vec4(color.rgb * 2.0, select(code, 1.0, until >= 240.0));
}

// How much of a copy shows, as Bevy counts it: nothing at -16 and 16, and all of it at 0.
fn shows(code: f32, away: f32) -> i32 {
    let until = floor(code / 1024.0);
    let start = code - until * 1024.0;
    if (away >= until) {
        return early(i32(round(clamp((away - until) / fade(until), 0.0, 1.0) * 16.0)));
    }
    if (start == 0.0) {
        return 0;
    }
    return early(i32(round(clamp((away - start) / fade(start), 0.0, 1.0) * 16.0)) - 16);
}

// No triangle of a copy that shows is wider than this, in metres.
const WIDEST: f32 = 9.0;

// Whether a corner belongs to a copy that shows nothing at this distance, and so do the corners next to
// it. The code is the one of `shows`.
fn is_away(code: f32, away: f32) -> bool {
    let until = floor(code / 1024.0);
    let start = code - until * 1024.0;
    return away < start - WIDEST || away > until + fade(until) + WIDEST;
}

// Where no camera sees a corner: the graphics chip leaves out what lies there before it paints.
const NOWHERE: vec4<f32> = vec4(0.0, 0.0, 2.0, 1.0);

// In which order the pixels of a square of four by four go.
const ORDER: array<i32, 16> = array(0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);

// Whether a pixel belongs to the other one of two pictures that share a place. The first one has a
// `level` from 0 to 16, and the second one the same below 0. Bevy has a function like this, but not on a
// chip that cannot fade things.
fn is_of_the_other(pixel: vec2<f32>, level: i32) -> bool {
    let place = vec2<u32>(floor(pixel)) % 4u;
    var order = ORDER;
    let own = order[place.y * 4u + place.x];
    if (level < 0) {
        return (own >= 16 + level);
    }
    return (own < level);
}

// A place of the map, in the metres of the country. `laid` says how far the map is turned, and where its
// zero is.
fn in_the_country(place: vec2<f32>, laid: vec3<f32>) -> vec2<f32> {
    let way = vec2(cos(laid.x), sin(laid.x));
    return vec2(place.x * way.x - place.y * way.y, place.x * way.y + place.y * way.x) + laid.yz;
}

// Where the wind moves a place to, that it moves by so many metres.
fn blown(at: vec3<f32>, when: f32, by: f32, laid: vec3<f32>) -> vec3<f32> {
    let blows = wind(in_the_country(at.xz, laid), when) * by;
    let ahead = in_the_country(WAY.xz, vec3(-laid.x, 0.0, 0.0));
    return at + vec3(ahead.x, 0.0, ahead.y) * blows.x + vec3(0.0, 0.5, 0.0) * blows.y;
}
