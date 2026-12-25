//! The street lamps, which the game makes itself: a round pole that grows thinner, an arm in one
//! curve, and a head like the back of a spoon. A file would hold one number of sides for all levels.

use benskin_sim::map::ObjectKind;
use bevy::prelude::*;

use crate::{
    finish::Stuff,
    soup::{Ring, Skin, Soup, ring},
    town_look::Look,
};

/// The middle of the glass, seen from the foot of the pole, in metres. The arm reaches towards `+x`.
pub(crate) const GLASS: Vec3 = Vec3::new(1.243, 5.303, 0.0);
/// Half the length, the depth and half the width of the glass, in metres.
const BOWL: Vec3 = Vec3::new(0.205, 0.06, 0.098);
/// From the end of the arm to the middle of the glass, along the head, in metres.
const TO_THE_GLASS: f32 = 0.33;
/// How far the glass is under the middle line of the head, in metres.
const UNDER: f32 = 0.045;
/// How much the arm and the head rise towards the road, in radians.
const RISE: f32 = 0.12;

const STEEL: Skin = Skin(Color::srgb_u8(0xae, 0xb6, 0xb9), Stuff::Steel);
const SHELL: Skin = Skin(Color::srgb_u8(0xc3, 0xc9, 0xca), Stuff::Steel);
const OLD_STEEL: Skin = Skin(Color::srgb_u8(0x93, 0x95, 0x92), Stuff::Steel);
const DARK: Skin = Skin(Color::srgb_u8(0x3c, 0x40, 0x44), Stuff::Plain);
const FOOTING: Skin = Skin(Color::srgb_u8(0xa3, 0x9b, 0x8e), Stuff::Concrete);

/// How much of a lamp shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Detail {
    /// Every bolt.
    Whole,
    /// What a light level shows of the lamp beside the player.
    Light,
    /// From some way off, on every level.
    Far,
}

/// One section of the head: how far it is from the arm, half its width, and how far it reaches up and
/// down, in metres.
const HEAD: [[f32; 4]; 9] = [
    [0.0, 0.040, 0.040, 0.040],
    [0.07, 0.050, 0.046, 0.042],
    [0.14, 0.085, 0.064, 0.046],
    [0.23, 0.116, 0.080, 0.050],
    [0.34, 0.128, 0.084, 0.050],
    [0.45, 0.122, 0.074, 0.050],
    [0.54, 0.098, 0.054, 0.044],
    [0.60, 0.062, 0.032, 0.030],
    [0.625, 0.022, 0.010, 0.012],
];

/// A lamp from its foot to the end of its arm.
struct Shape {
    /// The middle of the pole and of the arm, each with the radius.
    path: Vec<(Vec3, f32)>,
    /// How much the head rises.
    rise: f32,
    is_broken: bool,
}

/// The place and the radius at `along`, from 0 to 1, of the curve between these places.
fn curve(ends: [Vec3; 4], radii: [f32; 2], along: f32) -> (Vec3, f32) {
    let [a, b, c, d] = ends;
    let left = 1.0 - along;
    let at = a * left.powi(3)
        + b * 3.0 * left * left * along
        + c * 3.0 * left * along * along
        + d * along.powi(3);
    (at, radii[0].lerp(radii[1], along))
}

impl Shape {
    fn of(look: Look, detail: Detail) -> Option<Self> {
        let is_broken = match look {
            Look::Lamp => false,
            Look::Object(ObjectKind::BrokenLamp) => true,
            _ => return None,
        };
        let steps: u8 = match detail {
            Detail::Whole => 9,
            Detail::Light => 4,
            // The dent has rings of its own.
            Detail::Far if is_broken => 2,
            Detail::Far => 3,
        };
        let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
        let rise = if is_broken { -0.38 } else { RISE };
        let (mut path, ends) = if is_broken {
            // A truck was here: the pole has a dent, and leans over the road.
            let end = at(1.05, 4.66);
            let pole = vec![
                (at(0.0, 0.0), 0.07),
                (at(0.0, 1.18), 0.064),
                (at(0.035, 1.36), 0.054),
                (at(0.09, 1.54), 0.062),
            ];
            (pole, [at(0.33, 3.75), at(0.41, 4.4), at(0.63, 4.82), end])
        } else {
            let way = Vec3::new(RISE.cos(), RISE.sin(), 0.0);
            let glass = GLASS + Vec3::new(-RISE.sin(), RISE.cos(), 0.0) * UNDER;
            let end = glass - way * TO_THE_GLASS;
            (vec![(at(0.0, 0.0), 0.07)], [at(0.0, 4.35), at(0.0, 5.02), end - way * 0.5, end])
        };
        if detail == Detail::Whole && !is_broken {
            // The shade of the ground ends here.
            path.push((at(0.0, 0.7), 0.067));
        }
        path.extend(
            (0..=steps).map(|step| curve(ends, [0.047, 0.034], f32::from(step) / f32::from(steps))),
        );
        Some(Self { path, rise, is_broken })
    }

