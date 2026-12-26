//! The plain boxes that show two buildings with many gaps from far.

use bevy::prelude::*;

/// The floors, the posts, the walls and the tank of an unfinished house.
pub(super) fn unfinished() -> Vec<(Vec3, Vec3, Option<Color>)> {
    // They lie inside the parts of the model, at the same places.
    let floors = [3.3, 6.5, 9.7].map(|y| (Vec3::new(0.0, y, 0.0), Vec3::new(10.9, 0.18, 8.8)));
    let posts = [(-4.8, 3.65), (-4.8, -3.95), (4.8, 3.65), (4.8, -3.95)]
        .map(|(x, z)| (Vec3::new(x, 4.9, z), Vec3::new(0.3, 9.6, 0.3)));
    let walls = (Vec3::new(0.0, 1.6, -3.82), Vec3::new(9.1, 2.7, 0.1));
    let tank = (Vec3::new(-0.7, 11.0, -2.35), Vec3::new(3.3, 2.3, 2.3));
    floors
        .into_iter()
        .chain(posts)
        .chain([walls, tank])
        .map(|(at, size)| (at, size, None))
        .collect()
}

/// The fence, the hut, the gate and the sign of the scrapyard. Those of the fence lie between the two
/// sides of its sheets, so that nobody in the yard sees them.
pub(super) fn scrapyard() -> Vec<(Vec3, Vec3, Option<Color>)> {
    const SHEETS: Color = Color::srgb_u8(0x75, 0x52, 0x40);
    const HUT: Color = Color::srgb_u8(0x4f, 0x5c, 0x58);
    const IRON: Color = Color::srgb_u8(0x6b, 0x42, 0x30);
    const SIGN: Color = Color::srgb_u8(0xcf, 0xc4, 0xab);
    const THIN: f32 = 0.008;
    let fence =
        |x, z, wide, deep| (Vec3::new(x, 0.93, z), Vec3::new(wide, 1.74, deep), Some(SHEETS));
    let post = |x| (Vec3::new(x, 1.42, 3.457), Vec3::new(0.09, 2.8, 0.09), Some(IRON));
    vec![
        fence(0.0, -3.557, 8.96, THIN),
        fence(-4.514, -0.043, THIN, 6.88),
        fence(4.514, -0.043, THIN, 6.88),
        fence(-3.56, 3.471, 1.84, THIN),
        fence(3.56, 3.471, 1.84, THIN),
        (Vec3::new(-2.82, 1.16, -2.293), Vec3::new(2.04, 2.04, 1.54), Some(HUT)),
        post(-2.62),
        post(2.62),
        (Vec3::new(0.0, 2.8, 3.457), Vec3::new(5.3, 0.08, 0.06), Some(IRON)),
        (Vec3::new(0.0, 3.17, 3.457), Vec3::new(2.2, 0.5, 0.02), Some(SIGN)),
    ]
}
