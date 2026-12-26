// The map as a drawing on paper, turned and moved under the driver.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Look {
    // The place in the middle of the map, in metres.
    at: vec2<f32>,
    // From the left edge of the map to the right one, and from the top to the bottom, in metres.
    across: vec2<f32>,
    down: vec2<f32>,
    // The corner of the drawing with the lowest x and z, and its size, in metres.
    low: vec2<f32>,
    size: vec2<f32>,
    // 1 for a round map, 0 for one that fills its corners.
    round: f32,
    unused: f32,
}

@group(1) @binding(0) var<uniform> look: Look;
@group(1) @binding(1) var sheet: texture_2d<f32>;
@group(1) @binding(2) var sheet_sampler: sampler;
@group(1) @binding(3) var ridden: texture_2d<f32>;
@group(1) @binding(4) var ridden_sampler: sampler;
@group(1) @binding(5) var seen: texture_2d<f32>;
@group(1) @binding(6) var seen_sampler: sampler;

// `cloth_blue` in the palette, lighter, in linear light.
const RIDDEN: vec3<f32> = vec3(0.105, 0.275, 0.672);
const STRENGTH: f32 = 0.85;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let place = look.at + (in.uv.x - 0.5) * look.across + (in.uv.y - 0.5) * look.down;
    let uv = (place - look.low) / look.size;
    // The drawing keeps in its alpha where the roads are.
    let drawn = textureSample(sheet, sheet_sampler, uv);
    let was_here = textureSample(ridden, ridden_sampler, uv).r * drawn.a * STRENGTH;
    // Pixels from the edge of the circle, to the inside. The last pixel is half clear.
    let inside = (0.5 - distance(in.uv, vec2(0.5))) * in.size.x;
    // The large map hides what the driver has not seen, and what lies outside of this map.
    let on_map = step(0.0, min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y)));
    let uncovered = smoothstep(0.35, 0.65, textureSample(seen, seen_sampler, uv).r) * on_map;
    let shown = mix(uncovered, clamp(inside, 0.0, 1.0), look.round);
    return vec4(mix(drawn.rgb, RIDDEN, was_here), shown);
}
