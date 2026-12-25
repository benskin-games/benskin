//! Paints the leaves, one by one: those behind first, and darker.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{math::Rect, prelude::*};
use fastrand::Rng;

use super::{
    plots::{banana, grass, lawn, palm, weed},
    sheet::{Canvas, Cell},
};

/// How a leaf gets wider and narrower from its foot, at 0, to its tip, at 1.
pub(super) type Shape = fn(f32) -> f32;

/// Widest in the middle, pointed at both ends.
pub(super) fn lance(along: f32) -> f32 {
    (PI * along.powf(0.8)).sin().max(0.0).powf(0.8)
}

/// Widest near its tip, as a leaf of an almond tree.
pub(super) fn spoon(along: f32) -> f32 {
    (PI * along.powf(1.7)).sin().max(0.0).powf(0.6).max(0.08 * (1.0 - along))
}

/// Almost as wide everywhere.
pub(super) fn paddle(along: f32) -> f32 {
    (along * 9.0).min(1.0).sqrt() * (1.0 - along.powi(5)).max(0.0).sqrt()
}

/// Wide at its foot, and thinner up to its tip.
pub(super) fn blade(along: f32) -> f32 {
    (1.0 - along).max(0.0).powf(0.6) * (0.55 + 0.45 * (along * 4.0).min(1.0))
}

/// A thin line.
fn line(along: f32) -> f32 {
    1.0 - 0.6 * along
}

/// One leaf, in widths of its cell.
#[derive(Clone, Copy)]
pub(super) struct Leaf {
    pub(super) long: f32,
    /// Half its width where it is widest.
    pub(super) half: f32,
    pub(super) shape: Shape,
    /// How far its tip is beside the straight line, as a share of its length.
    pub(super) bend: f32,
    pub(super) color: Vec3,
    /// How many veins leave the one in the middle.
    pub(super) veins: f32,
}

impl Canvas {
    /// Paints a leaf that grows from `foot` towards this angle: 0 is to the right, a quarter turn is up.
    pub(super) fn leaf(&mut self, foot: Vec2, angle: f32, leaf: Leaf) {
        let way = Vec2::from_angle(angle);
        let scale = self.wide as f32;
        let reach = leaf.half + leaf.bend.abs() * leaf.long * 0.4;
        let tip = foot + way * leaf.long + way.perp() * leaf.bend * leaf.long;
        let part = Rect::from_corners(foot, tip).inflate(reach + 0.01);
        self.paint(part, |at| {
            let from = at - foot;
            let along = from.dot(way) / leaf.long;
            if !(0.0..=1.0).contains(&along) {
                return None;
            }
            let half = leaf.half * (leaf.shape)(along);
            let aside = from.dot(way.perp()) - leaf.bend * along * along * leaf.long;
            // How much of the texel the leaf covers.
            let full = ((half - aside.abs()) * scale + 0.5).clamp(0.0, 1.0);
            if full == 0.0 {
                return None;
            }
            let side = (aside / half.max(1e-4)).clamp(-1.0, 1.0);
            // One half of a leaf looks to the light, and its middle is a groove.
            let mut light = 0.92 + 0.26 * along + 0.1 * side - 0.12 * side.abs().powi(4);
            if leaf.veins > 0.0 {
                let vein = (along * leaf.veins - side.abs() * 1.3).rem_euclid(1.0);
                light += 0.1 * (1.0 - (vein - 0.5).abs() * 7.0).max(0.0);
                let rib = (0.0035 + 0.05 * leaf.half) * (1.1 - along);
                light += 0.32 * (1.0 - aside.abs() / rib).max(0.0);
            }
            Some((leaf.color * light).extend(full).to_array())
        });
    }

    /// A thin stem between two places.
    pub(super) fn stem(&mut self, from: Vec2, to: Vec2, half: f32, color: Vec3) {
        let way = to - from;
        let leaf = Leaf { long: way.length(), half, shape: line, bend: 0.0, color, veins: 0.0 };
        self.leaf(from, way.to_angle(), leaf);
    }

    /// A round spot, such as a petal.
    pub(super) fn spot(&mut self, at: Vec2, half: f32, color: Vec3) {
        let scale = self.wide as f32;
        self.paint(Rect::from_center_half_size(at, Vec2::splat(half)), |here| {
            let away = here.distance(at);
            let full = ((half - away) * scale + 0.5).clamp(0.0, 1.0);
            let light = 0.85 + 0.25 * (here.y - at.y) / half;
            (full > 0.0).then(|| (color * light).extend(full).to_array())
        });
    }

