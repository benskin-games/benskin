// What years of rain and hands do to a surface: rust that eats sheets and painted iron and runs down
// from there, and the dirt that water leaves on a painted wall.
//
// `at` is the place on the surface, in metres, as the mesh has it. The simple copy of a house has the
// same places as the full one, so the marks stay where they are when the player comes closer.

import benskin::show::patterns::shows;
import benskin::show::sun_map::{hash, noise};

// Thick rust, fresh rust and what it colours as the rain carries it down, all linear.
const OLD_RUST: vec3<f32> = vec3(0.085, 0.030, 0.014);
const NEW_RUST: vec3<f32> = vec3(0.33, 0.105, 0.028);
const RUST_WATER: vec3<f32> = vec3(0.30, 0.13, 0.05);
// Wood that lost its paint: the sun turns it grey.
const OLD_WOOD: vec3<f32> = vec3(0.19, 0.15, 0.115);
// Soot and the thin green film on a wall that stays wet, linear.
const SOOT: vec3<f32> = vec3(0.050, 0.044, 0.036);
const ALGAE: vec3<f32> = vec3(0.070, 0.082, 0.040);

// How old the house at this place of the country is, from 0 for one that somebody keeps to 1.
fn age_at(at: vec3<f32>) -> f32 {
    return smoothstep(0.25, 0.75, noise(at.xz * 0.045));
}

// Something slow that differs from one house to the next, from 0 to 1. Two houses of one model then rust
// and get dirty at other places.
fn luck_at(at: vec3<f32>) -> f32 {
    return noise(at.xz * 0.31 + 90.0);
}

// The colour, then how much rust covers it, from 0 to 1.
// `detail` is 1 where the chip has time for the lines and the smallest flakes, or else 0.
fn rusty(at: vec2<f32>, color: vec3<f32>, start: f32, grain: f32, pixel: f32, detail: f32) -> vec4<f32> {
    let wide = noise(at * vec2(1.1, 0.7) + 11.0);
    let middle = noise(at * vec2(5.0, 3.2) + 3.0);
    var fine = 0.5;
    let fine_shows = shows(31.0, pixel);
    if detail * fine_shows > 0.0 {
        fine = mix(0.5, noise(at * 31.0), fine_shows);
    }
    let eaten = 0.46 * wide + 0.27 * middle + 0.12 * fine + 0.15 * grain;
    // First a stain under the paint, then the rust itself, dark where it is thick.
    let stain = smoothstep(start - 0.13, start, eaten);
    let rust = smoothstep(start - 0.015, start + 0.02, eaten);
    let thick = smoothstep(start + 0.02, start + 0.16, eaten + 0.10 * (fine - 0.5));
    // The rain takes it down in thin lines from what is eaten above.
    var run = 0.0;
    let run_shows = shows(17.0, pixel);
    // Under whole rust, nobody sees the lines.
    if detail * run_shows * (1.0 - rust) > 0.0 {
        let above = at + vec2(0.0, 0.30);
        let source = 0.46 * noise(above * vec2(1.1, 0.7) + 11.0) + 0.27 * noise(above * vec2(5.0, 3.2) + 3.0) + 0.135;
        let line = noise(vec2(at.x * 17.0, at.y * 0.8));
        run = smoothstep(start - 0.05, start + 0.08, source) * smoothstep(0.42, 0.75, line) * run_shows;
    }
    var now = mix(color, color * 0.55 + RUST_WATER * 0.45, 0.75 * stain);
    now = mix(now, RUST_WATER, 0.7 * run * (1.0 - rust));
    let own = mix(NEW_RUST, OLD_RUST, 0.82 * thick) * (0.65 + 0.5 * fine + 0.35 * grain);
    return vec4(mix(now, own, rust), max(rust, 0.4 * run));
}

