// The light that the lamps of bikes and cars throw on the road. `beams.rs` fills the list, and has
// the same sums for its tests.
//
// A lamp hangs so low that its true light would burn the road in front of the wheel and leave the
// rest dark. So the light has its true place and direction, and fades as slowly as a driver sees it.

struct Beam {
    // The middle of the glass, then how bright its light is.
    at: vec4<f32>,
    // Where it points, then how far it reaches, in metres.
    ahead: vec4<f32>,
    // Its right side, then how much its light spreads for each metre ahead.
    right: vec4<f32>,
    // Its colour, then nothing.
    color: vec4<f32>,
};

// A lamp that shows on wet ground, whether it lights the road or not.
struct Gleam {
    // The middle of the lamp, then how bright it is.
    at: vec4<f32>,
    // Its colour, then nothing.
    color: vec4<f32>,
};

struct Beams {
    all: array<Beam, 8>,
    gleams: array<Gleam, 8>,
    // How many beams shine, then how many gleams, then nothing.
    used: vec4<f32>,
};

// Holes and stones take their light and their shade from this far above the lamp, in metres. From
// the lamp itself, every small stone would hide the road behind it.
const SHADES_FROM: f32 = 2.9;

// The light is a little wide from the start, as if it came from this far behind the glass, in metres.
const GLASS: f32 = 0.4;

// How bright this lamp makes ground that faces along `normal`.
fn thrown(beam: Beam, place: vec3<f32>, normal: vec3<f32>) -> f32 {
    let way = place - beam.at.xyz;
    let along = dot(way, beam.ahead.xyz);
    let far = length(way) / beam.ahead.w;
    if along < 0.05 || far > 1.0 {
        return 0.0;
    }
    let aside = dot(way, beam.right.xyz) / (along + GLASS) / beam.right.w;
    let up = dot(way, cross(beam.right.xyz, beam.ahead.xyz)) / along;
    let middle = aside * aside;
    let spread = 0.6 * exp(-8.0 * middle) + 0.4 * exp(-1.2 * middle);
    let height = smoothstep(-2.0, -0.35, up) * (1.0 - smoothstep(0.1, 0.3, up));
    let fades = 1.0 - far * far;
    let to_light = normalize(vec3(0.0, SHADES_FROM, 0.0) - way);
    let shade = clamp(dot(normal, to_light) / max(to_light.y, 0.25), 0.0, 1.8);
    return beam.at.w * spread * height * fades * fades * shade;
}

// The long streak of this lamp on wet ground, for an eye that looks along `ray` after the water
// turned it back.
fn streak(beam: Beam, place: vec3<f32>, ray: vec3<f32>) -> f32 {
    let way = beam.at.xyz - place;
    // Most lamps shine another way, or the eye looks away from them.
    if dot(beam.ahead.xyz, way) >= 0.0 || dot(ray.xz, way.xz) <= 0.0 {
        return 0.0;
    }
    let far = length(way);
    let towards = dot(beam.ahead.xyz, -way / far);
    return beam.at.w * drawn_out(way, far, ray) * towards
        * (1.0 - smoothstep(0.4, 1.0, far / beam.ahead.w));
}

// The same for a street lamp, a bulb, a fire or a tail lamp.
fn gleaming(gleam: Gleam, place: vec3<f32>, ray: vec3<f32>) -> f32 {
    let way = gleam.at.xyz - place;
    if dot(ray.xz, way.xz) <= 0.0 {
        return 0.0;
    }
    return gleam.at.w * drawn_out(way, length(way), ray);
}

// Small waves draw the picture of a lamp out towards the eye, and hardly to its sides.
fn drawn_out(way: vec3<f32>, far: f32, ray: vec3<f32>) -> f32 {
    let turned = dot(normalize(ray.xz), normalize(way.xz));
    return smoothstep(0.98, 1.0, turned) * exp(-7.0 * abs(ray.y - way.y / far));
}
