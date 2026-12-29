// Where a place of the map lies in the country. All that looks different from place to place asks for
// it, so that nothing changes its look when the next map takes over: only the metres of a map change.

import bevy_pbr::render::mesh_view_bindings::fog;

// The haze has no light of its own, so its numbers say how the map lies: `sky/air.rs` writes them.
fn laid() -> vec4<f32> {
    let laid = vec4(fog.directional_light_color.rgb, fog.directional_light_exponent);
    // A camera without haze knows no country.
    return select(laid, vec4(1.0, 0.0, laid.zw), all(laid.xy == vec2(0.0)));
}

// A direction of the map, as the country has it.
fn turned_to_the_country(way: vec2<f32>) -> vec2<f32> {
    let laid = laid();
    return vec2(way.x * laid.x - way.y * laid.y, way.x * laid.y + way.y * laid.x);
}

// A number from 0 to 1 for each corner of a net over the country. Each place asks for the four corners around
// it, and its neighbour in the next cell must get the same numbers, or the pattern has a cut there. Thousands
// of metres from the middle of the country, a sum of fractions is not the same twice on every chip. Whole
// numbers are.
fn corner(at: vec2<f32>) -> f32 {
    let mixed = vec2<u32>(vec2<i32>(at)) * vec2(374761393u, 668265263u);
    var one = mixed.x ^ mixed.y;
    one = (one ^ (one >> 13u)) * 1274126177u;
    return f32((one ^ (one >> 16u)) & 0xffffu) / 65535.0;
}

fn in_the_country(place: vec2<f32>) -> vec2<f32> {
    return turned_to_the_country(place) + laid().zw;
}
