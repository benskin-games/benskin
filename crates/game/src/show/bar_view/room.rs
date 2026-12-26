//! The inside of a bar: walls, counter, shelves, bottles and lamps, drawn by the game itself, with the
//! tables and chairs of the terrace.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{image::ImageLoaderSettings, prelude::*};

use super::{shapes::Shapes, surfaces::Surfaces};
use crate::view::{BIKE_RED, CHARCOAL, RIPE_PLANTAIN, UNIFORM};

// Places are in metres from the middle of the room, on its floor. The door is at `+z`.
/// From the middle to each side wall, to the back wall and to the front one, and the height.
const ASIDE: f32 = 3.1;
const BACK: f32 = -2.6;
const FRONT: f32 = 3.0;
const HIGH: f32 = 2.9;
/// How high the red paint goes at the foot of the walls.
const RED_UNTIL: f32 = 1.15;
/// The board of the counter.
pub(super) const COUNTER: f32 = 1.08;
const COUNTER_ENDS: f32 = 1.0;
const COUNTER_Z: f32 = -0.5;
/// Where the tables are, and where people sit at them.
pub(super) const TABLES: [Vec3; 2] = [Vec3::new(-1.85, 0.0, 1.75), Vec3::new(1.7, 0.0, 1.35)];
/// From the middle of a table to a chair.
pub(super) const TO_THE_CHAIR: f32 = 0.72;

const WOOD: Color = Color::srgb_u8(0x8a, 0x5a, 0x34);
const DARK_WOOD: Color = Color::srgb_u8(0x5e, 0x3b, 0x24);
/// The light of a bulb.
const WARM: Color = Color::srgb_u8(0xff, 0xc8, 0x7a);

const BULB: [(f32, f32); 7] = [
    (0.0, -0.05),
    (0.018, -0.046),
    (0.030, -0.030),
    (0.032, -0.014),
    (0.022, 0.012),
    (0.013, 0.022),
    (0.0, 0.03),
];

mod goods;

/// Everything that the room is made of.
struct Parts<'a, 'w> {
    room: &'a mut ChildSpawnerCommands<'w>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
}

impl Parts<'_, '_> {
    fn add(&mut self, shapes: Shapes, repeats: f32, material: StandardMaterial) {
        self.room.spawn((
            Mesh3d(self.meshes.add(shapes.mesh(repeats))),
            MeshMaterial3d(self.materials.add(material)),
        ));
    }
}

fn plain(color: Color, roughness: f32) -> StandardMaterial {
    StandardMaterial { base_color: color, perceptual_roughness: roughness, ..default() }
}

fn glass(color: Color) -> StandardMaterial {
    StandardMaterial { reflectance: 0.7, ..plain(color, 0.12) }
}

/// Something that shines this much brighter than its colour.
fn shines(color: Color, strength: f32) -> StandardMaterial {
    StandardMaterial { emissive: color.to_linear() * strength, ..plain(color, 0.5) }
}

/// Builds the room under this entity.
pub(super) fn build(
    room: &mut ChildSpawnerCommands,
    surfaces: &Surfaces,
    assets: &AssetServer,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
) {
    let mut parts = Parts { room, meshes, materials };
    walls(&mut parts, surfaces);
    counter(&mut parts, surfaces);
    goods::bottles(&mut parts, surfaces);
    goods::machines(&mut parts);
    window_and_door(&mut parts, surfaces);
    lamps(&mut parts);
    furniture(&mut parts, assets);
}

