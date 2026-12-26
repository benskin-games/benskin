// Single stones on the finest ground. Each one has its own size, shape, turn and colour, stands out
// of the earth like a dome, and throws a small shade. `ground.wesl` says how many lie where.

import benskin::show::ground_parts::dice;
import bevy_pbr::render::mesh_view_bindings::lights;

// The squares that hold one stone at most, for each size of stone, in metres.
const SIZES: vec2<f32> = vec2<f32>(0.07, 0.032);
// How dark the shade beside a stone is.
const SHADE: f32 = 0.5;

struct Stones {
    color: vec3<f32>,
    // The share of a stone here, from 0 to 1.
    covers: f32,
    // Which way it leans along x and z.
    leans: vec2<f32>,
    // What the shade beside it leaves of the light.
    light: f32,
}

// Quartz, basalt, laterite, ochre and grey stones. All have a little of the usual colour of the stones
// of this earth, because its dust lies on them. The same stones as in `pebbles/heap.rs`.
fn kind_of_stone(own: f32, usual: vec3<f32>) -> vec3<f32> {
    var color = vec3(0.27, 0.25, 0.22);
    if own < 0.16 {
        color = vec3(0.6, 0.55, 0.47);
    } else if own < 0.3 {
        color = vec3(0.07, 0.068, 0.072);
    } else if own < 0.52 {
        color = vec3(0.27, 0.07, 0.032);
    } else if own < 0.75 {
        color = vec3(0.46, 0.24, 0.085);
    }
    return mix(color, usual, 0.3);
}

// How far `from_middle` is out of a stone: 0 in its middle and 1 on its border. Broken stones have
// corners, and those of a river have none.
fn out_of(from_middle: vec2<f32>, own: vec3<f32>) -> f32 {
    let turn = own.z * 6.2832;
    let along = vec2(cos(turn), sin(turn));
    let at = vec2(dot(from_middle, along), dot(from_middle, vec2(-along.y, along.x)) * (1.1 + 0.8 * own.y));
    let round = length(at);
    let corners = max(abs(at.x) * 0.92 + abs(at.y) * 0.45, abs(at.y) * 1.05);
    return mix(round, corners, 0.35 + 0.5 * own.x);
}

// Lays the stones of one size over `under`. `share` is how many squares have one.
fn layer(under: Stones, place: vec2<f32>, size: f32, share: f32, usual: vec3<f32>, pixel: f32) -> Stones {
    // A stone thinner than two pixels would flicker.
    let seen = 1.0 - smoothstep(0.2, 0.45, pixel / size);
    if seen <= 0.0 || share <= 0.0 {
        return under;
    }
    let to_sun = lights.directional_lights[0].direction_to_light;
    let away = -to_sun.xz / max(to_sun.y, 0.8) * 0.16;
    let at = place / size;
    // No stone or shade reaches past the middle of the next square, so the four nearest squares are enough.
    let square = floor(at - 0.5);
    var it = under;
    for (var number = 0; number < 4; number++) {
        let other = square + vec2(f32(number % 2), f32(number / 2));
        let own = dice(other + size * 977.0);
        if own.x > share {
            continue;
        }
        let more = dice(other.yx + size * 1543.0 + 31.0);
        let half = 0.2 + 0.28 * more.x * more.x;
        let from_middle = (at - other - 0.3 - 0.4 * more.yz) / half;
        let own_shape = vec3(more.z, own.y, own.z);
        let edge = out_of(from_middle, own_shape);
        let soft = max(pixel / (size * half), 0.06);
        let covers = (1.0 - smoothstep(1.0 - soft, 1.0 + soft, edge)) * seen;
        let shaded = 1.0 - smoothstep(0.75, 1.25, out_of(from_middle - away / half, own_shape));
        it.light *= 1.0 - SHADE * shaded * seen * (1.0 - covers);
        if covers > 0.0 {
            let own_color = kind_of_stone(own.y, usual) * (0.75 + 0.5 * more.y);
            it.color = mix(it.color, own_color, covers);
            it.leans = mix(it.leans, from_middle * smoothstep(0.25, 1.0, edge) * 0.75, covers);
            it.light = mix(it.light, 1.0, covers);
            it.covers = max(it.covers, covers);
        }
    }
    return it;
}

// The stones at `place`. `many` says how many, from 0 to 1. `pebbles.rs` lays larger ones on them.
fn stones_at(place: vec2<f32>, many: f32, usual: vec3<f32>, pixel: f32) -> Stones {
    var it = Stones(usual, 0.0, vec2(0.0), 1.0);
    it = layer(it, place, SIZES.y, min(many * 1.3, 0.85), usual, pixel);
    return layer(it, place, SIZES.x, min(many * 0.7, 0.5), usual, pixel);
}
