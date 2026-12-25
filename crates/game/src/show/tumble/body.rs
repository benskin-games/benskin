//! A body without strength: fifteen points, held together by the length of the bones. It falls,
//! rolls and comes to rest. The engine is not needed here.

use bevy::math::{Mat3, Quat, Vec3};

/// How many points a body has.
pub(crate) const POINTS: usize = 15;

/// The bone that starts at each point.
pub(super) const NAMES: [&str; POINTS] = [
    "mixamorig:Hips",
    "mixamorig:Neck",
    "mixamorig:HeadTop_End",
    "mixamorig:LeftArm",
    "mixamorig:LeftForeArm",
    "mixamorig:LeftHand",
    "mixamorig:RightArm",
    "mixamorig:RightForeArm",
    "mixamorig:RightHand",
    "mixamorig:LeftUpLeg",
    "mixamorig:LeftLeg",
    "mixamorig:LeftFoot",
    "mixamorig:RightUpLeg",
    "mixamorig:RightLeg",
    "mixamorig:RightFoot",
];

pub(super) const HIPS: usize = 0;
pub(super) const NECK: usize = 1;
const LEFT_ARM: usize = 3;
const RIGHT_ARM: usize = 6;

/// The bones that turn by themselves: where each one starts and ends. The body turns as one.
pub(super) const LIMBS: [(usize, usize); 9] =
    [(1, 2), (3, 4), (4, 5), (6, 7), (7, 8), (9, 10), (10, 11), (12, 13), (13, 14)];

/// What keeps its length: the limbs, and the frame of the body.
const STICKS: [(usize, usize); 24] = [
    (1, 2),
    (3, 4),
    (4, 5),
    (6, 7),
    (7, 8),
    (9, 10),
    (10, 11),
    (12, 13),
    (13, 14),
    (0, 1),
    (0, 3),
    (0, 6),
    (1, 3),
    (1, 6),
    (3, 6),
    (0, 9),
    (0, 12),
    (9, 12),
    (1, 9),
    (1, 12),
    (3, 9),
    (6, 12),
    (3, 12),
    (6, 9),
];

/// What never comes closer than this share of the way over the bones between them.
///
/// Whoever falls stretches out: nobody lands folded at the hips. One side stretches more than the
/// other, so that arms and legs never lie side by side.
const APART: [(usize, usize, usize, f32); 7] = [
    (0, 1, 2, 0.88),
    (3, 4, 5, 0.86),
    (6, 7, 8, 0.7),
    (9, 10, 11, 0.95),
    (12, 13, 14, 0.8),
    (1, 0, 10, 0.985),
    (1, 0, 13, 0.94),
];
/// How long someone who sat needs to stretch out, in seconds.
const STRETCHES: f32 = 0.4;
/// Knees and feet keep this far apart, in metres.
const LEGS: [(usize, usize, f32); 2] = [(10, 13, 0.16), (11, 14, 0.14)];
/// Knees bend forward (1) and elbows backward (-1): the start, the joint, the end and the way.
const BENDS: [(usize, usize, usize, f32); 4] =
    [(9, 10, 11, 1.0), (12, 13, 14, 1.0), (3, 4, 5, -1.0), (6, 7, 8, -1.0)];

/// What someone on the ground moves, one after the other, and how fast it goes up, in metres per
/// second.
const STIRS: [(usize, f32); 4] = [(2, 1.1), (8, 1.6), (10, 1.3), (5, 1.4)];

/// How thick the body is around each point, in metres.
const THICK: [f32; POINTS] =
    [0.12, 0.1, 0.09, 0.09, 0.05, 0.05, 0.09, 0.05, 0.05, 0.1, 0.07, 0.08, 0.1, 0.07, 0.08];

