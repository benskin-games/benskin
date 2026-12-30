// The soft shade in the folds of the picture: `folds.rs`. Three passes look at one pixel in four, and
// the last one darkens the whole picture.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;
// How far away everything is, as the camera drew it: 1 close to the camera, 0 at the sky.
@if(MANY_SAMPLES)
@group(0) @binding(1) var depth: texture_depth_multisampled_2d;
@else
@group(0) @binding(1) var depth: texture_depth_2d;
// What the pass before wrote, at half the width and height. The first pass writes how far away each place
// is, in metres. The others write how open it is, from 0 to 1, and then how far away.
@group(0) @binding(2) var last: texture_2d<f32>;

const PI: f32 = 3.14159265;
const HALF_PI: f32 = 1.57079633;
// Things up to this far shade each other, in metres.
const REACH: f32 = 1.6;
// From very close, that would be the whole picture. It never is more than this share of its height.
const WIDEST: f32 = 0.22;
// In so many directions, and so many steps along each, to both sides.
@if(QUICK)
const SLICES: i32 = 2;
@else
const SLICES: i32 = 3;
@if(QUICK)
const STEPS: i32 = 3;
@else
const STEPS: i32 = 5;
// One pixel of the small pictures stands for so many of the whole one, in each direction.
const COARSE: i32 = 2;
// How dark the deepest fold gets: the light of the sun and of lamps reaches in too.
const STRENGTH: f32 = 0.85;
// The shade fades out between these distances from the camera, in metres.
@if(QUICK)
const FADES: vec2<f32> = vec2(35.0, 70.0);
@else
const FADES: vec2<f32> = vec2(70.0, 140.0);
// Farther than anything, for the sky.
const SKY: f32 = 30000.0;

fn depth_at(at: vec2<i32>, number: i32) -> f32 {
    let inside = clamp(at, vec2(0), vec2<i32>(textureDimensions(depth)) - 1);
    @if(MANY_SAMPLES) {
        return textureLoad(depth, inside, number);
    }
    @else {
        return textureLoad(depth, inside, 0);
    }
}

// How far in front of the camera this depth is, in metres.
fn metres(depth: f32) -> f32 {
    return select(SKY, view.clip_from_view[3][2] / depth, depth > 0.0);
}

// Takes the distances out of the depth of the camera, which is slow to read.
@fragment
fn take_the_distance(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let far = metres(depth_at(vec2<i32>(in.position.xy) * COARSE, 0));
    return vec4(min(far, SKY));
}

// Where this pixel of a small picture is, seen from the camera.
fn place(at: vec2<i32>) -> vec3<f32> {
    let inside = clamp(at, vec2(0), vec2<i32>(textureDimensions(last)) - 1);
    let share = (vec2<f32>(inside * COARSE) + 0.5 - view.viewport.xy) / view.viewport.zw;
    let clip = vec2(share.x * 2.0 - 1.0, 1.0 - share.y * 2.0);
    let far = textureLoad(last, inside, 0).x;
    return vec3(clip / vec2(view.clip_from_view[0][0], view.clip_from_view[1][1]) * far, -far);
}

// 1 for a place in the small picture, and 0 beside it, where nobody knows what stands there.
fn is_seen(at: vec2<i32>) -> f32 {
    return f32(all(at >= vec2(0)) && all(at < vec2<i32>(textureDimensions(last))));
}

// Which way the surface looks. The nearer of the two neighbours on each axis is on the same surface. At the
// edge of the picture there is only one.
fn looks(at: vec2<i32>, here: vec3<f32>) -> vec3<f32> {
    let right = place(at + vec2(1, 0)) - here;
    let left = here - place(at - vec2(1, 0));
    let down = place(at + vec2(0, 1)) - here;
    let up = here - place(at - vec2(0, 1));
    let edge = vec2<i32>(textureDimensions(last)) - 1;
    let across = select(left, right, at.x < edge.x && (at.x == 0 || abs(right.z) < abs(left.z)));
    let along = select(up, down, at.y < edge.y && (at.y == 0 || abs(down.z) < abs(up.z)));
    let out = cross(along, across);
    let size = length(out);
    // Two neighbours in the sky can be the same place. Then it looks at the camera.
    return select(-normalize(here), out / max(size, 1e-12), size > 1e-12);
}

// Another number for each pixel of a small square, so that the next pass can smooth it out.
fn grain(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(at, vec2(0.06711056, 0.00583715))));
}

