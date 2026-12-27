// The ground on a phone: the same roads, earth and grass as in `ground.wesl`, from a third of its pictures.
// The ground covers half of the screen, so each picture that a pixel reads there counts. Stones, cracks,
// moss and patches of tar are left out, and one photo gives the grain of what covers most of the pixel.

import benskin::show::ground::{
    BESIDE_THE_MIDDLE, BROAD, EARTH, EARTH_WIDE, GRASS_DRINKS, KERB, PAVED_FROM, PAVING, PAVING_WIDE,
    SIDE_LINE, SOAKED, TAR, TAR_DRINKS, TAR_WIDE, TURF, TURF_WIDE, WIDE, WILD_GRASS, cover_map, cover_sampler,
    drinks, grain, grain_sampler, leans, photo, rough, silt, soil_map, sticks, water,
};
import benskin::show::ground_parts::{line, turn};

// As `ground` in `ground.wesl`.
fn plain_ground(map_place: vec2<f32>, place: vec2<f32>, wet: f32, worn: f32) -> vec4<f32> {
    let on_the_map = (map_place - water.cover_from + 0.5) / water.cover_size;
    let cover = textureSample(cover_map, cover_sampler, on_the_map, 0);
    let lane = textureSample(cover_map, cover_sampler, on_the_map, 1);
    let share_here = textureSample(soil_map, cover_sampler, on_the_map);
    let turned = turn(place);
    let wide = textureSample(grain, grain_sampler, turned / WIDE);
    let broad = textureSample(grain, grain_sampler, turned.yx / BROAD);
    let step_right = dpdx(place);
    let step_down = dpdy(place);
    let across = cover.b * 8.0;
    let pixel = fwidth(across) + 0.001;
    let kept = min(cover.a * 2.0, 1.0);
    let stones = step(PAVED_FROM, cover.a);
    let grass = min(lane.a / WILD_GRASS, 1.0);
    let tended = smoothstep(WILD_GRASS, 1.0, lane.a);

    // The earth of this place, packed in the tracks and loose beside them.
    var share = share_here * share_here * (0.4 + vec4(broad.r, wide.r, 1.0 - broad.r, 1.0 - wide.r));
    share /= max(share.r + share.g + share.b + share.a, 0.001);
    let loose = water.soils[0].loose.rgb * share.r + water.soils[1].loose.rgb * share.g
        + water.soils[2].loose.rgb * share.b + water.soils[3].loose.rgb * share.a;
    let firm = water.soils[0].firm.rgb * share.r + water.soils[1].firm.rgb * share.g
        + water.soils[2].firm.rgb * share.b + water.soils[3].firm.rgb * share.a;
    let mud = water.soils[0].mud.rgb * share.r + water.soils[1].mud.rgb * share.g
        + water.soils[2].mud.rgb * share.b + water.soils[3].mud.rgb * share.a;
    silt = mix(mud, loose, 0.12);
    let wander = across + (broad.r - 0.5) * 1.6 + (wide.r - 0.5) * 0.4;
    let track = max(1.0 - smoothstep(0.25, 0.75, abs(wander - 0.95)), 1.0 - smoothstep(0.25, 0.8, abs(wander - 2.6)));
    let packed = clamp(max(track * 0.8, worn), 0.0, 1.0);
    drinks = (1.0 - 0.45 * packed) * dot(share, vec4(water.soils[0].rain.x, water.soils[1].rain.x,
        water.soils[2].rain.x, water.soils[3].rain.x));
    sticks = 0.0;
    let powder = smoothstep(-0.75, 0.75,
        (cover.g - 0.5) * 0.9 + (wide.r - 0.5) * 0.7 + (broad.r - 0.5) * 0.8 + packed * 0.35);

    // Where the asphalt ends, and where grass grows.
    let edge = cover.r * 4.0 - 2.0
        + ((wide.r - 0.5) * mix(1.5, 0.3, kept) + (wide.g - 0.5) * mix(0.4, 0.05, kept)) * (1.0 - stones);
    let blur = max(fwidth(edge), 0.02);
    let paved = smoothstep(-blur, blur, edge);
    let green = smoothstep(0.44, 0.58, grass + (wide.r - 0.5) * 0.9 + (wide.a - 0.5) * 0.3) * step(0.01, grass);

    // One photo, of what covers most of the pixel.
    var layer = EARTH;
    var size = EARTH_WIDE;
    if paved > 0.5 {
        layer = select(TAR, PAVING, stones > 0.5);
        size = select(TAR_WIDE, PAVING_WIDE, stones > 0.5);
    } else if green > 0.5 {
        layer = TURF;
        size = TURF_WIDE;
    }
    let seen = photo(layer, size, place, step_right, step_down);

    let shade = mix(1.0, SOAKED, water.film);
    let sodden = smoothstep(0.3 * drinks, 0.3 * drinks + 0.55, water.film);
    var color = mix(firm, loose, powder) * (1.0 + (wide.r - 0.5) * 0.45);
    color *= seen.x * (0.7 + 0.6 * seen.y);
    color = mix(color, mud * (1.0 + (wide.r - 0.5) * 0.3), sodden);
    let dry = smoothstep(0.35, 0.7, broad.r * 0.6 + wide.r * 0.4) * 0.35 * (1.0 - tended);
    let leaves = mix(water.grass.rgb, water.dust.rgb * vec3(0.85, 0.95, 0.6), dry);
    color = mix(color, leaves * (0.3 + 1.25 * seen.y) * seen.x * (0.8 + 0.4 * wide.r) * shade, green * 0.88);
    drinks = mix(drinks, GRASS_DRINKS, green);
    leans = seen.zw;
    rough = 1.0;

    if paved > 0.0 {
        let around = mix(firm, loose, 0.5);
        let dusty = (1.0 - smoothstep(0.0, 1.5, edge + (broad.r - 0.5))) * (0.45 + 0.6 * wide.r) * (1.0 - 0.85 * tended);
        // Wheels polish old asphalt in two tracks. Earth fills the joints of paving stones.
        var tar = water.asphalt.rgb * (mix(1.45, 1.2, kept) + 0.12 * track + (wide.r - 0.5) * 0.35 + (broad.r - 0.5) * 0.5);
        tar *= 1.0 - wide.b * wide.b * 0.5 * smoothstep(0.62, 0.45, broad.r + 0.1 * kept);
        // The dashes turn along the road, as in `ground.wesl`.
        let dash = step(abs(atan2(lane.b - 0.5, lane.g - 0.5) / 6.2831853), 0.2);
        let lines = max(line((lane.r * 2.0 - 1.0) * BESIDE_THE_MIDDLE, pixel) * dash, line(across - SIDE_LINE, pixel));
        tar = mix(tar, water.paint.rgb * 0.85, lines * smoothstep(0.35, 0.6, wide.r * 0.75 + 0.1) * kept * 0.9);
        let blocks = mix(water.paving.rgb * (0.97 + 0.3 * (wide.r - 0.5)), around * 0.42, smoothstep(0.42, 0.16, seen.y) * 0.9);
        tar = mix(tar, blocks, stones) * seen.x;
        tar = mix(tar, around * 0.92, clamp(dusty * mix(0.7, 0.95, kept) * (1.5 - seen.y), 0.0, 0.92));
        // The row of concrete along paving stones and good asphalt.
        let row = (1.0 - smoothstep(KERB - pixel, KERB + pixel, edge)) * smoothstep(0.86, 0.96, kept);
        tar = mix(tar, mix(water.paving.rgb * 1.35, around, 0.05 + 0.35 * wide.r), row);
        color = mix(color, tar * shade, paved);
        rough = mix(1.0, 0.84, paved);
        drinks = mix(drinks, TAR_DRINKS, smoothstep(0.0, 1.6, edge + (broad.r - 0.5)));
    }

    let soaked = smoothstep(0.35, 0.65, wet + (wide.r - 0.5) * 0.6);
    let brush = clamp(-wet * smoothstep(0.3, 0.42, wide.r * 0.85), 0.0, 1.0);
    color = mix(color, water.paint.rgb * (0.85 + 0.3 * wide.r) * shade, brush * 0.9);
    leans *= 1.0 - soaked;
    return vec4(mix(color, mud, soaked), 0.0);
}