/// One step, in seconds.
pub(super) const STEP: f32 = 1.0 / 120.0;
/// How often the bones get their length back in one step.
const ROUNDS: usize = 8;
const GRAVITY: f32 = 9.81;
/// Friction of clothes on a road.
const RUBS: f32 = 0.7;
/// Share of that friction on a wall.
const SLIDES: f32 = 0.3;
/// Share of the speed that a point keeps each step in the air.
const KEEPS: f32 = 0.998;
/// The same for a point that touches something: soft bodies roll badly.
const ROLLS: f32 = 0.97;
/// Share of the speed that comes back from the ground, and from a wall or the side of a car.
const BOUNCES: (f32, f32) = (0.15, 0.35);
/// Share of the friction on a shoe that nobody stands on: a body never stays up against a wall.
const SHOES: f32 = 0.15;
/// The feet.
pub(super) const FEET: [usize; 2] = [11, 14];

/// What a point may not enter: how far to push it out, for its place and its thickness.
pub(super) type Pushes<'a> = &'a dyn Fn(Vec3, f32) -> Vec3;

/// The points of a body, and where they were one step ago.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Body {
    now: [Vec3; POINTS],
    before: [Vec3; POINTS],
    sticks: [f32; STICKS.len()],
    /// How far apart the ends were at the start, and are once the body is stretched out.
    apart: [(f32, f32); APART.len()],
    /// Since the start, in seconds.
    seconds: f32,
}

impl Body {
    /// A body with its points here, that goes this fast. The higher a point, the more it gets of
    /// `tips` too: someone pushed at the legs falls over.
    pub(crate) fn new(points: [Vec3; POINTS], velocity: Vec3, tips: Vec3) -> Self {
        let length = |(from, to): (usize, usize)| points[from].distance(points[to]);
        let lowest = points.iter().map(|it| it.y).fold(f32::MAX, f32::min);
        let highest = points.iter().map(|it| it.y).fold(f32::MIN, f32::max);
        let tall = (highest - lowest).max(0.1);
        Self {
            now: points,
            before: points.map(|it| it - (velocity + tips * ((it.y - lowest) / tall)) * STEP),
            sticks: STICKS.map(length),
            apart: APART.map(|(a, b, c, share)| {
                let stretched = share * (length((a, b)) + length((b, c)));
                (length((a, c)).min(stretched), stretched)
            }),
            seconds: 0.0,
        }
    }

    /// Where each point is.
    pub(crate) fn points(&self) -> &[Vec3; POINTS] {
        &self.now
    }

    /// Moves all of it, without a change of speed.
    pub(crate) fn shift(&mut self, way: Vec3) {
        self.now.iter_mut().chain(&mut self.before).for_each(|it| *it += way);
    }

    /// Someone who lies there stirs a little: one end of the body gets a pull. Another `number` pulls
    /// another one.
    pub(crate) fn stirs(&mut self, number: usize) {
        let (point, pull) = STIRS[number % STIRS.len()];
        self.before[point] -= Vec3::Y * pull * STEP;
    }

    /// How the trunk is turned: its `x` goes to the left arm, its `y` to the neck, and its `z`
    /// ahead.
    pub(super) fn trunk(&self) -> Quat {
        trunk(&self.now)
    }

    /// One [`STEP`] later.
    pub(super) fn step(&mut self, pushes: Pushes) {
        self.seconds += STEP;
        for (now, before) in self.now.iter_mut().zip(&mut self.before) {
            let way = (*now - *before) * KEEPS + Vec3::NEG_Y * GRAVITY * STEP * STEP;
            *before = std::mem::replace(now, *now + way);
        }
        for _ in 0..ROUNDS {
            self.hold_together();
        }
        let points = self.now.iter_mut().zip(&mut self.before).zip(THICK);
        for (at, ((now, before), thick)) in points.enumerate() {
            let push = pushes(*now, thick);
            let Some(out) = push.try_normalize() else { continue };
            let way = *now - *before;
            let into = (-way.dot(out)).max(0.0);
            let along = way + out * into;
            // Clothes slide along a wall, and catch on the road.
            let sole = if FEET.contains(&at) { SHOES } else { 1.0 };
            let rubs = (sole * RUBS * out.y.clamp(SLIDES, 1.0) * (into + GRAVITY * STEP * STEP))
                .min(along.length());
            let along = (along - along.normalize_or_zero() * rubs) * ROLLS;
            *now += push;
            let bounces = if out.y > 0.5 { BOUNCES.0 } else { BOUNCES.1 };
            *before = *now - along - out * into * bounces;
        }
    }