fn walls(parts: &mut Parts, surfaces: &Surfaces) {
    let (deep, middle) = (FRONT - BACK, (FRONT + BACK) / 2.0);
    let mut floor = Shapes::default();
    floor.cuboid(Vec3::new(0.0, -0.05, middle), Vec3::new(2.0 * ASIDE, 0.1, deep), 0.001);
    // Red wax over the cement, worn by many feet.
    let wax = Color::srgb_u8(0x8c, 0x3c, 0x2c);
    parts.add(floor, 1.6, StandardMaterial { reflectance: 0.5, ..surfaces.concrete(wax, 0.45) });

    let around = |shapes: &mut Shapes, from: f32, until: f32, thick: f32| {
        let (up, high) = ((from + until) / 2.0, until - from);
        for side in [-ASIDE, ASIDE] {
            let size = Vec3::new(thick, high, deep);
            shapes.cuboid(Vec3::new(side, up, middle), size, 0.004);
        }
        for end in [BACK, FRONT] {
            let size = Vec3::new(2.0 * ASIDE, high, thick);
            shapes.cuboid(Vec3::new(0.0, up, end), size, 0.004);
        }
    };
    let mut upper = Shapes::default();
    around(&mut upper, RED_UNTIL, HIGH, 0.10);
    parts.add(upper, 2.0, surfaces.plaster(Color::srgb_u8(0xe2, 0xcf, 0xa4)));
    let mut lower = Shapes::default();
    around(&mut lower, 0.0, RED_UNTIL, 0.104);
    parts.add(lower, 2.0, surfaces.plaster(Color::srgb_u8(0xa8, 0x34, 0x28)));
    let mut line = Shapes::default();
    around(&mut line, RED_UNTIL - 0.03, RED_UNTIL + 0.03, 0.112);
    parts.add(line, 2.0, surfaces.plaster(Color::srgb_u8(0x2c, 0x56, 0x8c)));

    let mut ceiling = Shapes::default();
    let boards = 14;
    let wide = deep / boards as f32;
    for board in 0..boards {
        let z = BACK + (board as f32 + 0.5) * wide;
        let up = HIGH + if board % 3 == 1 { 0.004 } else { 0.0 };
        let size = Vec3::new(2.0 * ASIDE, 0.025, wide - 0.008);
        ceiling.cuboid(Vec3::new(0.0, up, z), size, 0.005);
    }
    parts.add(ceiling, 1.3, surfaces.wood(Color::srgb_u8(0xa8, 0x84, 0x58)));
    let mut beams = Shapes::default();
    for x in [-2.0, 0.0, 2.0] {
        beams.cuboid(Vec3::new(x, HIGH - 0.06, middle), Vec3::new(0.07, 0.11, deep), 0.008);
    }
    parts.add(beams, 1.3, surfaces.wood(DARK_WOOD));
}

fn counter(parts: &mut Parts, surfaces: &Surfaces) {
    let long = ASIDE + COUNTER_ENDS;
    let middle = (COUNTER_ENDS - ASIDE) / 2.0;
    let mut boards = Shapes::default();
    let count = 26;
    let wide = long / count as f32;
    for board in 0..count {
        let x = -ASIDE + (board as f32 + 0.5) * wide;
        let out = COUNTER_Z + 0.21 + if board % 4 == 2 { 0.004 } else { 0.0 };
        let size = Vec3::new(wide - 0.006, COUNTER - 0.05, 0.03);
        boards.cuboid(Vec3::new(x, COUNTER / 2.0 - 0.025, out), size, 0.006);
    }
    // The end of the counter, and the shelf under it.
    let side = Vec3::new(0.035, COUNTER - 0.05, 0.42);
    boards.cuboid(Vec3::new(COUNTER_ENDS, COUNTER / 2.0 - 0.025, COUNTER_Z), side, 0.006);
    let shelf = Vec3::new(long, 0.03, 0.38);
    boards.cuboid(Vec3::new(middle, 0.55, COUNTER_Z - 0.02), shelf, 0.006);
    parts.add(boards, 1.1, surfaces.wood(Color::srgb_u8(0xb0, 0x46, 0x30)));

    let mut top = Shapes::default();
    let size = Vec3::new(long + 0.05, 0.055, 0.62);
    top.cuboid(Vec3::new(middle + 0.025, COUNTER - 0.0275, COUNTER_Z), size, 0.022);
    let polish = StandardMaterial { reflectance: 0.55, ..surfaces.wood(WOOD) };
    parts.add(top, 1.1, StandardMaterial { perceptual_roughness: 0.35, ..polish });

    // A rail for the feet.
    let mut rail = Shapes::default();
    let (out, up) = (COUNTER_Z + 0.36, 0.17);
    rail.bar(Vec3::new(-ASIDE, up, out), Vec3::new(COUNTER_ENDS, up, out), 0.02);
    for x in [-2.6, -1.2, 0.2] {
        rail.bar(Vec3::new(x, up, out), Vec3::new(x, up, COUNTER_Z + 0.2), 0.013);
    }
    let steel = StandardMaterial { metallic: 0.8, ..plain(Color::srgb_u8(0xb8, 0xb4, 0xa8), 0.3) };
    parts.add(rail, 1.0, steel);
}