    /// Fills the cell.
    fn fill(&mut self, color: Vec3) {
        self.texels.fill(color.extend(1.0).to_array());
    }
}

const WOOD: Vec3 = Vec3::new(0.40, 0.31, 0.22);
/// The approved green of all leaves, and those of older and younger ones.
pub(super) const GREEN: Vec3 = Vec3::new(0.27, 0.50, 0.22);
const DEEP: Vec3 = Vec3::new(0.17, 0.37, 0.17);
pub(super) const FRESH: Vec3 = Vec3::new(0.45, 0.62, 0.24);
pub(super) const DRY: Vec3 = Vec3::new(0.66, 0.58, 0.32);
/// A leaf of an almond tree before it falls.
const OLD: Vec3 = Vec3::new(0.62, 0.22, 0.12);

/// The colour of one leaf: darker when it lies `behind` others, from 0 to 1.
pub(super) fn green(rng: &mut Rng, behind: f32) -> Vec3 {
    let fresh = rng.f32().powi(2);
    let own = GREEN.lerp(DEEP, 0.55 * rng.f32()).lerp(FRESH, 0.65 * fresh);
    own * (1.0 - 0.5 * behind) * (0.9 + 0.2 * rng.f32())
}

/// How the leaves of a twig stand.
#[derive(Clone, Copy)]
struct Twig {
    /// Leaves in each of the three layers.
    leaves: u16,
    leaf: Leaf,
    /// The angle between the twig and a leaf at its foot, and at its tip.
    opens: (f32, f32),
    /// Where the first leaf stands along the twig, from 0 to 1.
    from: f32,
    /// The share of its leaves that are old and red.
    old: f32,
}

/// A twig that fills the cell from its foot.
fn twig(canvas: &mut Canvas, rng: &mut Rng, twig: Twig) {
    let Twig { leaves, leaf, opens, from, old } = twig;
    for behind in [1.0, 0.5, 0.0] {
        let lean = (rng.f32() - 0.5) * 0.3;
        let point = |along: f32| {
            Vec2::new(
                0.5 + lean * along * along + 0.5 * behind * (along - 0.2) * lean,
                0.74 * along,
            )
        };
        for step in 0..8u8 {
            let at = |step: u8| point(f32::from(step) / 8.0);
            canvas.stem(
                at(step),
                at(step + 1),
                0.008 - 0.0006 * f32::from(step),
                WOOD * (1.0 - 0.4 * behind),
            );
        }
        for number in 0..leaves {
            let along =
                from + (1.0 - from) * (f32::from(number) + rng.f32() * 0.6) / f32::from(leaves);
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let turn = opens.0 + (opens.1 - opens.0) * along + (rng.f32() - 0.5) * 0.5;
            let foot = point(along);
            let size = (0.75 + 0.4 * rng.f32()) * (1.0 - 0.25 * along);
            // It ends inside the cell.
            let angle = FRAC_PI_2 + side * turn;
            let way = Vec2::from_angle(angle);
            let room = ((if way.x > 0.0 { 0.97 - foot.x } else { foot.x - 0.03 })
                / way.x.abs().max(0.05))
            .min((0.97 - foot.y) / way.y.max(0.05));
            let long = (leaf.long * size).min(room.max(0.04));
            let is_old = old > 0.0 && rng.f32() < old;
            let color = green(rng, behind);
            let one = Leaf {
                long,
                half: leaf.half * size * (long / (leaf.long * size)).sqrt(),
                bend: leaf.bend * side * (0.4 + rng.f32()),
                color: if is_old { OLD.lerp(color, 0.25) } else { color },
                ..leaf
            };
            canvas.leaf(foot, angle, one);
        }
    }
}