    fn hold_together(&mut self) {
        for ((from, to), length) in STICKS.into_iter().zip(self.sticks) {
            self.pull(from, to, |now| now - length);
        }
        let stretched = (self.seconds / STRETCHES).min(1.0);
        for ((from, _, to, _), (sat, lies)) in APART.into_iter().zip(self.apart) {
            let least = sat + (lies - sat) * stretched;
            self.pull(from, to, |now| (now - least).min(0.0));
        }
        for (one, other, least) in LEGS {
            self.pull(one, other, |now| (now - least).min(0.0));
        }
        let ahead = self.trunk() * Vec3::Z;
        for (from, joint, to, way) in BENDS {
            let straight = self.now[from].midpoint(self.now[to]);
            let wrong = -way * ahead.dot(self.now[joint] - straight);
            if wrong > 0.0 {
                let back = ahead * way * wrong * 0.5;
                self.now[joint] += back;
                self.now[from] -= back * 0.5;
                self.now[to] -= back * 0.5;
            }
        }
    }

    /// Brings two points closer by what `too_far` says of their distance.
    fn pull(&mut self, from: usize, to: usize, too_far: impl Fn(f32) -> f32) {
        let way = self.now[to] - self.now[from];
        let length = way.length();
        if length > 1e-5 {
            let half = way * (too_far(length) / length * 0.5);
            self.now[from] += half;
            self.now[to] -= half;
        }
    }
}

/// How a trunk with these points is turned.
pub(super) fn trunk(points: &[Vec3; POINTS]) -> Quat {
    let up = (points[NECK] - points[HIPS]).normalize_or(Vec3::Y);
    let left = points[LEFT_ARM] - points[RIGHT_ARM];
    let left = (left - up * left.dot(up)).normalize_or(up.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(left, up, left.cross(up)))
}