/// The window beside the tables and the open door, both with the evening behind them.
fn window_and_door(parts: &mut Parts, surfaces: &Surfaces) {
    let outside = Color::srgb_u8(0x24, 0x30, 0x4a);
    let [mut dark, mut frames, mut slats, mut curtain] = [0; 4].map(|_| Shapes::default());
    let window = Vec3::new(-ASIDE + 0.055, 1.65, 1.1);
    dark.cuboid(window, Vec3::new(0.01, 0.9, 1.1), 0.002);
    let door = Vec3::new(0.35, 1.0, FRONT - 0.055);
    dark.cuboid(door, Vec3::new(0.95, 2.0, 0.01), 0.002);
    for z in [-0.58, 0.58] {
        frames.cuboid(window + Vec3::Z * z, Vec3::new(0.06, 1.06, 0.07), 0.01);
    }
    for y in [-0.49, 0.49] {
        frames.cuboid(window + Vec3::Y * y, Vec3::new(0.06, 0.07, 1.1), 0.01);
    }
    for x in [-0.51, 0.51] {
        frames.cuboid(door + Vec3::X * x, Vec3::new(0.08, 2.05, 0.08), 0.01);
    }
    frames.cuboid(door + Vec3::Y * 1.04, Vec3::new(1.1, 0.08, 0.08), 0.01);
    for slat in 0..9 {
        let at = window + Vec3::new(0.012, -0.4 + slat as f32 * 0.1, 0.0);
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_z(0.6));
        slats.turned_cuboid(place, Vec3::new(0.09, 0.006, 1.06), 0.002);
    }
    // Strings of beads hang in the door.
    for string in 0..19 {
        let x = -0.43 + string as f32 * 0.048;
        let at = door + Vec3::new(x, 1.0, -0.03);
        for bead in 0..16 {
            let place = Transform::from_translation(at - Vec3::Y * (0.06 + bead as f32 * 0.075));
            curtain.turned(place, &[(0.0, -0.036), (0.008, -0.02), (0.008, 0.02), (0.0, 0.036)], 6);
        }
    }
    parts.add(dark, 1.0, shines(outside, 0.35));
    parts.add(frames, 1.1, surfaces.wood(UNIFORM));
    parts.add(
        slats,
        1.0,
        StandardMaterial { reflectance: 0.8, ..plain(Color::srgb_u8(0x77, 0x96, 0xa8), 0.15) },
    );
    parts.add(curtain, 1.0, plain(RIPE_PLANTAIN, 0.5));
}

/// The places of the bulbs that light the room.
const BULBS: [Vec3; 2] = [Vec3::new(-0.45, 2.15, -0.55), Vec3::new(-0.6, 2.25, 1.6)];

