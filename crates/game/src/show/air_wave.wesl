// The wave that a hard hit sends through the air: a ball of pressed air that grows. It has no colour.
// It only moves the picture of what is behind its edge, away from the hit.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Bend {
    // Where the hit was, seen from the camera, then how far the wave is from it.
    middle: vec4<f32>,
    // To the right edge and to the upper edge of the picture, one metre ahead.
    right: vec4<f32>,
    up: vec4<f32>,
    ahead: vec4<f32>,
    thick: f32,
    // How far the street behind it seems to move, in metres. 0 changes nothing.
    bends: f32,
    // Height of the ground, seen from the camera.
    ground: f32,
    padding: f32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(2) var<uniform> bend: Bend;

// A wave closer to the camera than this bends no more, in metres.
const CLOSEST: f32 = 2.0;
// The signs for the thumbs are part of the picture, near its lower edge. They stay straight: from the
// first height on it bends less, and from the second one not at all. 0 is the upper edge and 1 the lower.
const SIGNS: vec2<f32> = vec2(0.5, 0.7);

// The sampler that Bevy gives, at binding 1, takes the nearest pixel only: bent lines would have steps.
fn between_pixels(uv: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let at = uv * size - 0.5;
    let corner = floor(at);
    let share = at - corner;
    let last = vec2<i32>(size) - 1;
    let low = clamp(vec2<i32>(corner), vec2(0), last);
    let high = clamp(vec2<i32>(corner) + 1, vec2(0), last);
    let top = mix(textureLoad(picture, low, 0), textureLoad(picture, vec2(high.x, low.y), 0), share.x);
    let bottom = mix(textureLoad(picture, vec2(low.x, high.y), 0), textureLoad(picture, high, 0), share.x);
    return mix(top, bottom, share.y);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let place = vec2(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
    let look = normalize(bend.ahead.xyz + bend.right.xyz * place.x + bend.up.xyz * place.y);

    // Where this line of sight comes closest to the hit. It crosses the most air where it touches
    // the edge of the ball.
    let along = dot(bend.middle.xyz, look);
    let nearest = look * along - bend.middle.xyz;
    let away = max(length(nearest), 0.001);
    let edge = (away - bend.middle.w) / bend.thick;
    // Steep outside, where the air is pressed, and soft behind it.
    let pressed = exp(-edge * edge * select(1.0, 4.0, edge > 0.0));

    // The ground cuts the ball: no air moves below it.
    let above = smoothstep(-0.2, 0.3, look.y * along - bend.ground);
    let ahead = smoothstep(0.0, 1.0, along);

    let clear = 1.0 - smoothstep(SIGNS.x, SIGNS.y, in.uv.y);

    let moves = bend.bends * pressed * above * ahead * clear / max(along, CLOSEST);
    let out = nearest / away;
    let aside = vec2(
        dot(out, bend.right.xyz) / dot(bend.right.xyz, bend.right.xyz),
        -dot(out, bend.up.xyz) / dot(bend.up.xyz, bend.up.xyz),
    );
    return between_pixels(in.uv - aside * moves * 0.5);
}
