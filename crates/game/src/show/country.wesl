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

fn in_the_country(place: vec2<f32>) -> vec2<f32> {
    return turned_to_the_country(place) + laid().zw;
}
