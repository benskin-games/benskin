// The ground, and the water on it. `ground.wesl` says what covers the ground. On a wet street, brown
// water stands in the ruts of the wheels and in small hollows, and mirrors the sky. Everything else is
// the standard material. `water.wesl` draws the puddles.

import benskin::show::beams::{Beams, gleaming, streak, thrown};
import benskin::show::country::in_the_country;
import benskin::show::dull_light::dull_light;
import benskin::show::ground::{
    drinks, ground, leans, mirror_picture, mirror_sampler, rough, silt, sticks, water, waves_picture, waves_sampler,
};
import benskin::show::haze::developed;
import benskin::show::plain_ground::plain_ground;
import benskin::show::runoff::runoff;
import benskin::show::street_water::{
    beaten, blown, blurred, glitter, mirror_fits, mirror_place, mirrors, noise, overcast, sky_in, spatter, stirred, through_the_clouds,
    waves_reach,
};
import benskin::show::sun_map::under_the_sun;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::apply_pbr_lighting,
    pbr_types::PbrInput,
};

// Beyond this distance, a ring is thinner than a pixel.
const RINGS_SEEN: f32 = 26.0;

// No grain is steeper than this.
const STEEPEST: f32 = 0.25;

// The direction of the ground, tipped by the height of its grain.
fn tipped(normal: vec3<f32>, place: vec3<f32>, height: f32) -> vec3<f32> {
    let right = dpdx(place);
    let down = dpdy(place);
    let one = cross(down, normal);
    let other = cross(normal, right);
    let size = dot(right, one);
    let slope = sign(size) * (dpdx(height) * one + dpdy(height) * other);
    // Two pixels next to each other can lie on two stones.
    let steep = slope / max(abs(size), 1e-9);
    let much = length(steep);
    return normalize(normal - steep * (STEEPEST / max(much, STEEPEST)));
}

// The light of the lamps of bikes and cars on this ground.
fn lit_by_lamps(place: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    var lamps = vec3(0.0);
    for (var number = 0; number < i32(water.beams.used.x); number++) {
        lamps += water.beams.all[number].color.rgb * thrown(water.beams.all[number], place, normal);
    }
    // Where the light of several lamps meets, the road never turns white.
    return lamps / (1.0 + 0.25 * lamps);
}

// The ground before any water stands on it.
fn bare_ground(in: VertexOutput, is_front: bool) -> PbrInput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let on_the_map = in.world_position.xz;
    let place = in_the_country(on_the_map);
    // A step of `place` between two pixels decides how fine the grain is, so this is no branch.
    // On a phone, the camera of the player asks for this filter on Medium only. It sees the whole ground there.
@if(DULL && !SHADOW_FILTER_METHOD_HARDWARE_2X2)
    let earth = plain_ground(on_the_map, place, in.uv.x, in.uv.y);
@if(!DULL || SHADOW_FILTER_METHOD_HARDWARE_2X2)
    let earth = ground(on_the_map, place, in.uv.x, in.uv.y);
@if(!DULL || SHADOW_FILTER_METHOD_HARDWARE_2X2)
    pbr_input.N = tipped(pbr_input.N, in.world_position.xyz, earth.a);
    pbr_input.N = normalize(pbr_input.N + vec3(leans.x, 0.0, leans.y));
    pbr_input.material.perceptual_roughness *= rough;
    // Earth is dull. Asphalt and concrete shine a little, against the sun.
    pbr_input.material.reflectance = max(pbr_input.material.reflectance, vec3((1.0 - rough) * 1.6));
    let bare = earth.rgb;
    if water.cover_size.x > 0.0 {
        pbr_input.material.base_color = vec4(
            pbr_input.material.base_color.rgb * bare, pbr_input.material.base_color.a,
        );
    }
    return pbr_input;
}

// On a dry day. The chip keeps room for all that a shader could do, so this one knows no water. `wet.rs`
// takes it while no rain falls and no film of water lies on the ground. The other one gives the same
// picture then.
@if(DRY)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let pbr_input = bare_ground(in, is_front);
    var out: FragmentOutput;
@if(DULL)
    let lit = dull_light(pbr_input);
@if(!DULL)
    let lit = apply_pbr_lighting(pbr_input);
    out.color = under_the_sun(lit, pbr_input, water.shade);
    let lamps = lit_by_lamps(in.world_position.xyz, pbr_input.N);
    out.color += vec4(pbr_input.material.base_color.rgb * lamps, 0.0);
    out.color = developed(out.color, in.world_position.xyz);
    return out;
}

