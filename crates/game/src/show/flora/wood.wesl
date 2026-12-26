// What grows on a trunk, and where its bark is missing. It depends only on the place in the country. So
// two trees are never the same, and one tree looks the same from any distance.

// A number from 0 to 1 that a corner of the net always gives.
fn dice(corner: vec3<i32>) -> f32 {
    let mixed = vec3<u32>(corner) * vec3(374761393u, 668265263u, 2147483647u);
    var one = mixed.x ^ mixed.y ^ mixed.z;
    one = (one ^ (one >> 13u)) * 1274126177u;
    return f32((one ^ (one >> 16u)) & 0xffffu) / 65535.0;
}

// The same between the corners, where it changes little by little.
fn grain(at: vec3<f32>) -> f32 {
    let low = floor(at);
    let share = smoothstep(vec3(0.0), vec3(1.0), at - low);
    let corner = vec3<i32>(low);
    let left = vec4(
        dice(corner), dice(corner + vec3(0, 1, 0)),
        dice(corner + vec3(0, 0, 1)), dice(corner + vec3(0, 1, 1)));
    let right = vec4(
        dice(corner + vec3(1, 0, 0)), dice(corner + vec3(1, 1, 0)),
        dice(corner + vec3(1, 0, 1)), dice(corner + vec3(1, 1, 1)));
    let four = mix(left, right, share.x);
    let two = mix(four.xz, four.yw, share.y);
    return mix(two.x, two.y, share.z);
}

// Pieces of the bark are gone. The wood below is pale and has fibres. The edge of the bark throws a
// shadow on it.
fn peeled(bark: vec3<f32>, at: vec3<f32>, old: f32, rough: f32, fine: f32) -> vec3<f32> {
    let piece = 0.62 * grain(at * vec3(4.6, 1.5, 4.6) + 3.0) + 0.26 * rough + 0.12 * fine;
    let inside = piece - mix(0.92, 0.53, old);
    if (inside <= 0.0) {
        // Its last centimetres stand off and catch the light.
        return bark * (1.0 + 0.25 * smoothstep(-0.05, -0.01, inside));
    }
    let fibres = 0.62 + 0.45 * grain(at * vec3(95.0, 2.2, 95.0)) + 0.25 * grain(at * vec3(38.0, 1.1, 38.0));
    let wood = mix(vec3(0.52, 0.31, 0.15), vec3(0.36, 0.25, 0.15), grain(at * 1.3 + 31.0)) * fibres;
    let shadow = 0.3 + 0.7 * smoothstep(0.0, 0.05, inside);
    return mix(bark, wood * shadow, smoothstep(0.0, 0.012, inside));
}

// Dark mould runs down, moss likes one side, and pale lichen sits on top in small groups.
fn moulded(
    bark: vec3<f32>, at: vec3<f32>, faces: vec3<f32>, damp: f32, rough: f32, fine: f32
) -> vec3<f32> {
    let streak = 0.6 * grain(at * vec3(9.0, 0.7, 9.0) + 71.0) + 0.4 * rough;
    var color = bark * (1.0 - 0.65 * damp * smoothstep(0.52, 0.72, streak));
    let side = 0.5 + 0.5 * dot(faces.xz, vec2(-0.6, 0.8));
    let moss = 0.42 * side + 0.33 * grain(at * vec3(5.0, 2.6, 5.0) + 19.0) + 0.25 * rough + 0.15 * fine;
    let green = vec3(0.08, 0.112, 0.024) * (0.5 + fine);
    color = mix(color, green, 0.92 * damp * smoothstep(0.62, 0.8, moss));
    let spot = 0.35 * grain(at * vec3(2.6, 1.8, 2.6) + 43.0)
        + 0.55 * grain(at * vec3(17.0, 14.0, 17.0) + 90.0)
        + 0.25 * grain(at * vec3(41.0, 36.0, 41.0) + 13.0);
    let pale = vec3(0.27, 0.3, 0.22) * (0.7 + 0.55 * fine);
    return mix(color, pale, 0.8 * damp * smoothstep(0.75, 0.8, spot));
}

