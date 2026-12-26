//! Trees and bushes with a crown: a trunk, its branches, and a cloud of twigs at the end of each one.

use std::f32::consts::TAU;

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    plant::{Paint, Plant},
    sheet::Cell,
};

/// A part of the crown: its middle and half its size, in metres.
pub(super) type Cloud = (Vec3, Vec3);

/// How a tree with a crown grows.
pub(super) struct Crown<'a> {
    /// The trunk, from the ground up, with its radius.
    pub(super) trunk: &'a [(Vec3, f32)],
    pub(super) bark: Paint,
    /// The step of the trunk from which branches leave.
    pub(super) branches_from: usize,
    pub(super) clouds: &'a [Cloud],
    /// The leaves, and what a share of the twigs shows in their place.
    pub(super) leaves: Paint,
    pub(super) flowers: Option<(Paint, f32)>,
    /// The length of a twig, in metres, and how many there are for each square metre of a cloud.
    pub(super) twig: f32,
    pub(super) thick: f32,
    /// How much its twigs hang, from 0 to 1.
    pub(super) hangs: f32,
}

/// A direction that is as likely as any other.
fn any_way(rng: &mut Rng) -> Vec3 {
    let up = rng.f32() * 2.0 - 1.0;
    let around = Vec2::from_angle(rng.f32() * TAU) * (1.0 - up * up).sqrt();
    Vec3::new(around.x, up, around.y)
}

/// Where on its cloud a twig grows. The first ones of a cloud are always spread evenly over it, however
/// many there are, so nobody looks between them into the dark. Few grow down into the shade.
fn spread(number: usize, start: Vec2) -> Vec3 {
    /// Two steps that never come back to a place where they were.
    const STEPS: Vec2 = Vec2::new(0.754_877_7, 0.569_840_3);
    let place = (start + STEPS * number as f32).fract();
    let up = 1.0 - 1.8 * place.x;
    let around = Vec2::from_angle(place.y * TAU) * (1.0 - up * up).sqrt();
    Vec3::new(around.x, up, around.y)
}

/// Places along a branch that leaves the trunk sideways and then turns up.
fn branch(from: Vec3, to: Vec3, radius: f32, steps: u8) -> Vec<(Vec3, f32)> {
    let elbow = from.lerp(to, 0.5) + Vec3::new(to.x - from.x, 0.0, to.z - from.z) * 0.18
        - Vec3::Y * 0.12 * from.distance(to);
    let at = |step: u8| {
        let along = f32::from(step) / f32::from(steps);
        let place = from.lerp(elbow, along).lerp(elbow.lerp(to, along), along);
        (place, radius * (1.0 - 0.75 * along))
    };
    (0..=steps).map(at).collect()
}

/// How many of the twigs of a crown every step of detail shows, and how large they are. They make its
/// outline, so it stays the same from any distance.
pub(super) const OUTLINE: (f32, f32) = (0.36, 1.42);
/// The same, for a crown that only throws a shadow. Fewer twigs are larger, so that it hides as much of
/// the sky.
const SHADOW: (f32, f32) = (0.085, 2.15);
/// How large the twigs are that fill the crown up close.
const INSIDE: f32 = 0.92;

/// The tips of the twigs stay this share of a twig outside of the clouds at most.
const LEAVES_REACH: f32 = 0.1;

