// Moss on the roofs. Where it grows depends only on the place in the country, so a house keeps its moss at
// every distance. `roof_garden/moss.rs` has the same rule, for the plants that grow on it.

import benskin::show::sun_map::noise;

// How much of a pattern shows whose details are this many to a metre. Below a pixel, it would crawl.
fn shows(per_metre: f32, pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.7, per_metre * pixel);
}

struct Moss {
    // How much of the roof it hides, from 0 to 1, and how much of the green film around it shows.
    cover: f32,
    film: f32,
    color: vec3<f32>,
    // How high it stands, in metres.
    height: f32,
}

// How far the moss is over the place where it begins. Some roofs are damp, and most are not.
fn thick(at: vec2<f32>) -> f32 {
    let damp = smoothstep(0.55, 0.83, noise(at * 0.061 + 71.0));
    let patches = noise(at * 1.1 + 13.0) * 0.6 + noise(at * 4.3 + 5.0) * 0.4;
    return patches - 1.0 + 0.66 * damp;
}

// The moss on a roof, seen from above at this place of the country, in metres.
fn moss(at: vec2<f32>, pixel: f32) -> Moss {
    let grain = noise(at * 23.0);
    let fine = noise(at * 71.0 + 3.0);
    let tone = noise(at * 2.7 + 29.0);
    let tips = noise(at * 190.0 + 7.0);
    let here = thick(at) + 0.10 * (grain - 0.5) * shows(23.0, pixel)
        + 0.07 * (fine - 0.5) * shows(71.0, pixel);
    var it: Moss;
    it.cover = smoothstep(0.0, 0.05 + pixel, here);
    it.film = smoothstep(-0.16, 0.02, here) * 0.5;
    let light = 0.15 + 0.65 * tone + 0.45 * (grain - 0.5) * shows(23.0, pixel)
        + 1.0 * (fine - 0.5) * shows(71.0, pixel) + 0.9 * (tips - 0.5) * shows(190.0, pixel);
    it.color = mix(vec3(0.026, 0.042, 0.010), vec3(0.135, 0.165, 0.030), clamp(light, 0.0, 1.0));
    // Cushions: high in their middle, and round at their edge.
    let rise = smoothstep(0.02, 0.22, here);
    it.height = rise * (0.012 + 0.010 * grain * shows(23.0, pixel)
        + 0.005 * fine * shows(71.0, pixel) + 0.0015 * tips * shows(190.0, pixel));
    return it;
}