fn lamps(parts: &mut Parts) {
    let [mut cables, mut bulbs, mut shades] = [0; 3].map(|_| Shapes::default());
    for at in BULBS {
        cables.bar(at + Vec3::Y * 0.02, at.with_y(HIGH), 0.004);
        bulbs.turned(Transform::from_translation(at), &BULB, 16);
        let place = Transform::from_translation(at);
        let shade = [
            (0.17, -0.03),
            (0.13, 0.03),
            (0.05, 0.075),
            (0.02, 0.09),
            (0.018, 0.088),
            (0.048, 0.07),
            (0.127, 0.026),
            (0.166, -0.034),
        ];
        shades.turned(place, &shade, 28);
        parts.room.spawn((
            PointLight {
                color: WARM,
                intensity: 62_000.0,
                range: 9.0,
                radius: 0.03,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at - Vec3::Y * 0.1),
        ));
    }
    parts.add(cables, 1.0, plain(CHARCOAL, 0.8));
    parts.add(bulbs, 1.0, shines(WARM, 9.0));
    parts.add(shades, 1.0, plain(Color::srgb_u8(0x2f, 0x6e, 0x58), 0.4));

    // A chain of small coloured lamps over the counter, and a tube behind the bottles.
    let colors = [BIKE_RED, RIPE_PLANTAIN, Color::srgb_u8(0x3a, 0xa8, 0x5a), UNIFORM];
    let mut small = [0; 4].map(|_| Shapes::default());
    let mut wire = Shapes::default();
    let hangs = |share: f32| {
        let sag = 0.16 * (1.0 - (share * 3.0).fract() * 2.0).powi(2);
        Vec3::new(-ASIDE + 0.1 + share * 6.0, 2.62 + sag, 0.35)
    };
    let mut last = hangs(0.0);
    for step in 1..=36 {
        let next = hangs(step as f32 / 36.001);
        wire.bar(last, next, 0.004);
        let place = Transform::from_translation(next).with_scale(Vec3::splat(0.62));
        small[step % 4].turned(place, &BULB, 10);
        last = next;
    }
    parts.add(wire, 1.0, plain(CHARCOAL, 0.8));
    for (shapes, color) in small.into_iter().zip(colors) {
        parts.add(shapes, 1.0, shines(color, 3.0));
    }
    let pink = Color::srgb_u8(0xe8, 0x3a, 0x9a);
    let mut tube = Shapes::default();
    tube.bar(Vec3::new(-ASIDE + 0.09, 2.36, -2.4), Vec3::new(-ASIDE + 0.09, 2.36, -0.8), 0.016);
    tube.bar(Vec3::new(-0.9, 2.36, BACK + 0.09), Vec3::new(1.0, 2.36, BACK + 0.09), 0.016);
    parts.add(tube, 1.0, shines(pink, 6.0));
    for at in [Vec3::new(-ASIDE + 0.35, 2.3, -1.6), Vec3::new(0.05, 2.3, BACK + 0.35)] {
        parts.room.spawn((
            PointLight { color: pink, intensity: 9_000.0, range: 3.0, ..default() },
            Transform::from_translation(at),
        ));
    }
}

fn furniture(parts: &mut Parts, assets: &AssetServer) {
    let mut put = |file: &str, place: Transform| {
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{file}.glb")));
        parts.room.spawn((WorldAssetRoot(scene), place));
    };
    for table in TABLES {
        put("prop-plastic-table", Transform::from_translation(table));
    }
    for (table, x, color) in
        [(0, -1.0, "blue"), (0, 1.0, "red"), (1, -1.0, "white"), (1, 1.0, "blue")]
    {
        let at = TABLES[table] + Vec3::X * x * TO_THE_CHAIR;
        // The front of the chair looks towards `+z` in its file.
        let turn = Quat::from_rotation_y(-x * FRAC_PI_2);
        put(&format!("prop-chair-{color}"), Transform::from_translation(at).with_rotation(turn));
    }
    put(
        "prop-bottle-crates",
        Transform::from_xyz(2.45, 0.0, -2.0).with_rotation(Quat::from_rotation_y(PI)),
    );
}

/// Loads a packed photo of a wall as numbers, and not as colours.
pub(super) fn as_numbers(settings: &mut ImageLoaderSettings) {
    settings.is_srgb = false;
}
