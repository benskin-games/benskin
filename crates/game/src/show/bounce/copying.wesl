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

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(seen));
    let looks = i32(numbers.looks);
    var light = vec3<f32>(0.0);
    for (var x = 0; x < looks; x++) {
        for (var y = 0; y < looks; y++) {
            let step = (vec2<f32>(f32(x), f32(y)) - 0.5 * (numbers.looks - 1.0)) * 2.0;
            light += textureSampleLevel(seen, seen_sampler, in.uv + step * pixel, 0.0).rgb;
        }
    }
    return vec4<f32>(light / (numbers.looks * numbers.looks) * numbers.share, 1.0);
}