// Lines that water left below edges and sills: from 0 to 1. They start at any height, wander a little,
// and get thinner and weaker on their way down.
fn runs_down(at: vec2<f32>, every: f32, long: f32, share: f32, pixel: f32) -> f32 {
    let seen = shows(1.5 / every, pixel);
    if seen <= 0.0 {
        return 0.0;
    }
    let bent = at.x + 0.10 * every * (noise(vec2(at.x * 0.7, at.y * 1.3)) - 0.5);
    let column = floor(bent / every);
    let own = hash(vec2(column, 71.0));
    let up = at.y / long + own * 7.0;
    let number = hash(vec2(column, floor(up) + 13.0));
    let down = 1.0 - fract(up);
    let off = abs(fract(bent / every) - 0.5 - 0.3 * (number - 0.5));
    let half_wide = mix(0.30, 0.07, down) * (0.6 + 0.8 * own);
    let across = 1.0 - smoothstep(0.25 * half_wide, half_wide + pixel / every, off);
    let along = smoothstep(0.0, 0.05, down) * (1.0 - smoothstep(0.25, 1.0, down));
    return across * along * step(number, share) * seen;
}

// The rain throws dust at the foot of a wall.
fn splash(place: vec2<f32>) -> f32 {
    // The dust never reaches higher than this.
    if place.y > 0.82 {
        return 0.0;
    }
    let reach = 0.18 + 0.5 * noise(vec2(place.x * 1.7, 2.0)) + 0.14 * noise(vec2(place.x * 8.0, 4.0));
    return 1.0 - smoothstep(0.1 * reach, reach, place.y);
}

// The dirt on a painted wall. `up` is the height above the ground, in metres, and `age` goes from 0
// to 1. `grain` is how high the plaster stands, from 0 to 1: dirt stays in its hollows.
fn dirty(at: vec2<f32>, up: f32, color: vec3<f32>, age: f32, grain: f32, pixel: f32, detail: f32) -> vec3<f32> {
    let years = 0.55 + 0.45 * age;
    let cloud = noise(at * 0.9 + 31.0) * 0.6 + noise(at * 3.7 + 9.0) * 0.4;
    let wide_runs = runs_down(at, 0.42, 2.7, 0.45 + 0.4 * age, pixel);
    var thin_runs = 0.0;
    if detail > 0.0 {
        thin_runs = runs_down(at + 5.3, 0.13, 1.6, 0.35 + 0.4 * age, pixel);
    }
    let soot = (0.75 * wide_runs + 0.55 * thin_runs) * (0.5 + cloud) + 0.34 * smoothstep(0.42, 0.8, cloud);
    var now = mix(color, SOOT + 0.35 * color, years * min(soot, 0.8) * (1.25 - 0.5 * grain));
    // People lean here, and touch it.
    let hands = smoothstep(0.55, 0.95, up) * (1.0 - smoothstep(1.2, 1.75, up));
    if hands > 0.0 {
        now *= 1.0 - 0.34 * years * hands * smoothstep(0.45, 0.75, noise(at * vec2(1.6, 2.4) + 50.0));
    }
    // The foot of the wall drinks from the ground and never dries: a dark line with an uneven edge.
    // It is 0.63 m high at most.
    if up > 0.63 {
        return now;
    }
    let wet = 0.22 + 0.34 * age * noise(vec2(at.x * 1.3, 3.0)) + 0.07 * noise(vec2(at.x * 9.0, 5.0));
    let damp = 1.0 - smoothstep(0.55 * wet, wet, up);
    return mix(now, ALGAE * (0.7 + 0.6 * cloud) + 0.18 * color, 0.75 * years * damp);
}

// Painted wood: the paint comes off along the grain. `share` is 0 for wood without paint. `grain` is how
// light the photo is, and how high it stands.
fn peeled(at: vec2<f32>, color: vec3<f32>, share: f32, grain: vec2<f32>, pixel: f32) -> vec3<f32> {
    // A dark brown is the wood itself, or tar.
    let is_paint = smoothstep(0.12, 0.25, max(color.r, max(color.g, color.b)));
    let off = noise(at * vec2(9.0, 1.6) + 17.0) * 0.6 + noise(at * vec2(31.0, 5.0)) * 0.4 + 0.2 * (grain.y - 0.5);
    let start = 0.68 - 0.12 * share;
    let gone = smoothstep(start, start + 0.06, off) * is_paint * step(0.001, share) * shows(9.0, pixel);
    return mix(color, OLD_WOOD * grain.x, 0.85 * gone);
}