impl Crown<'_> {
    /// How far the clouds reach from the stem, in metres.
    fn reaches(&self) -> f32 {
        self.clouds
            .iter()
            .map(|(at, half)| at.xz().length() + half.x.max(half.z))
            .fold(0.0, f32::max)
    }

    /// Each step of detail has the branches and the twigs of the step below it, at the same places, and
    /// more twigs between them.
    pub(super) fn grow(&self, plant: &mut Plant, detail: Detail, rng: &mut Rng) {
        let outline = if detail == Detail::Far { SHADOW } else { OUTLINE };
        self.grow_with(outline, plant, detail, rng);
    }

    /// The same, with this share of its twigs as its outline, this much larger.
    pub(super) fn grow_with(
        &self,
        (outline, larger): (f32, f32),
        plant: &mut Plant,
        detail: Detail,
        rng: &mut Rng,
    ) {
        let (sides, steps) = match detail {
            Detail::Best => (14, 6),
            Detail::Good => (10, 5),
            Detail::Some => (6, 3),
            Detail::Far => (3, 1),
        };
        if detail == Detail::Far {
            let ends = [self.trunk[0], self.trunk[self.trunk.len() - 1]];
            plant.stem(&ends, sides, self.bark);
        } else {
            plant.stem(self.trunk, sides, self.bark);
        }
        // Where the crown is widest, half its size, and its highest and lowest place.
        let (low, high) = self.clouds.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), it| {
            (low.min(it.0 - it.1), high.max(it.0 + it.1))
        });
        let (middle, half) = (low.midpoint(high), (high - low) / 2.0);
        if detail != Detail::Far {
            let places = self.trunk.len() - self.branches_from;
            for (number, cloud) in self.clouds.iter().enumerate() {
                let (from, radius) = self.trunk[self.branches_from + number % places];
                if from.distance(cloud.0) > 0.4 {
                    let path = branch(from, cloud.0, radius * 0.62, steps);
                    plant.stem(&path, sides.div_ceil(2).max(3), self.bark);
                }
            }
        }
        let all = match detail {
            Detail::Best => 2.1,
            Detail::Good => 1.5,
            Detail::Some | Detail::Far => 0.0,
        };
        if self.thick > 0.0 && detail != Detail::Far {
            for &(cloud, size) in self.clouds {
                let inside = Paint { cell: Cell::Mass, color: self.leaves.color };
                let middle = cloud + Vec3::Y * size.y * 0.1;
                let sides = if detail == Detail::Some { 4 } else { 8 };
                plant.ball(middle, size * 0.5, sides, inside, [0.55, 0.9]);
            }
        }
        let seed = rng.u64(..);
        let area = |half: Vec3| 4.0 * half.x.max(half.z) * half.y.max(half.x * 0.5) * 3.0;
        let count = |size: Vec3, share: f32| (area(size) * self.thick * share).round() as usize;
        let mut twigs = |(place, larger): (usize, f32), numbers: std::ops::Range<usize>| {
            let cloud = self.clouds[place];
            let start = Vec2::new(0.37, 0.61) * place as f32;
            for number in numbers {
                // A twig is the same one, however many others there are.
                let own = (place * 4096 + number) as u64;
                let mut rng = Rng::with_seed(seed ^ own.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                self.twig(plant, cloud, (middle, half), larger, (number, start), &mut rng);
            }
        };
        for (place, &(_, size)) in self.clouds.iter().enumerate() {
            twigs((place, larger), 0..count(size, outline).max(2));
        }
        for (place, &(_, size)) in self.clouds.iter().enumerate() {
            twigs((place, INSIDE), count(size, outline).max(2)..count(size, all));
        }
    }

    fn twig(
        &self,
        plant: &mut Plant,
        (cloud, size): Cloud,
        (middle, half): (Vec3, Vec3),
        larger: f32,
        (number, start): (usize, Vec2),
        rng: &mut Rng,
    ) {
        let way = (spread(number, start) + any_way(rng) * 0.16).normalize_or(Vec3::Y);
        let long = self.twig * larger * (0.8 + 0.4 * rng.f32());
        // Its tip ends at the surface of the cloud, or a little outside.
        // Some stand out, so that no part of the crown is a ball.
        let stands_out = if number % 8 == 3 { 0.16 } else { 0.0 };
        let end = cloud + way * size * (0.86 + 0.24 * rng.f32() + stands_out);
        let grows = (way + Vec3::Y * 0.35 + any_way(rng) * 0.45).normalize_or(Vec3::Y);
        let grows = grows.lerp(Vec3::NEG_Y, self.hangs * (0.5 + 0.5 * rng.f32()));
        let grows = grows.normalize_or(Vec3::NEG_Y);
        let foot = end - grows * long * (1.0 - 0.38 / larger);
        // A leaf that hangs far out would go through the wall beside the tree.
        let out = (foot + grows * long).xz();
        let inwards = (out.length() - self.reaches() - LEAVES_REACH * long).max(0.0);
        let foot = foot - (out.normalize_or_zero() * inwards).extend(0.0).xzy();
        let tip = foot + grows * long;
        // It shows its flat side to someone outside, more or less.
        let facing = (way + any_way(rng) * 0.7).normalize_or(Vec3::X);
        let aside = grows.cross(facing).normalize_or(grows.any_orthonormal_vector());
        // The light falls on the crown as on one large round thing.
        let outwards = |at: Vec3| {
            let whole = ((at - middle) / half).normalize_or(Vec3::Y);
            let own = ((at - cloud) / size).normalize_or(Vec3::Y);
            whole * 0.55 + own * 0.6 + Vec3::Y * 0.35
        };
        // Below and inside, little light arrives.
        let shade = |at: Vec3| {
            let up = ((at.y - middle.y) / half.y).clamp(-1.0, 1.0) * 0.5 + 0.5;
            let out = ((at - cloud) / size).length().min(1.1);
            (0.52 + 0.36 * up) * (0.6 + 0.5 * out)
        };
        let own = 0.88 + 0.24 * rng.f32();
        let yellow = Vec3::new(1.0 + 0.16 * rng.f32() * rng.f32(), 1.0, 1.0);
        let has_flowers = |share: f32| (number as f32 * 0.618).fract() < share && way.y > 0.05;
        // Flowers are thin: the light shines through them.
        let (paint, glows) = match self.flowers {
            Some((flowers, share)) if has_flowers(share) => (flowers, 0.75),
            _ => (self.leaves, 0.0),
        };
        let paint = Paint { color: paint.color * own * yellow, ..paint };
        let normals = [foot, tip].map(|at| outwards(at) + Vec3::Y * glows);
        let shades = [shade(foot), shade(tip) * 1.12].map(|it| it + (1.1 - it) * glows);
        plant.twig((foot, tip), aside, normals, paint, shades, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_gap_between_the_twigs_is_much_larger_than_the_others() {
        let mut rng = Rng::with_seed(3);
        let ways: Vec<Vec3> = std::iter::repeat_with(|| any_way(&mut rng))
            .filter(|it| it.y > -0.6)
            .take(800)
            .collect();
        for count in [12_usize, 40, 150] {
            for start in [Vec2::ZERO, Vec2::new(0.37, 0.61)] {
                let twigs: Vec<Vec3> = (0..count).map(|it| spread(it, start)).collect();
                let nearest =
                    |way: &Vec3| twigs.iter().map(|it| it.distance(*way)).fold(f32::MAX, f32::min);
                let gap = ways.iter().map(nearest).fold(0.0, f32::max);
                // Each twig has its share of the cloud, and this is how far that reaches.
                let share = (4.0 / count as f32).sqrt();
                assert!(gap < 2.0 * share, "{gap} of {share} for {count}");
            }
        }
    }
}