// The colour of the bark at a place in the country, linear. `faces` is where it looks to. Only bark that
// `breaks` loses pieces.
fn worn(bark: vec3<f32>, at: vec3<f32>, faces: vec3<f32>, breaks: bool) -> vec3<f32> {
    // Both change over some metres, so that most trees are healthy, and a sick one is sick all over.
    let old = select(0.0, smoothstep(0.54, 0.74, grain(vec3(at.x, 0.0, at.z) * 0.37 + 11.5)), breaks);
    let damp = smoothstep(0.46, 0.7, grain(vec3(at.x, 0.0, at.z) * 0.31 + 57.5));
    if (old + damp == 0.0) {
        return bark;
    }
    let rough = grain(at * vec3(16.0, 5.0, 16.0) + 7.0);
    let fine = grain(at * vec3(31.0, 12.0, 31.0));
    var color = bark;
    if (old > 0.0) {
        color = peeled(color, at, old, rough, fine);
    }
    if (damp > 0.0) {
        color = moulded(color, at, faces, damp, rough, fine);
    }
    return color;
}

// How far the bark stands out, from 0 to 1: long plates with grooves between them, or a smooth skin.
// `close` is 1 where its smallest grains are larger than a pixel.
fn relief(at: vec3<f32>, kind: i32, close: f32) -> f32 {
    var fine = grain(at * vec3(70.0, 20.0, 70.0));
    if (close > 0.0) {
        fine += 0.8 * close * (grain(at * vec3(260.0, 75.0, 260.0)) - 0.5);
    }
    if (kind != 1) {
        return 0.6 + 0.3 * fine;
    }
    let plate = abs(grain(at * vec3(17.0, 2.6, 17.0)) - 0.5) * 2.0;
    let crack = abs(grain(at * vec3(30.0, 9.0, 30.0) + 23.0) - 0.5) * 2.0;
    return smoothstep(0.02, 0.3, plate) * (0.6 + 0.22 * smoothstep(0.0, 0.25, crack)) + 0.16 * fine;
}

struct Skin {
    color: vec3<f32>,
    faces: vec3<f32>,
}

// The bark up close, for a level that can pay for it. `mean` is its colour without any groove. `right`
// and `down` lead to the next pixels, in metres. Where a pixel covers more than a groove, nothing of it
// is left, or it would glitter.
fn carved(
    skin: Skin, mean: vec3<f32>, place: vec3<f32>, right: vec3<f32>, down: vec3<f32>, kind: i32
) -> Skin {
    let near = 1.0 - smoothstep(0.006, 0.03, length(right) + length(down));
    if (near <= 0.0) {
        return skin;
    }
    let close = 1.0 - smoothstep(0.0015, 0.004, length(right) + length(down));
    // No groove is straight, their edges are ragged, and some plates are paler.
    let bend = grain(place * vec3(5.0, 3.0, 5.0) + 5.0);
    let at = place + 0.05 * bend + 0.02 * grain(place * vec3(48.0, 26.0, 48.0) + 61.0);
    let here = relief(at, kind, close);
    let deep = 0.016 * near;
    let along = deep * (relief(at + right, kind, close) - here);
    let below = deep * (relief(at + down, kind, close) - here);
    let one = cross(down, skin.faces);
    let two = cross(skin.faces, right);
    let size = dot(right, one);
    let slope = sign(size) * (along * one + below * two);
    let faces = normalize(max(abs(size), 1e-12) * skin.faces - slope);
    // The grooves take the place of those that the picture of the bark has.
    let picture = select(skin.color, mix(skin.color, mean, 0.75), kind == 1);
    let light = 0.3 + 1.15 * here + 0.3 * (bend - 0.5);
    return Skin(mix(skin.color, picture * light, near), faces);
}