// How much of the sky above this place nothing hides. For each direction, it looks how high the street
// rises to both sides.
@fragment
fn measure(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let here = place(at);
    let far = -here.z;
    if far > FADES.y {
        return vec4(1.0, min(far, SKY), 0.0, 0.0);
    }
    let normal = looks(at, here);
    let to_the_eye = normalize(-here);
    // In pixels of the small picture.
    let height = view.viewport.w / f32(COARSE);
    let reach = min(REACH * view.clip_from_view[1][1] * 0.5 * height / far, WIDEST * height);
    // What is thinner than a few pixels has no folds that anybody sees.
    let turn = grain(in.position.xy);
    let start = grain(in.position.yx + 17.0);
    // The reach in metres, also where the picture cuts it short.
    let wide = reach * far / (view.clip_from_view[1][1] * 0.5 * height);
    var open = 0.0;
    for (var slice = 0; slice < SLICES; slice++) {
        let angle = (f32(slice) + turn) * PI / f32(SLICES);
        let way = vec2(cos(angle), sin(angle));
        let across = vec3(way.x, -way.y, 0.0);
        let flat_way = across - dot(across, to_the_eye) * to_the_eye;
        let axis = normalize(cross(across, to_the_eye));
        let leans = normal - axis * dot(normal, axis);
        let long = max(length(leans), 0.0001);
        let lean = sign(dot(flat_way, leans)) * acos(clamp(dot(leans, to_the_eye) / long, -1.0, 1.0));
        // The lowest that the surface itself lets see, to both sides.
        let low = cos(vec2(lean + HALF_PI, lean - HALF_PI));
        var highest = low;
        for (var step = 0; step < STEPS; step++) {
            var share = (f32(step) + start) / f32(STEPS);
            share = share * share;
            let offset = vec2<i32>(round(way * max(share * reach, f32(step) + 1.0)));
            let one = place(at + offset) - here;
            let other = place(at - offset) - here;
            let long = vec2(length(one), length(other));
            let rises = vec2(dot(one, to_the_eye), dot(other, to_the_eye)) / max(long, vec2(0.0001));
            // What is far in front hides nothing: the light goes around it.
            let counts = clamp(1.0 - (long / wide) * (long / wide), vec2(0.0), vec2(1.0));
            let seen = vec2(is_seen(at + offset), is_seen(at - offset));
            highest = max(highest, mix(low, rises, counts * seen));
        }
        let up = vec2(1.0, -1.0) * acos(clamp(highest, vec2(-1.0), vec2(1.0)));
        let ends = lean + clamp(up - lean, vec2(-HALF_PI), vec2(HALF_PI));
        let arc = 0.25 * (cos(lean) + 2.0 * ends * sin(lean) - cos(2.0 * ends - lean));
        open += long * (arc.x + arc.y);
    }
    return vec4(clamp(open / f32(SLICES), 0.0, 1.0), far, 0.0, 0.0);
}

// How much a place this far away belongs to the same surface.
fn alike(here: f32, there: f32) -> f32 {
    return exp(-abs(here - there) / (0.012 * here + 0.02));
}

@fragment
fn smooth_out(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let most = vec2<i32>(textureDimensions(last)) - 1;
    let here = textureLoad(last, at, 0).xy;
    // No shade reaches so far: see `left_at`.
    if here.y > FADES.y {
        return vec4(1.0, here.y, 0.0, 0.0);
    }
    var sum = vec2(0.0);
    for (var row = -2; row <= 2; row++) {
        for (var column = -2; column <= 2; column++) {
            let it = textureLoad(last, clamp(at + vec2(column, row), vec2(0), most), 0).xy;
            let near = exp(-f32(row * row + column * column) / 5.0);
            sum += vec2(it.x, 1.0) * near * alike(here.y, it.y);
        }
    }
    return vec4(sum.x / sum.y, here.y, 0.0, 0.0);
}

// How dark the surface at this distance gets, from the small picture around this pixel.
fn left_at(at: vec2<i32>, far: f32) -> f32 {
    let most = vec2<i32>(textureDimensions(last)) - 1;
    // Where this pixel lies between the middles of the four closest small ones.
    let between = vec2<f32>(at) / f32(COARSE);
    let first = vec2<i32>(floor(between));
    let share = between - floor(between);
    var sum = vec2(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let step = vec2(corner & 1, corner >> 1);
        let it = textureLoad(last, clamp(first + step, vec2(0), most), 0).xy;
        let near = mix(1.0 - share, share, vec2<f32>(step));
        // Nothing nearby is alike: then the place is thin, and takes no shade.
        sum += vec2(it.x, 1.0) * alike(far, it.y) * (near.x * near.y + 0.02);
    }
    let open = (sum.x + 0.001) / (sum.y + 0.001);
    let strength = STRENGTH * (1.0 - smoothstep(FADES.x, FADES.y, far));
    return 1.0 - strength * (1.0 - clamp(open, 0.0, 1.0));
}

// At an edge, one sample lies on the post and another one on the wall behind it: two of them are
// enough to keep the edge soft, and much cheaper than all eight.
@fragment
fn darken(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let far = metres(depth_at(at, 0));
    var other = far;
    @if(MANY_SAMPLES) {
        other = metres(depth_at(at, 1));
    }
    // The sky and the far hills stay as they are.
    if min(far, other) > FADES.y {
        discard;
    }
    var left = left_at(at, far);
    @if(MANY_SAMPLES) {
        if abs(other - far) > 0.02 * far {
            left = 0.5 * (left + left_at(at, other));
        }
    }
    // Light that jumps between two surfaces gets warm: the earth is red.
    return vec4(pow(vec3(left), vec3(1.0, 1.06, 1.12)), 1.0);
}
