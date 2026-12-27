// What the finish of the town reads: its numbers and its pictures.
//
// A strong graphics chip gets the pictures of all houses in one list, and draws the houses in one go.
// Each of them then looks up its own place in the list. Other chips get the pictures of one house at a
// time. `finish.rs` has the same numbers for the bindings.

import benskin::show::sun_map::look_up_the_sun_at;
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d_array};
@if(BINDLESS)
import bevy_pbr::render::mesh_bindings::mesh;

struct Finish {
    // How much of the detail shows, from 0 to 1, then the dust that the rain splashes up a wall, linear.
    show: vec4<f32>,
    // The share of the sunlight that the shade takes away, from 0 to 1, then whether the rust and the dirt have
    // all their detail, then nothing.
    shade: vec4<f32>,
};

// Photos: one on each layer: how light it is, how high it stands, and which way it leans to the right
// and down. `wall_photos.rs` loads them.
// Facades: the sides of whole models: the colour, and how much of it is glass.
@if(BINDLESS) {
struct Places {
    finish: u32,        // 50
    photos: u32,        // 51
    photo_sampler: u32, // 52
    facades: u32,       // 53
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage> places: array<Places>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage> finishes: array<Finish>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(50) var<uniform> only_finish: Finish;
@group(constants::MATERIAL_BIND_GROUP) @binding(51) var photos: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(52) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(53) var facades: texture_2d_array<f32>;
}

var<private> finish: Finish;
var<private> slot: u32;

// Finds what this mesh wears. The fragment calls it before anything else.
fn look_up_the_finish(instance: u32) {
@if(BINDLESS) {
    slot = mesh[instance].material_and_lightmap_bind_group_slot & 0xffffu;
    finish = finishes[places[slot].finish];
}
@else {
    finish = only_finish;
}
    look_up_the_sun_at(slot);
}

// Until the photos are there, one texel stands in for them.
fn has_photos() -> bool {
@if(BINDLESS)
    return textureDimensions(bindless_textures_2d_array[places[slot].photos]).x > 1u;
@else
    return textureDimensions(photos).x > 1u;
}

fn photo_texel(at: vec2<f32>, layer: i32, right: vec2<f32>, down: vec2<f32>) -> vec4<f32> {
@if(BINDLESS)
    return textureSampleGrad(
        bindless_textures_2d_array[places[slot].photos],
        bindless_samplers_filtering[places[slot].photo_sampler],
        at, layer, right, down,
    );
@else
    return textureSampleGrad(photos, photo_sampler, at, layer, right, down);
}

fn facade_texel(at: vec2<f32>, layer: i32) -> vec4<f32> {
@if(BINDLESS)
    return textureSample(
        bindless_textures_2d_array[places[slot].facades],
        bindless_samplers_filtering[places[slot].photo_sampler],
        at, layer,
    );
@else
    return textureSample(facades, photo_sampler, at, layer);
}