@if(!DRY)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = bare_ground(in, is_front);
    let on_the_map = in.world_position.xz;
    let place = in_the_country(on_the_map);
    let to_eye = view.world_position.xyz - in.world_position.xyz;

    let far = length(to_eye);
    let eye = to_eye / far;

    // Water stands where the ground is low: in the ruts of the wheels, and in small hollows. The
    // more it rains and the less the ground drinks, the higher it stands.
    var stands = 0.0;
    var damp = 0.0;
    if water.film > 0.0 {
        let low = noise(place * vec2(0.3, 0.17)).x * 0.62 + noise(place * 1.1).x * 0.24
            + noise(place * 4.1).x * 0.11 + noise(place * 13.0).x * 0.03 + in.uv.y * 0.16
            - sticks * 0.03;
        // Sand drinks the rain until almost nothing stands. On clay it has nowhere to go.
        let level = 1.0 - water.film * mix(0.5, 0.12, smoothstep(0.0, 1.0, drinks));
        // Far away, a pixel is wider than the shore.
        let blur = 0.012 + 0.0016 * far;
        stands = smoothstep(level - blur, level + blur, low);
        damp = water.film * smoothstep(level - 0.2, level, low) * (1.0 - 0.7 * drinks);
        // A skin of water makes clay slick between the puddles. Wet sand is dark and dull.
        damp = max(damp, water.film * (1.0 - smoothstep(0.05, 0.5, drinks)) * 0.75);
        let dull = water.film * smoothstep(0.45, 0.9, drinks) * (1.0 - stands);
        pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.95, dull);
        pbr_input.material.reflectance *= 1.0 - 0.8 * dull;
    }
    let lies = normalize(in.world_normal);
    let stream = runoff(on_the_map, lies, globals.time, far);
    stands = max(stands, stream.covers);
    damp = max(damp, stream.covers);
    var tip = vec2(0.0);
    var white = 0.0;
    if stands > 0.0 {
        tip = noise(place * 5.0 + 0.5 * globals.time).yz * 0.012;
        var pushed = vec3(0.0);
        if water.span > 0.0 {
            let pixel = textureSampleLevel(waves_picture, waves_sampler, on_the_map / water.span, 0.0);
            pushed = stirred(pixel) * waves_reach(on_the_map, water.span);
        }
        tip = tip * (1.0 - stream.covers) + stream.tip * stream.covers + pushed.xy;
        let near = 1.0 - smoothstep(0.4, 1.0, far / RINGS_SEEN);
        if near * water.wind > 0.0 {
            // The mirror is there on every chip that is not weak.
            tip += blown(place, globals.time, water.wind, water.mirrors) * near;
        }
        if near * water.rain > 0.0 {
            let beats = beaten(place, globals.time, near * water.rain, water.mirrors);
            tip += beats.xy * 0.9;
            white = beats.z * stands;
        }
        pbr_input.N = normalize(mix(pbr_input.N, vec3(-tip.x, 1.0, -tip.y), stands));
        let brown = mix(pbr_input.material.base_color.rgb, silt, max(0.6 + 0.25 * water.rain, stream.covers))
            * (0.6 + 0.6 * pushed.z + 0.5 * stream.covers);
        pbr_input.material.base_color = vec4(
            mix(pbr_input.material.base_color.rgb, brown, stands), pbr_input.material.base_color.a,
        );
    }
    pbr_input.material.perceptual_roughness *= 1.0 - 0.35 * damp;
    pbr_input.material.reflectance *= through_the_clouds(water.rain);

    var out: FragmentOutput;
@if(DULL)
    let lit = dull_light(pbr_input);
@if(!DULL)
    let lit = apply_pbr_lighting(pbr_input);
    out.color = under_the_sun(lit, pbr_input, water.shade);

    // Muddy water that runs is too rough to mirror much.
    let mirror = mirrors(dot(pbr_input.N, eye)) * max(stands, 0.12 * damp) * (1.0 - 0.62 * stream.covers);
    let ray = reflect(-eye, pbr_input.N);
    var streaks = vec3(0.0);
    if damp > 0.0 {
        for (var number = 0; number < i32(water.beams.used.x); number++) {
            let beam = water.beams.all[number];
            streaks += beam.color.rgb * streak(beam, in.world_position.xyz, ray);
        }
        for (var number = 0; number < i32(water.beams.used.y); number++) {
            let gleam = water.beams.gleams[number];
            streaks += gleam.color.rgb * gleaming(gleam, in.world_position.xyz, ray);
        }
    }
    let lamps = lit_by_lamps(in.world_position.xyz, pbr_input.N);
    out.color += vec4(pbr_input.material.base_color.rgb * lamps, 0.0);
    var above = sky_in(ray);
    if stands > 0.0 {
        above *= overcast(ray, far);
    }
    // The picture has the clouds of the sky, so only the water beside it needs others.
    if water.mirrors > 0.5 && stands > 0.0 {
        let picture = textureSampleLevel(
            mirror_picture, mirror_sampler, mirror_place(in.position.xy, tip, far), 0.0,
        ).rgb;
        above = mix(above, picture, mirror_fits(in.world_position.y, water.level, far));
    }
    above = blurred(above, water.rain * stands, far);
    let shines = mix(out.color.rgb, above * glitter(eye, pbr_input.N, ray), mirror);
    let foam = max(0.7 * white, 0.45 * stream.foam * stream.covers);
    out.color = vec4(mix(shines, spatter(), foam), out.color.a);
    out.color += vec4(streaks * max(stands, 0.4 * damp), 0.0);
    out.color = developed(out.color, pbr_input.world_position.xyz);
    return out;
}