    fn skins(&self) -> [Skin; 2] {
        if self.is_broken { [OLD_STEEL; 2] } else { [STEEL, SHELL] }
    }

    /// Where the head starts, and which way it looks.
    fn head(&self) -> Transform {
        let end = self.path.last().map_or(Vec3::ZERO, |it| it.0);
        Transform::from_translation(end).with_rotation(Quat::from_rotation_z(self.rise))
    }

    /// The shell of the head.
    fn shell(&self, sections: &[usize], sides: u8) -> Soup {
        let place = self.head();
        let rings: Vec<Ring> = sections
            .iter()
            .map(|&section| {
                let [along, half, up, down] = HEAD[section];
                let mut ring = ring(Vec3::X * along, Vec3::X, Vec2::new(half, 1.0), 2.4, sides);
                for corner in &mut ring {
                    corner.y *= if corner.y > 0.0 { up } else { down };
                    *corner = place.transform_point(*corner);
                }
                ring
            })
            .collect();
        Soup::over(&rings, self.skins()[1])
    }

    /// The small things that only show up close.
    fn trimmings(&self) -> Soup {
        let [steel, shell] = self.skins();
        let up = |radii: &[(f32, f32)]| -> Vec<(Vec3, f32)> {
            radii.iter().map(|&(y, radius)| (Vec3::Y * y, radius)).collect()
        };
        let mut all = Soup::default();
        // The plate that the bolts hold, and the foot of the pole that widens towards it.
        let plate = [(0.13, 0.130), (0.150, 0.130), (0.157, 0.124)]
            .map(|(y, half)| ring(Vec3::Y * y, Vec3::Y, Vec2::splat(half), 6.0, 16));
        all.join(Soup::over(&plate, steel));
        let foot =
            up(&[(0.155, 0.096), (0.19, 0.086), (0.26, 0.079), (0.367, 0.077), (0.375, 0.073)]);
        all.join(Soup::tube(&foot, 12, steel));
        for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let at = Vec3::new(x, 0.0, z) * 0.098;
            let bolt = [(0.150, 0.016), (0.166, 0.016), (0.174, 0.011), (0.177, 0.004)];
            all.join(Soup::tube(&bolt.map(|(y, radius)| (at + Vec3::Y * y, radius)), 6, DARK));
        }
        // The door to the wires, on the side away from the road.
        let door = |grow: f32, out: f32| -> Ring {
            ring(Vec3::ZERO, Vec3::Y, Vec2::new(0.042, 0.13) * grow, 5.0, 16)
                .into_iter()
                .map(|it| {
                    let around = it.z / 0.068;
                    let away = 0.0665 + out;
                    Vec3::new(-around.cos() * away, 0.78 + it.x, around.sin() * away)
                })
                .collect()
        };
        all.join(Soup::over(&[door(1.0, -0.006), door(1.0, 0.004), door(0.9, 0.008)], steel));
        // Where the arm sits on the pole.
        if !self.is_broken {
            let collar = [(4.27, 0.049), (4.275, 0.058), (4.36, 0.057), (4.365, 0.048)];
            all.join(Soup::tube(&up(&collar), 12, steel));
        }
        let head = self.head();
        // The clamp around the arm, and the eye on top that sees when the night falls.
        let clamp = [(-0.035, 0.036), (-0.028, 0.044), (0.03, 0.046), (0.036, 0.038)];
        let clamp = clamp.map(|(x, radius)| (head.transform_point(Vec3::X * x), radius));
        all.join(Soup::tube(&clamp, 12, shell));
        if !self.is_broken {
            let eye = [(0.070, 0.028), (0.108, 0.028), (0.122, 0.021), (0.127, 0.008)];
            let eye =
                eye.map(|(y, radius)| (head.transform_point(Vec3::new(0.25, y, 0.0)), radius));
            all.join(Soup::tube(&eye, 10, DARK));
        }
        // The frame of the glass. Without its glass, the head shows a dark hole.
        let frame = |down: f32, grow: f32| {
            let half = Vec2::new(BOWL.z + grow, BOWL.x + grow);
            ring(Vec3::new(TO_THE_GLASS, -down, 0.0), Vec3::NEG_Y, half, 2.2, 20)
                .into_iter()
                .map(|it| head.transform_point(it))
                .collect::<Ring>()
        };
        all.join(Soup::over(
            &[frame(0.030, 0.012), frame(0.056, 0.012), frame(0.060, 0.006)],
            shell,
        ));
        if self.is_broken {
            // The bulb hangs from its wire.
            let hang = |x: f32, down: f32| {
                head.transform_point(Vec3::new(TO_THE_GLASS + 0.05, -0.05, 0.0))
                    + Vec3::new(x, -down, 0.0)
            };
            let wire = [(0.0, 0.0), (0.012, 0.08), (0.006, 0.17), (0.0, 0.24)];
            all.join(Soup::tube(&wire.map(|(x, down)| (hang(x, down), 0.005)), 5, DARK));
            let bulb = [
                (0.23, 0.004),
                (0.235, 0.016),
                (0.28, 0.018),
                (0.31, 0.032),
                (0.345, 0.036),
                (0.375, 0.026),
            ];
            let glass = Skin(Color::srgb_u8(0xd9, 0xd6, 0xc8), Stuff::Plain);
            all.join(Soup::tube(&bulb.map(|(down, radius)| (hang(0.0, down), radius)), 8, glass));
        }
        all
    }
}

