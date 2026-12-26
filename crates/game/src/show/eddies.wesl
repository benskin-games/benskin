// The water of a river that turns: behind the posts of a bridge, and where a brook joins a larger
// river. `eddies.rs` says where.

import benskin::show::street_water::noise;

struct Eddies {
    // The middle of the nearest bridge, how far its posts are from there, and how many there are.
    bridge: vec4<f32>,
    // Where a river joins a larger one, how far down the larger one, and on which side: 0 for none.
    meeting: vec4<f32>,
    // Each post, and half its width.
    posts: array<vec4<f32>, 16>,
};

// The water is dented up to so many metres behind a post in a calm river, and in a wild one.
const DENTED: vec2<f32> = vec2<f32>(4.5, 7.0);
// The water of a brook keeps its own colour for so many metres down the larger river.
const MIXES: f32 = 55.0;

// Water piles up before each post, and swings from side to side behind it. How it tips along x and z,
// then how much foam there is. `ahead` is where the water goes, and `pace` how fast this river is, in
// metres per second.
fn behind_posts(eddies: Eddies, place: vec2<f32>, ahead: vec2<f32>, pace: f32, wild: f32, seconds: f32) -> vec3<f32> {
    let reach = mix(DENTED.x, DENTED.y, wild);
    var tip = vec2(0.0);
    var foam = 0.0;
    if distance(place, eddies.bridge.xy) > eddies.bridge.z + reach {
        return vec3(0.0);
    }
    let aside = vec2(-ahead.y, ahead.x);
    let count = i32(eddies.bridge.w);
    for (var at = 0; at < count; at += 1) {
        let half = eddies.posts[at].z;
        let gap = place - eddies.posts[at].xy;
        let past = dot(gap, ahead);
        let off = dot(gap, aside);
        if past > reach || past < -5.0 * half || abs(off) > 5.0 * half + 0.3 * reach {
            continue;
        }
        // A small wave stands before the post and goes around it.
        let ring = (length(gap) - half * 1.35) / (0.05 + half * 0.4);
        let bow = exp(-ring * ring) * (1.0 - smoothstep(-0.5 * half, 1.5 * half, past));
        tip += normalize(gap + vec2(1e-4)) * bow * 0.22;
        foam = max(foam, bow * 0.3 * smoothstep(0.35, 0.65, noise(place * 9.0 + seconds * 0.8).x));
        if past <= 0.0 {
            continue;
        }
        let fades = (1.0 - past / reach) * smoothstep(0.0, half, past);
        // Eddies come off one side of the post, then off the other, and float away.
        let turn = (past - 0.7 * pace * seconds) / (half * 1.6 + 0.12) + f32(at) * 1.9;
        let swing = sin(turn) * half * 0.8 * smoothstep(0.0, 5.0 * half, past);
        let width = half + 0.13 * past;
        let share = (off - swing) / width;
        let inside = exp(-share * share);
        let edge = exp(-7.0 * (abs(share) - 0.9) * (abs(share) - 0.9));
        let floats = vec2(past - 0.7 * pace * seconds, off) + f32(at) * 7.3;
        let lace = noise(floats * vec2(3.1, 7.0)).x * 0.6 + noise(floats * vec2(9.0, 17.0)).x * 0.4;
        foam = max(foam, (edge * 0.8 + inside * 0.35) * fades * smoothstep(0.42, 0.68, lace));
        tip += (aside * cos(turn) * 0.2 + ahead * sin(turn) * 0.1) * inside * fades;
    }
    return vec3(tip, min(foam, 1.0));
}

// Below the mouth of a brook, two waters flow side by side. How much of the brook's own water there is,
// then the foam on the line between them. `at` is the place on the river: along it, aside in metres,
// aside as a share.
fn joins(eddies: Eddies, place: vec2<f32>, at: vec4<f32>, pace: f32, seconds: f32) -> vec2<f32> {
    let side = eddies.meeting.w;
    let past = at.x - eddies.meeting.z;
    // The brook itself has other numbers along its way.
    if side == 0.0 || past < -3.0 || past > MIXES || distance(place, eddies.meeting.xy) > 1.3 * MIXES || at.w > 0.5 {
        return vec2(0.0);
    }
    let half = at.y / select(at.z, 1.0, abs(at.z) < 0.01);
    let fades = 1.0 - past / MIXES;
    let floats = vec2(past - 0.7 * pace * seconds, at.y);
    let bends = (noise(floats * vec2(0.45, 0.2)).x - 0.5) * 2.2 * smoothstep(0.0, 9.0, past);
    let line = side * mix(1.0, 0.3, smoothstep(-3.0, 30.0, past)) * half;
    let off = (at.y - line) * side + bends;
    let lace = noise(floats * vec2(2.3, 6.0)).x * 0.6 + noise(floats * vec2(8.0, 15.0)).x * 0.4;
    let foam = exp(-off * off * 7.0) * smoothstep(0.4, 0.66, lace) * fades;
    return vec2(smoothstep(-0.3, 0.9, off) * fades, foam);
}
