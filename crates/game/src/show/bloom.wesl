// How the light of bright things spreads: `bloom.rs`. The first pass keeps what is close to white. Each
// next one makes the picture half as wide, and then the light comes back up from the smallest one.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var smoothly: sampler;

// Darker than the first number, nothing shines. From the second one on, all of it does. The film makes a
// white wall in the sun about 0.8 bright, and what a lamp lights at night about 0.5.
const SHINES: vec2<f32> = vec2(0.55, 1.0);

// How much of a colour shines. A strong colour counts for less than white: the light of a lamp makes the
// cloth of a red umbrella as red as it can be, and cloth does not glow.
fn shining(color: vec3<f32>) -> vec3<f32> {
    let most = max(color.r, max(color.g, color.b));
    let seen = dot(color, vec3(0.2126, 0.7152, 0.0722));
    let share = saturate((mix(seen, most, 0.5) - SHINES.x) / (SHINES.y - SHINES.x));
    return color * share * share;
}

fn read(at: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(source, smoothly, at, 0.0).rgb;
}

// Four reads between the pixels see all 16 that this one stands for.
@fragment
fn keep_the_bright(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(source));
    var sum = vec3(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let side = vec2<f32>(vec2(corner & 1, corner >> 1)) * 2.0 - 1.0;
        sum += shining(read(in.uv + side * pixel));
    }
    return vec4(sum * 0.25, 1.0);
}

// Half as wide. Wider than the pixels that it stands for, or a small lamp would flicker while it moves.
@fragment
fn go_down(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(source));
    var sum = read(in.uv) * 4.0;
    for (var corner = 0; corner < 4; corner++) {
        let side = vec2<f32>(vec2(corner & 1, corner >> 1)) * 2.0 - 1.0;
        sum += read(in.uv + side * pixel);
    }
    return vec4(sum / 8.0, 1.0);
}

// Twice as wide, onto what is there.
@fragment
fn go_up(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = 1.0 / vec2<f32>(textureDimensions(source));
    var sum = vec3(0.0);
    for (var row = -1; row <= 1; row++) {
        for (var column = -1; column <= 1; column++) {
            let near = f32((2 - abs(row)) * (2 - abs(column)));
            sum += near * read(in.uv + vec2<f32>(vec2(column, row)) * pixel);
        }
    }
    return vec4(sum / 16.0, 1.0);
}

// Onto the whole picture. The processor says how strong.
@fragment
fn lay_over(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return vec4(read(in.uv), 0.0);
}
