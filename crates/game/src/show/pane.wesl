// Windows, shutters and doors that are only painted, for the levels that have no triangles left for
// frames and slats: `soup/dress/painted.rs` finds the faces and has the same numbers.

import benskin::show::patterns::shows;

const ALUMINIUM: vec3<f32> = vec3(0.68, 0.70, 0.69);
const FRAME_WOOD: vec3<f32> = vec3(0.147, 0.065, 0.031);
const BAR_IRON: vec3<f32> = vec3(0.060, 0.051, 0.047);
const PANE_GLASS: vec3<f32> = vec3(0.35, 0.46, 0.47);
const LEAF: i32 = 3;
const DOORWAY: i32 = 4;
const DOOR: i32 = 5;
const WITH_BARS: i32 = 6;

// The colour of glass. It shows the sky, or the street when it leans down. Its light is that of the
// hour, for the sun and the lamps shine on this colour like on any other.
fn glass_color(color: vec3<f32>, normal: vec3<f32>, to_eye: vec3<f32>) -> vec3<f32> {
    let mirrored = reflect(-to_eye, normal);
    let street = vec3(0.17, 0.21, 0.24);
    let sky = mix(vec3(0.62, 0.70, 0.76), vec3(0.25, 0.42, 0.62), smoothstep(0.1, 0.8, mirrored.y));
    let shown = mix(street, sky, smoothstep(-0.30, 0.12, mirrored.y));
    let flat_on = max(dot(normal, to_eye), 0.0);
    return mix(color * 0.38, shown, 0.28 + 0.62 * pow(1.0 - flat_on, 3.0));
}

// How much of a line shows that is this wide, in metres, and has its middle `off` away.
fn line(off: f32, wide: f32, pixel: f32) -> f32 {
    return clamp((0.5 * (wide + pixel) - off) / pixel, 0.0, min(wide / pixel, 1.0));
}

// The colour, then how rough it is. `at` has the kind and the size in its whole parts, and `along` says
// how much it changes from one pixel to the next.
fn pane(at: vec2<f32>, along: vec2<f32>, own: vec3<f32>, normal: vec3<f32>, to_eye: vec3<f32>) -> vec4<f32> {
    let number = round(at);
    var kind = i32(number.x) / 64;
    let half_size = 0.025 * vec2(number.x - 64.0 * f32(kind), number.y);
    let place = (at - number) / 0.45 * half_size;
    let steps = along / 0.45 * half_size;
    let pixel = max(max(steps.x, steps.y), 0.0005);
    let off = half_size - abs(place);
    let edge = min(off.x, off.y);
    if kind == LEAF {
        // Slats that lean outwards: each one throws its shadow on the next.
        let seen = shows(11.0, pixel);
        let slat = mix(0.84, 1.05 - 0.6 * smoothstep(0.62, 0.72, fract(place.y / 0.09)), seen);
        return vec4(own * mix(1.06, slat, smoothstep(0.05, 0.055 + pixel, edge)), 0.88);
    }
    if kind == DOOR {
        // Two panels and a handle.
        let panel = min(off.x - 0.11, min(off.y - 0.12, abs(place.y + 0.1) - 0.06));
        let groove = line(abs(panel), 0.025, pixel);
        let handle = line(abs(half_size.x - 0.09 - place.x), 0.05, pixel) * line(abs(place.y + 0.05), 0.2, pixel);
        return vec4(mix(own * (1.0 - 0.5 * groove), ALUMINIUM, handle), 0.7);
    }
    let has_bars = kind >= WITH_BARS;
    if has_bars {
        kind -= WITH_BARS;
    }
    let is_metal = kind == 1;
    var color = own;
    var roughness = 0.9;
    if kind < 2 {
        color = 0.72 * glass_color(PANE_GLASS, normal, to_eye);
        roughness = 0.12;
        if !is_metal {
            // Slats of glass that turn.
            color *= mix(0.92, 1.1 - 0.5 * smoothstep(0.7, 0.95, fract(place.y / 0.125)), shows(8.0, pixel));
        }
    } else if kind == 2 {
        color = FRAME_WOOD * (1.0 - 0.5 * line(abs(fract(place.x / 0.14) - 0.5) * 0.14, 0.012, pixel));
    }
    // The wall over it throws its shadow on it.
    color *= 1.0 - 0.45 * (1.0 - smoothstep(0.08, 0.2, off.y)) * step(0.0, place.y);
    var frame = 1.0 - smoothstep(0.06 - 0.5 * pixel, 0.06 + 0.5 * pixel, edge);
    if half_size.x > 0.42 && kind != DOORWAY {
        frame = max(frame, line(abs(place.x), 0.05, pixel));
    }
    color = mix(color, select(FRAME_WOOD, ALUMINIUM, is_metal), frame);
    if has_bars {
        let upright = line(abs(fract(place.x / 0.15) - 0.5) * 0.15, 0.016, pixel);
        let across = line(abs(abs(place.y) - 0.62 * half_size.y), 0.022, pixel);
        color = mix(color, BAR_IRON, max(upright, across));
        roughness = mix(roughness, 0.6, max(upright, across));
    }
    return vec4(color, mix(roughness, 0.6, frame));
}
