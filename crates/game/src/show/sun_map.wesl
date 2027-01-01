// The shade of the sun, which costs no second drawing of the street. `sun_map.rs` makes a picture of
// the ground around the player: how high the shade of the houses and of the trees reaches there.
// The materials of the town, of the ground and of the plants carry it in place of a glow. The picture
// lies on the metres of the country, so it stays when the next map takes over.

import benskin::show::country::{corner, in_the_country, turned_to_the_country};
import bevy_pbr::render::{
    mesh_view_bindings::{lights, view},
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_types::PbrInput,
};
@if(BINDLESS)
import bevy_pbr::render::pbr_bindings::material_indices;
@if(BINDLESS)
import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d};
@if(!BINDLESS)
import bevy_pbr::render::pbr_bindings::{emissive_texture, emissive_sampler};

// The width of a texel, in metres. As `CELL` in `sun_map.rs`.
const CELL: f32 = 0.6;
// The edge of a shade is this soft, in metres of height.
const SOFT: f32 = 0.35;
// The nearest part of a wall never shades itself: the picture knows no roof that stands out over it.
const OFF_A_WALL: f32 = 1.3;
const OFF_THE_GROUND: f32 = 0.3;
// The sky is blue, so the shade is a little blue too.
const SKY_TINT: vec3<f32> = vec3(0.93, 0.99, 1.13);
// How much of the light of the sky a narrow passage loses.
const CLOSED_IN: f32 = 0.42;
// Where the sharp shadows of the engine reach further than this, in metres, they do the work near the
// player. Only the two highest levels of a computer go so far. This shade takes over between the two
// shares of their reach.
const FAR_REACHING: f32 = 30.0;
const SHARP_UNTIL: f32 = 0.6;
const SOFT_FROM: f32 = 0.95;
// How wide the shade of a cloud is, in metres, and how soft its edge, as a share of the noise.
const CLOUD_WIDE: f32 = 85.0;
const CLOUD_SOFT: f32 = 0.07;
// Less light comes back from the land under a cloud, so what faces away from the sun darkens a little too.
const CLOUD_DIMS: f32 = 0.3;

