// The rain that runs off a street. It gathers in a brown stream along each side of the road and runs
// down the slope: into the next street, and in the end into a river. `wet.wesl` draws it as water.

import benskin::show::country::in_the_country;
import benskin::show::ground::{cover_map, cover_sampler, water};
import benskin::show::street_water::noise;

// How far a stream is from the middle of the road, and how far it wanders to each side, in metres.
const BESIDE: f32 = 4.75;
const WANDERS: f32 = 0.55;
// Half the width of the thinnest and of the widest stream, in metres.
const THIN: f32 = 0.1;
const WIDE: f32 = 0.36;
// Where the ground is level, water still finds its way: to the sea, which is this way.
const SEAWARD: vec2<f32> = vec2<f32>(0.012, 0.03);
// How fast it runs on level ground, and what a steep street adds, in metres per second.
const SLOW: f32 = 0.55;
const STEEP: f32 = 1.5;
// The small waves move this long with the stream, then start again where they were, in seconds.
const CARRIED: f32 = 1.6;
// Beyond this distance, a stream is thinner than a pixel, in metres.
const SEEN: f32 = 70.0;

struct Stream {
    // How much of the ground here it covers, from 0 to 1.
    covers: f32,
    // How it tips along x and z, and how white its foam is, from 0 to 1.
    tip: vec2<f32>,
    foam: f32,
};

// How far this place is from the middle of the nearest road, in metres.
fn from_the_road(place: vec2<f32>) -> f32 {
    let on_the_map = (place - water.cover_from + 0.5) / water.cover_size;
    return textureSampleLevel(cover_map, cover_sampler, on_the_map, 0, 0.0).b * 8.0;
}

// Small waves that the stream pulls long: the mean of three places one behind the other.
fn pulled(at: vec2<f32>, along: vec2<f32>) -> vec3<f32> {
    return (noise(at * 9.0) + noise((at + along * 0.13) * 9.0) + noise((at - along * 0.13) * 9.0)) / 3.0;
}

// The stream at `place`, where the ground faces `normal`.
fn runoff(place: vec2<f32>, normal: vec3<f32>, seconds: f32, far: f32) -> Stream {
    var stream = Stream(0.0, vec2(0.0), 0.0);
    // It swells with the rain, and runs on for a while after it.
    let runs = water.film * water.film * (0.35 + 0.65 * water.rain);
    if runs < 0.03 || water.cover_size.x <= 0.0 || far > SEEN {
        return stream;
    }
    let away = from_the_road(place) - BESIDE;
    if abs(away) > WANDERS + WIDE * 1.5 {
        return stream;
    }
    let at = in_the_country(place);
    let bend = (noise(at * 0.3 + 3.0).x - 0.5) * 2.0 * WANDERS;
    let half = mix(THIN, WIDE, runs) * (0.3 + 1.4 * noise(at * 0.55 + 21.0).x);
    let blur = 0.05 + 0.004 * far;
    let ragged = (noise(at * 1.9).x - 0.5) * 0.3 + (noise(at * 5.0).x - 0.5) * 0.14;
    stream.covers = (1.0 - smoothstep(half - blur, half + blur, abs(away - bend) + ragged))
        * smoothstep(0.03, 0.15, runs) * (1.0 - smoothstep(0.6, 1.0, far / SEEN));
    if stream.covers <= 0.0 {
        return stream;
    }

    let rises = vec2(
        from_the_road(place + vec2(0.8, 0.0)) - from_the_road(place - vec2(0.8, 0.0)),
        from_the_road(place + vec2(0.0, 0.8)) - from_the_road(place - vec2(0.0, 0.8)),
    );
    var along = vec2(-rises.y, rises.x) / max(length(rises), 0.05);
    let falls = dot(normal.xz + SEAWARD, along);
    along *= sign(falls);
    let flow = along * (SLOW + STEEP * smoothstep(0.02, 0.3, abs(falls)));
    // Two copies take turns, so that nobody sees one jump back.
    let turn = fract(seconds / CARRIED);
    let other = fract(turn + 0.5);
    let one = pulled(place - flow * turn * CARRIED, along);
    let two = pulled(place + 23.7 - flow * other * CARRIED, along);
    let wave = mix(one, two, abs(1.0 - 2.0 * turn));
    let near = 1.0 - smoothstep(0.15, 0.5, far / SEEN);
    stream.tip = wave.yz * 0.22 * near;
    stream.foam = smoothstep(0.62, 0.78, wave.x) * runs * near;
    return stream;
}