/// The picture of a cell that shows leaves, or nothing for one that shows bark.
pub(super) fn painted(cell: Cell, square: usize) -> Option<Canvas> {
    let mut rng = Rng::with_seed(cell as u64 + 11);
    let rng = &mut rng;
    let mut canvas = Canvas::new(cell, square, GREEN * 0.8);
    let on = &mut canvas;
    let leaf =
        |long, half, shape, bend, veins| Leaf { long, half, shape, bend, color: GREEN, veins };
    match cell {
        Cell::Long => {
            let leaf = leaf(0.46, 0.062, lance, -0.14, 11.0);
            twig(on, rng, Twig { leaves: 12, leaf, opens: (1.75, 0.25), from: 0.12, old: 0.0 });
        }
        Cell::Round => {
            let leaf = leaf(0.46, 0.125, spoon, -0.05, 9.0);
            twig(on, rng, Twig { leaves: 8, leaf, opens: (1.8, 0.2), from: 0.2, old: 0.045 });
        }
        Cell::Narrow => {
            let leaf = leaf(0.42, 0.024, lance, -0.3, 0.0);
            twig(on, rng, Twig { leaves: 19, leaf, opens: (1.5, 0.3), from: 0.08, old: 0.0 });
        }
        Cell::Cane => {
            let leaf = leaf(0.36, 0.021, lance, -0.12, 0.0);
            twig(on, rng, Twig { leaves: 20, leaf, opens: (1.3, 0.3), from: 0.05, old: 0.0 });
        }
        Cell::Small => small_leaves(on, rng),
        Cell::Blossom => {
            small_feathers(on, rng);
            bunches(on, rng, [Vec3::new(0.84, 0.11, 0.07), Vec3::new(0.97, 0.30, 0.12)]);
        }
        Cell::Pink => {
            small_leaves(on, rng);
            flowers(
                on,
                rng,
                150,
                0.032,
                [Vec3::new(0.80, 0.16, 0.46), Vec3::new(0.93, 0.36, 0.62)],
            );
        }
        Cell::Feather => small_feathers(on, rng),
        Cell::Palm => palm(on, rng),
        Cell::Banana => banana(on, rng),
        Cell::Blade => {
            let one =
                Leaf { long: 1.98, half: 0.42, shape: blade, bend: 0.0, color: GREEN, veins: 0.0 };
            on.leaf(Vec2::new(0.5, 0.0), FRAC_PI_2, one);
            on.stem(Vec2::new(0.5, 0.0), Vec2::new(0.5, 1.8), 0.05, FRESH * 1.15);
        }
        Cell::Mass => {
            on.fill(DEEP * 0.45);
            for number in 0..150u8 {
                let foot = Vec2::new(rng.f32(), rng.f32() * 1.1 - 0.1);
                let behind = 1.0 - f32::from(number) / 150.0;
                let color = green(rng, behind) * 0.85;
                let leaf = Leaf { color, ..leaf(0.24, 0.05, lance, 0.1, 6.0) };
                on.leaf(foot, FRAC_PI_2 + (rng.f32() - 0.5) * 3.6, leaf);
            }
        }
        Cell::Grass | Cell::Ears => grass(on, rng, cell == Cell::Ears),
        Cell::Lawn => lawn(on, rng),
        Cell::Heart => {
            // Two halves that hang over the stem, and the leaf itself.
            for side in [-1.0, 1.0] {
                let lobe = leaf(0.36, 0.15, lance, 0.0, 0.0);
                on.leaf(Vec2::new(0.5, 0.33), -FRAC_PI_2 + side * 0.62, lobe);
            }
            on.leaf(Vec2::new(0.5, 0.12), FRAC_PI_2, leaf(0.86, 0.36, lance, 0.0, 7.0));
        }
        Cell::Hand => {
            for finger in 0..7u8 {
                let turn = (f32::from(finger) - 3.0) * 0.72;
                let long = 0.5 - 0.035 * turn.abs();
                let middle = Vec2::new(0.5, 0.42);
                let one = Leaf { color: GREEN * 1.05, ..leaf(long, 0.075, spoon, 0.0, 6.0) };
                on.leaf(middle, FRAC_PI_2 + turn, one);
                for side in [-0.32, 0.32] {
                    let foot = middle + Vec2::from_angle(FRAC_PI_2 + turn) * long * 0.45;
                    let short =
                        Leaf { color: GREEN * 1.05, ..leaf(long * 0.42, 0.04, lance, 0.0, 0.0) };
                    on.leaf(foot, FRAC_PI_2 + turn + side * 1.6, short);
                }
            }
        }
        Cell::Weed | Cell::Flowers => weed(on, rng, cell == Cell::Flowers),
        Cell::Bark | Cell::PaleBark | Cell::PalmBark | Cell::Stem => return None,
    }
    Some(canvas)
}