/// Keeps a point above ground of this height.
pub(super) fn off_the_ground(at: Vec3, thick: f32, height: f32) -> Vec3 {
    Vec3::Y * (height + thick - at.y).max(0.0)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The driver, who stands with his arms down.
    pub(crate) const STANDS: [Vec3; POINTS] = [
        Vec3::new(0.0, 0.96, -0.04),
        Vec3::new(0.0, 1.4, -0.05),
        Vec3::new(0.0, 1.73, -0.02),
        Vec3::new(0.2, 1.36, -0.05),
        Vec3::new(0.24, 1.17, -0.08),
        Vec3::new(0.26, 0.95, -0.02),
        Vec3::new(-0.2, 1.36, -0.05),
        Vec3::new(-0.24, 1.17, -0.08),
        Vec3::new(-0.26, 0.95, -0.02),
        Vec3::new(0.1, 0.87, -0.04),
        Vec3::new(0.14, 0.5, 0.04),
        Vec3::new(0.16, 0.13, 0.0),
        Vec3::new(-0.1, 0.87, -0.04),
        Vec3::new(-0.14, 0.5, 0.04),
        Vec3::new(-0.16, 0.13, 0.0),
    ];

    fn flat(at: Vec3, thick: f32) -> Vec3 {
        off_the_ground(at, thick, 0.0)
    }

    fn thrown(speed: f32, seconds: f32) -> Body {
        let mut body = Body::new(STANDS, Vec3::new(0.0, 1.0, speed), Vec3::Z * speed * 0.3);
        for _ in 0..(seconds / STEP) as usize {
            body.step(&flat);
        }
        body
    }

    #[test]
    fn whoever_stands_straight_looks_ahead() {
        assert!((trunk(&STANDS) * Vec3::Z).distance(Vec3::Z) < 0.1);
    }

    #[test]
    fn the_bones_keep_their_length() {
        for seconds in [0.2, 0.6, 1.5] {
            let body = thrown(8.0, seconds);
            for (from, to) in LIMBS {
                let (now, was) =
                    [body.points(), &STANDS].map(|it| it[from].distance(it[to])).into();
                assert!((now - was).abs() < 0.12 * was, "{from}-{to}: {now} after {was}");
            }
        }
    }

    #[test]
    fn nobody_sinks_into_the_ground() {
        for seconds in [0.3, 0.8, 2.0] {
            let lowest = thrown(8.0, seconds).points().iter().map(|it| it.y).fold(9.0, f32::min);
            assert!(lowest > 0.0, "{lowest}");
        }
    }

    #[test]
    fn a_body_lies_down_and_comes_to_rest() {
        let mut body = thrown(6.0, 2.5);
        let before = body.clone();
        assert!(body.points()[2].y < 0.6, "{:?}", body.points());
        body.step(&flat);
        for (now, was) in body.points().iter().zip(before.points()) {
            assert!(now.distance(*was) / STEP < 0.5, "{} m/s", now.distance(*was) / STEP);
        }
    }

    #[test]
    fn whoever_lies_there_for_long_stirs_and_stays_flat() {
        let mut body = thrown(6.0, 1.5);
        let mut stirred = 0.0_f32;
        for step in 0..1_000 {
            if step % 150 == 0 {
                body.stirs(step / 150);
            }
            let before = body.points()[2].y;
            body.step(&flat);
            stirred = stirred.max((body.points()[2].y - before) / STEP);
            let highest = body.points().iter().map(|it| it.y).fold(f32::MIN, f32::max);
            assert!(highest < 0.55, "{highest} m at step {step}: {:?}", body.points());
        }
        assert!(stirred > 0.05, "the head only moves at {stirred} m/s");
    }

    #[test]
    fn who_is_thrown_faster_flies_further() {
        let [slow, fast] = [3.0, 9.0].map(|speed| thrown(speed, 2.0).points()[HIPS].z);
        assert!(0.5 < slow && slow + 1.0 < fast && fast < 12.0, "{slow} m and {fast} m");
    }

    /// Someone who sits: the knees are ahead of the hips.
    fn sitting() -> [Vec3; POINTS] {
        let mut points = STANDS;
        for (thigh, knee, foot) in [(9, 10, 11), (12, 13, 14)] {
            let (upper, lower) =
                (points[thigh].distance(points[knee]), points[knee].distance(points[foot]));
            points[knee] = points[thigh] + Vec3::Z * upper;
            points[foot] = points[knee] + Vec3::NEG_Y * lower;
        }
        points
    }

    #[test]
    fn whoever_sat_on_a_bike_does_not_fall_folded_at_the_hips() {
        let mut body = Body::new(sitting(), Vec3::new(0.0, 2.0, 6.0), Vec3::new(1.0, 0.0, 2.0));
        let folded = |body: &Body, knee: usize| {
            let it = body.points();
            (it[NECK] - it[HIPS]).angle_between(it[knee] - it[HIPS]).to_degrees()
        };
        assert!(folded(&body, 10) < 120.0);
        for step in 0..180 {
            body.step(&flat);
            let widest = folded(&body, 10).max(folded(&body, 13));
            assert!(step < 60 || widest > 140.0, "{widest} degrees at step {step}");
        }
    }

    #[test]
    fn nobody_stays_up_against_the_side_of_a_car() {
        let mut body = Body::new(sitting(), Vec3::new(0.0, 1.5, 6.0), Vec3::new(1.0, 0.0, 2.0));
        let car = |at: Vec3, thick: f32| {
            let side = if at.y < 1.4 { (0.9 - thick - at.z).min(0.0) } else { 0.0 };
            off_the_ground(at, thick, 0.0) + Vec3::Z * side
        };
        (0..180).for_each(|_| body.step(&car));
        assert!(body.points()[NECK].y < 0.8, "{:?}", body.points());
    }
}
