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
    // Which part shows: 0 for all, 1 for the bush, 2 for all but the bush.
    layer: f32,
}

@group(1) @binding(0) var<uniform> look: Look;
@group(1) @binding(1) var sheet: texture_2d<f32>;
@group(1) @binding(2) var sheet_sampler: sampler;
@group(1) @binding(3) var ridden: texture_2d<f32>;
@group(1) @binding(4) var ridden_sampler: sampler;
@group(1) @binding(5) var seen: texture_2d<f32>;
@group(1) @binding(6) var seen_sampler: sampler;

// `BUSH` in `paper.rs`, in linear light.
const BUSH: vec3<f32> = vec3(0.0160, 0.0232, 0.0144);
// What the driver uncovered goes on this far past the drawing, in metres.
const BEYOND: f32 = 280.0;

// `cloth_blue` in the palette, lighter, in linear light.
const RIDDEN: vec3<f32> = vec3(0.105, 0.275, 0.672);
const STRENGTH: f32 = 0.85;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let place = look.at + (in.uv.x - 0.5) * look.across + (in.uv.y - 0.5) * look.down;
    let uv = (place - look.low) / look.size;
    // The drawing keeps in its alpha what each place is: 0 in the bush, a half on the ground, 1 on a road.
    let drawn = textureSample(sheet, sheet_sampler, uv);
    let road = max(drawn.a * 2.0 - 1.0, 0.0);
    let was_here = textureSample(ridden, ridden_sampler, uv).r * road * STRENGTH;
    // Pixels from the edge of the circle, to the inside. The last pixel is half clear.
    let inside = (0.5 - distance(in.uv, vec2(0.5))) * in.size.x;
    // The large map hides what the driver has not seen, and what lies outside of this map.
    let on_map = step(0.0, min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y)));
    let seen_uv = (place - look.low + BEYOND) / (look.size + 2.0 * BEYOND);
    let uncovered = smoothstep(0.35, 0.65, textureSample(seen, seen_sampler, seen_uv).r);
    if look.layer == 1.0 {
        return vec4(BUSH, uncovered);
    }
    let covers = uncovered * on_map * select(1.0, min(drawn.a * 2.0, 1.0), look.layer == 2.0);
    // Nothing lies under the small map, so it shows its bush too.
    let shown = mix(covers, clamp(inside, 0.0, 1.0), look.round);
    return vec4(mix(drawn.rgb, RIDDEN, was_here), shown);
}
