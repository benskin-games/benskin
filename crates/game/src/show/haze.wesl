// The last step of every pixel: the haze of the air, then the colours of a film.
//
// The engine has both too. But its haze can also shine in the light of the sun, and asks for the shadows
// there. This game never uses that. A graphics chip still keeps room for all that code in each pixel, and a
// phone then waits for its memory most of the time. This does the same as the engine with what `sky/air.rs`
// and `view/camera.rs` ask for.

import bevy_core_pipeline::tonemapping::{ACESFitted, saturation};
import bevy_pbr::render::mesh_view_bindings::{fog, view};

// What the film makes of a colour.
fn on_film(light: vec3<f32>) -> vec3<f32> {
    var color = light;
@if(TONEMAP_IN_SHADER) {
    color = max(color, vec3(0.0)) * exp2(view.color_grading.exposure);
@if(TONEMAP_METHOD_ACES_FITTED)
    color = ACESFitted(color);
    color = saturation(color, view.color_grading.post_saturation);
}
    return color;
}

// What the player sees of this light, from a surface at `place`.
fn developed(light: vec4<f32>, place: vec3<f32>) -> vec4<f32> {
    var color = light.rgb;
@if(DISTANCE_FOG) {
    let far = distance(place, view.world_position) * fog.be.x;
    color = mix(color, fog.base_color.rgb, fog.base_color.a * (1.0 - exp(-far * far)));
}
    return vec4(on_film(color), light.a);
}