fn hash(at: vec2<f32>) -> f32 {
    var p = fract(vec3<f32>(at.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let part = fract(at);
    let ease = part * part * (3.0 - 2.0 * part);
    let near = mix(corner(cell), corner(cell + vec2(1.0, 0.0)), ease.x);
    let far = mix(corner(cell + vec2(0.0, 1.0)), corner(cell + vec2(1.0, 1.0)), ease.x);
    return mix(near, far, ease.y);
}

// Where a material that shares its list of pictures with others finds its own. The others leave it at 0.
var<private> slot: u32;

fn look_up_the_sun_at(place: u32) {
    slot = place;
}

fn map_width() -> f32 {
@if(BINDLESS)
    return f32(textureDimensions(bindless_textures_2d[material_indices[slot].emissive_texture]).x);
@else
    return f32(textureDimensions(emissive_texture).x);
}

fn map_texel(at: vec2<f32>) -> vec4<f32> {
@if(BINDLESS)
    return textureSampleLevel(
        bindless_textures_2d[material_indices[slot].emissive_texture],
        bindless_samplers_filtering[material_indices[slot].emissive_sampler],
        at, 0.0,
    );
@else
    return textureSampleLevel(emissive_texture, emissive_sampler, at, 0.0);
}

// The shade of the houses, that of the leaves, and how closed in the place is, each from 0 to 1. The
// place and the ways are those of the country, and `away` is how far the camera is.
fn shades(place: vec3<f32>, normal: vec3<f32>, to_sun: vec3<f32>, away: f32) -> vec3<f32> {
    let width = map_width() * CELL;
    let flat_way = max(length(to_sun.xz), 0.2);
    let off = mix(OFF_THE_GROUND, OFF_A_WALL, 1.0 - smoothstep(0.3, 0.8, abs(normal.y)));
    let start = place + normal * 0.1 + to_sun * (off / flat_way);
    let side = vec2(-to_sun.z, to_sun.x) / flat_way * 0.45 * CELL;
    let one = map_texel((start.xz + side) / width);
    let other = map_texel((start.xz - side) / width);
    let houses = smoothstep(vec2(-SOFT), vec2(SOFT), vec2(one.r, other.r) - start.y);
    let below = smoothstep(vec2(-SOFT), vec2(SOFT), vec2(one.g, other.g) - start.y);
    let above = smoothstep(vec2(-SOFT), vec2(SOFT), start.y - vec2(one.b, other.b));
    // Light falls through between the leaves. Along a ray of the sun, the holes stay the same.
    let on_the_ground = start.xz - to_sun.xz / max(to_sun.y, 0.1) * start.y;
    let holes = noise(on_the_ground * 1.7) * 0.6 + noise(on_the_ground * 4.3) * 0.4;
    let leaves = dot(below * above, vec2(0.5)) * (0.35 + 0.65 * smoothstep(0.66, 0.42, holes));
    let closed = clamp(((one.a + other.a) * 0.5 - place.y) / 5.0, 0.0, 1.0);
    // The picture ends before the haze does. Nobody sees where.
    return vec3(dot(houses, vec2(0.5)), leaves, closed) * (1.0 - smoothstep(0.28, 0.37, away / width));
}

// The share of the shade that is not left to the sharp shadows of the engine.
fn left_to_do(place: vec3<f32>) -> f32 {
    for (var number = 0u; number < lights.n_directional_lights; number++) {
        let light = &lights.directional_lights[number];
        if ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) == 0u {
            continue;
        }
        let reach = (*light).cascades[(*light).num_cascades - 1u].far_bound;
        if reach > FAR_REACHING {
            return smoothstep(SHARP_UNTIL * reach, SOFT_FROM * reach, distance(place, view.world_position));
        }
    }
    return 1.0;
}

// The brightest that a lamp makes a thing at night, before the eye gets used to it, and how much
// brighter it can still get. White paint in the sun has 1 and more.
const DAZZLES: f32 = 0.2;
const DAZZLES_MORE: f32 = 0.25;
// The moon is never brighter than this.
const MOONLIGHT: f32 = 0.35;

// Light grows with the square of the closeness, so a lamp right in front of a tree would burn it white.
// The eye gets used to it. By day the sun is brighter than any lamp, and this changes nothing.
fn not_dazzled(color: vec4<f32>) -> vec4<f32> {
    var sun = 0.0;
    for (var number = 0u; number < lights.n_directional_lights; number++) {
        sun += lights.directional_lights[number].color.g;
    }
    let limit = DAZZLES + 3.0 * max(sun * view.exposure / 3.14159 - MOONLIGHT, 0.0);
    let most = max(color.r, max(color.g, color.b));
    let over = max(most - limit, 0.0);
    let eased = min(most, limit) + over / (1.0 + over / DAZZLES_MORE);
    return vec4(color.rgb * (eased / max(most, 0.0001)), color.a);
}

// The flags of a surface before the engine lights it. A side that faces away from the sun gets no light
// from it, so the engine need not look for a shadow there. That costs many reads of the shadow map for
// each pixel. No other light of the game casts a shadow.
fn without_needless_shadows(flags: u32, normal: vec3<f32>) -> u32 {
    let is_lit = dot(normal, lights.directional_lights[0].direction_to_light) > 0.0;
    return select(flags & ~MESH_FLAGS_SHADOW_RECEIVER_BIT, flags, is_lit);
}

// How much of the sunlight a cloud takes here. `cloud_shade.rs` writes the numbers into the camera: how far
// the wind took the clouds, in metres, what a cloud takes, and where the noise becomes one.
fn cloud_shade(place: vec2<f32>) -> f32 {
    let clouds = view.color_grading.lift;
    if clouds.z <= 0.0 {
        return 0.0;
    }
    let at = (in_the_country(place) + clouds.xy) / CLOUD_WIDE;
    let cut = view.color_grading.gain.x;
    var thick = noise(at) * 0.68;
    // The finer noise adds 0.32 at most. Where that is not enough for a cloud, nobody needs it.
    if thick + 0.32 <= cut - CLOUD_SOFT {
        return 0.0;
    }
    thick += noise(at * 2.7 + 9.0) * 0.32;
    return clouds.z * smoothstep(cut - CLOUD_SOFT, cut + CLOUD_SOFT, thick);
}

// What the sun gives to this surface without any shade.
fn sunlight_on(it: PbrInput) -> vec3<f32> {
    var sun = vec3(0.0);
    for (var number = 0u; number < lights.n_directional_lights; number++) {
        let light = lights.directional_lights[number];
        sun += light.color.rgb * max(dot(it.N, light.direction_to_light), 0.0);
    }
    return it.material.base_color.rgb * (1.0 - it.material.metallic) * sun * (view.exposure / 3.14159);
}

// The same for what has no place in the picture of the shade: people, bikes and detailed models.
fn under_the_clouds(lit: vec4<f32>, it: PbrInput) -> vec4<f32> {
    let shade = cloud_shade(it.world_position.xz);
    if shade <= 0.0 {
        return lit;
    }
    let least = min(lit.rgb, it.material.base_color.rgb * lights.ambient_color.rgb * view.exposure);
    let left = max(lit.rgb - sunlight_on(it) * shade, least);
    return vec4(left * mix(vec3(1.0), SKY_TINT, shade) * (1.0 - CLOUD_DIMS * shade), lit.a);
}

// Takes the light of the sun from what lies in the shade. `strength` is the share that it takes.
fn under_the_sun(lit: vec4<f32>, it: PbrInput, strength: f32) -> vec4<f32> {
    let color = not_dazzled(lit);
    let clouds = cloud_shade(it.world_position.xz);
    if strength <= 0.0 && clouds <= 0.0 {
        return color;
    }
    let light = lights.directional_lights[0].direction_to_light;
    let to_sun = vec3(turned_to_the_country(light.xz), light.y).xzy;
    let place = vec3(in_the_country(it.world_position.xz), it.world_position.y).xzy;
    let normal = vec3(turned_to_the_country(it.world_normal.xz), it.world_normal.y).xzy;
    let away = distance(it.world_position.xz, view.world_position.xz);
    let found = shades(place, normal, to_sun, away);
    let near = max(found.x, found.y) * strength * left_to_do(it.world_position.xyz);
    let shade = max(near, clouds);
    let base = it.material.base_color.rgb;
    let taken = sunlight_on(it) * shade;
    // Where a sharp shadow of the engine took the light before, nothing is left to take.
    // A cloud leaves the light of the sky.
    let of_the_sky = mix(1.0, 0.7, near / max(shade, 0.001));
    let least = min(color.rgb, base * lights.ambient_color.rgb * view.exposure * of_the_sky);
    let left = max(color.rgb - taken, least);
    let dims = (1.0 - CLOUD_DIMS * clouds) * (1.0 - CLOSED_IN * found.z * (0.45 + 0.55 * shade));
    return vec4(left * mix(vec3(1.0), SKY_TINT, shade) * dims, color.a);
}