/// Side twigs with small leaves, up to the edges of the cell.
fn small_leaves(on: &mut Canvas, rng: &mut Rng) {
    for behind in [1.0, 0.6, 0.3, 0.0] {
        for number in 0..9u8 {
            let foot = Vec2::new(0.5, 0.05 + 0.055 * f32::from(number));
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let angle =
                FRAC_PI_2 + side * (1.35 - 0.13 * f32::from(number)) * (0.6 + 0.6 * rng.f32());
            let way = Vec2::from_angle(angle);
            let long = (0.42 / way.x.abs().max(0.1)).min((0.9 - foot.y) / way.y.max(0.1)).min(0.5);
            on.stem(foot, foot + way * long, 0.005, WOOD * (1.0 - 0.4 * behind));
            for step in 1..9u8 {
                let at = foot + way * long * f32::from(step) / 8.0;
                let side = if step % 2 == 0 { 0.9 } else { -0.9 };
                let turn = if step == 8 { 0.0 } else { side };
                let leaf = Leaf {
                    long: 0.075 + 0.035 * rng.f32(),
                    half: 0.024,
                    shape: lance,
                    bend: 0.0,
                    color: green(rng, behind),
                    veins: 5.0,
                };
                on.leaf(at, angle + turn + 0.4 * (rng.f32() - 0.5), leaf);
            }
        }
    }
}

/// Three leaves, each made of pairs of tiny ones, as those of a flamboyant.
fn small_feathers(on: &mut Canvas, rng: &mut Rng) {
    for (behind, lean) in [(0.9, 0.5), (0.9, -0.5), (0.45, 0.24), (0.45, -0.24), (0.0, 0.03)] {
        let foot = Vec2::new(0.5, 0.0);
        let way = Vec2::from_angle(FRAC_PI_2 + lean);
        on.stem(foot, foot + way * 0.92, 0.006, GREEN * 0.8);
        for pair in 2..15u8 {
            let along = f32::from(pair) / 15.0;
            let at = foot + way * 0.92 * along;
            for side in [-1.0, 1.0] {
                let angle = FRAC_PI_2 + lean + side * (1.25 - 0.5 * along);
                let out = Vec2::from_angle(angle);
                let long = 0.25 * (PI * (0.1 + 0.85 * along)).sin().max(0.2);
                let color = green(rng, behind) * 1.08;
                for step in 1..15u8 {
                    let place = at + out * long * f32::from(step) / 14.0;
                    for turn in [-1.0, 1.0] {
                        let leaf = Leaf {
                            long: 0.024,
                            half: 0.0075,
                            shape: paddle,
                            bend: 0.0,
                            color,
                            veins: 0.0,
                        };
                        on.leaf(place, angle + turn, leaf);
                    }
                }
            }
        }
    }
}

/// Small bunches of flowers, with leaves between them.
fn bunches(on: &mut Canvas, rng: &mut Rng, colors: [Vec3; 2]) {
    const BUNCHES: u8 = 44;
    for bunch in 0..BUNCHES {
        // The golden angle spreads them evenly.
        let away = ((f32::from(bunch) + 0.5) / f32::from(BUNCHES)).sqrt() * 0.42;
        let turn = Vec2::from_angle(f32::from(bunch) * 2.4 + 0.5 * rng.f32());
        let middle = Vec2::new(0.5, 0.53) + turn * away;
        for _ in 0..13 {
            let aside = Vec2::from_angle(rng.f32() * PI * 2.0) * rng.f32().sqrt() * 0.055;
            let color = colors[0].lerp(colors[1], rng.f32()) * (0.72 + 0.4 * rng.f32());
            for petal in 0..5u8 {
                let out = Vec2::from_angle(f32::from(petal) * PI * 0.4 + away * 40.0) * 0.011;
                on.spot(middle + aside + out, 0.0095, color);
            }
        }
    }
}

/// Flowers of these colours, thicker towards the tip of the twig.
fn flowers(on: &mut Canvas, rng: &mut Rng, count: u8, half: f32, colors: [Vec3; 2]) {
    for _ in 0..count {
        let away = rng.f32().sqrt() * 0.42;
        let turn = Vec2::from_angle(rng.f32() * PI * 2.0);
        let middle = Vec2::new(0.5, 0.54) + turn * away;
        let color = colors[0].lerp(colors[1], rng.f32()) * (0.75 + 0.35 * rng.f32());
        for petal in 0..4u8 {
            let out = Vec2::from_angle(f32::from(petal) * FRAC_PI_2 + away * 40.0) * half * 0.55;
            on.spot(middle + out, half * 0.62, color * (0.9 + 0.05 * f32::from(petal)));
        }
    }
}