/// Whether the game makes this look itself.
pub(crate) fn is_one(look: Look) -> bool {
    matches!(look, Look::Lamp | Look::Object(ObjectKind::BrokenLamp))
}

/// The lamp of this look, or nothing when it is something else.
pub(crate) fn soup(look: Look, detail: Detail) -> Option<Soup> {
    let shape = Shape::of(look, detail)?;
    let (around, sections, footing): (u8, &[usize], &[(f32, f32)]) = match detail {
        Detail::Whole => {
            (12, &[0, 1, 2, 3, 4, 5, 6, 7, 8], &[(-0.3, 0.22), (0.10, 0.22), (0.13, 0.19)])
        }
        Detail::Light => (6, &[0, 2, 4, 6, 7], &[(-0.3, 0.22), (0.13, 0.19)]),
        Detail::Far => (5, &[0, 3, 6], &[(-0.2, 0.20), (0.13, 0.18)]),
    };
    let mut lamp = Soup::tube(&shape.path, around, shape.skins()[0]);
    lamp.join(shape.shell(sections, if detail == Detail::Whole { 16 } else { around + 1 }));
    let footing: Vec<_> = footing.iter().map(|&(y, radius)| (Vec3::Y * y, radius)).collect();
    let sides = match detail {
        Detail::Whole => 16,
        Detail::Light => 10,
        Detail::Far => 6,
    };
    lamp.join(Soup::tube(&footing, sides, FOOTING));
    if detail == Detail::Whole {
        lamp.join(shape.trimmings());
    }
    Some(lamp)
}

/// The glass of a lamp, seen from [`GLASS`]: a bowl that hangs under the head.
pub(crate) fn glass() -> Mesh {
    let ring = |down: f32, wide: f32| {
        let half = Vec2::new(BOWL.z, BOWL.x) * wide;
        ring(Vec3::NEG_Y * down, Vec3::NEG_Y, half, 2.2, 10)
    };
    // It starts inside the head.
    let bowl = [ring(-0.02, 1.0), ring(0.012, 0.98), ring(0.034, 0.75), ring(0.042, 0.35)];
    let turn = Transform::from_rotation(Quat::from_rotation_z(RISE));
    let mut all = Soup::default();
    all.add(&Soup::over(&bowl, Skin(Color::WHITE, Stuff::Plain)), turn);
    all.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: [Look; 2] = [Look::Lamp, Look::Object(ObjectKind::BrokenLamp)];

    fn count(look: Look, detail: Detail) -> usize {
        soup(look, detail).map_or(0, |it| it.len())
    }

    #[test]
    fn a_light_level_has_room_for_every_lamp() {
        for look in BOTH {
            let [whole, light, far] =
                [Detail::Whole, Detail::Light, Detail::Far].map(|it| count(look, it));
            // The model from a file had 100, near and far.
            assert!(
                far <= 110 && light <= 200 && whole <= 2_000,
                "{look:?}: {whole} {light} {far}"
            );
        }
        assert_eq!(count(Look::Kiosk, Detail::Whole), 0);
    }

    #[test]
    fn the_glass_hangs_under_the_head_of_the_lamp() {
        let lamp = Shape::of(Look::Lamp, Detail::Far).unwrap();
        let middle = lamp.head().transform_point(Vec3::new(TO_THE_GLASS, -UNDER, 0.0));
        assert!(middle.distance(GLASS) < 1e-4, "{middle}");
    }

    #[test]
    fn the_arm_has_no_corner() {
        let lamp = Shape::of(Look::Lamp, Detail::Whole).unwrap();
        for part in lamp.path.windows(3) {
            let turn = (part[1].0 - part[0].0).angle_between(part[2].0 - part[1].0);
            assert!(turn < 0.35, "{turn} at {}", part[1].0);
        }
    }
}
