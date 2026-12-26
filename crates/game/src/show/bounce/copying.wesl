// Makes a sharp or a softer copy of what the small camera saw, for `copying.rs`.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Numbers {
    // One step of light on the screen is this much in the picture.
    share: f32,
    // How many times to look along each side of a pixel. Each look covers two by two pixels.
    looks: f32,
    room: vec2<f32>,
}

@group(0) @binding(0) var seen: texture_2d<f32>;
@group(0) @binding(1) var seen_sampler: sampler;
@group(0) @binding(2) var<uniform> numbers: Numbers;

// Whether each part is a number and has an end. It reads the bits, because a compiler may take away a
// comparison that is always true for real numbers.
fn is_light(seen: vec3<f32>) -> bool {
    return all((bitcast<vec3<u32>>(seen) & vec3<u32>(0x7fffffffu)) < vec3<u32>(0x7f800000u));
}

// Smooth things in what the camera saw mirror the last picture. So a pixel that is not a number would
// come back each time, and spread until glass and wet ground are black. It stays out here.
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(seen));
    let looks = i32(numbers.looks);
    var light = vec3<f32>(0.0);
    var found = 0.0;
    for (var x = 0; x < looks; x++) {
        for (var y = 0; y < looks; y++) {
            let step = (vec2<f32>(f32(x), f32(y)) - 0.5 * (numbers.looks - 1.0)) * 2.0;
            let one = textureSampleLevel(seen, seen_sampler, in.uv + step * pixel, 0.0).rgb;
            if is_light(one) {
                light += one;
                found += 1.0;
            }
        }
    }
    return vec4<f32>(light / max(found, 1.0) * numbers.share, 1.0);
}
