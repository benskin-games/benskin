//! Who is out at which hour.

use fastrand::Rng;

/// The hours between which children are out without anyone asking where they are.
const CHILDREN: (f32, f32) = (6.5, 19.0);
/// The hours of the way to school and back.
const SCHOOL: [(f32, f32); 3] = [(6.5, 8.0), (12.0, 13.5), (15.0, 17.5)];
/// The share of the companies who are pupils while they are on their way: in front of a school, and
/// anywhere else.
const PUPILS: (f32, f32) = (0.85, 0.22);
/// The share of the people who stay outside when it rains.
const IN_THE_RAIN: f32 = 0.4;
/// The share of the people of a day, at each of these hours. In between, it goes from one to the next.
const DAY: [(f32, f32); 9] = [
    (5.0, 0.3),
    (7.0, 0.95),
    (10.0, 0.8),
    (12.5, 1.0),
    (15.0, 0.8),
    (17.5, 1.0),
    (19.5, 0.65),
    (21.0, 0.35),
    (22.0, 0.15),
];
/// Where shops and bars are open late, this share stays at least.
const LATE: f32 = 0.45;

/// Out of this many women, the last one expects a child.
const EXPECTS: u8 = 6;

/// Someone who walks through the town.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Walker {
    /// A woman.
    Woman,
    /// A man.
    Man,
    /// An old woman or an old man.
    Elder,
    /// A woman with her baby on her back and a bag.
    Mother,
    /// Someone who carries what they sell.
    Seller,
    /// Someone in a school uniform.
    Pupil,
    /// A child.
    Child,
    /// A woman who picks tea.
    Picker,
}

impl Walker {
    /// Everyone.
    pub const ALL: [Self; 8] = [
        Self::Woman,
        Self::Man,
        Self::Elder,
        Self::Mother,
        Self::Seller,
        Self::Pupil,
        Self::Child,
        Self::Picker,
    ];

    /// How fast they walk, in metres per second.
    #[must_use]
    pub fn pace(self) -> f32 {
        match self {
            Self::Woman => 1.3,
            Self::Man => 1.4,
            Self::Elder => 1.05,
            Self::Mother => 1.25,
            Self::Seller => 1.2,
            Self::Pupil => 1.35,
            Self::Child => 1.1,
            // The rows are narrow, and her eyes are on the leaves.
            Self::Picker => 0.8,
        }
    }

    /// Whether they are a child or a pupil.
    #[must_use]
    pub fn is_young(self) -> bool {
        matches!(self, Self::Pupil | Self::Child)
    }

    /// Whether a fast bike can knock over the one with this number. No child, no mother with her baby,
    /// and no woman who expects one.
    #[must_use]
    pub fn can_fall(self, number: u8) -> bool {
        let expects = self == Self::Woman && number % EXPECTS == EXPECTS - 1;
        !(self.is_young() || self == Self::Mother || expects)
    }
}

fn is_in(hour: f32, (from, to): (f32, f32)) -> bool {
    (from..to).contains(&hour)
}

/// Whether pupils are on their way to school or back.
pub(super) fn is_school_way(hour: f32) -> bool {
    SCHOOL.into_iter().any(|hours| is_in(hour, hours))
}

/// The share of the people of a street who are outside at this hour, from 0 to 1. `is_late` is for a
/// street whose shops and bars stay open.
#[must_use]
pub fn share_outside(hour: f32, rains: bool, is_late: bool) -> f32 {
    let next = DAY.partition_point(|it| it.0 <= hour).clamp(1, DAY.len() - 1);
    let ((from, before), (to, after)) = (DAY[next - 1], DAY[next]);
    let share = ((hour - from) / (to - from)).clamp(0.0, 1.0);
    let share = before + (after - before) * share;
    let share = if is_late { share.max(LATE) } else { share };
    if rains { share * IN_THE_RAIN } else { share }
}

/// Who goes out together at this hour, or meets in front of a school.
pub(super) fn together(dice: &mut Rng, hour: f32, by_a_school: bool) -> Vec<Walker> {
    use Walker::{Child, Elder, Man, Mother, Pupil, Seller, Woman};
    let (at_school, elsewhere) = PUPILS;
    if is_school_way(hour) && dice.f32() < if by_a_school { at_school } else { elsewhere } {
        let least = if by_a_school { 2 } else { 1 };
        return vec![Pupil; dice.usize(least..=3)];
    }
    let is_day = is_in(hour, CHILDREN);
    let adult = |dice: &mut Rng| match dice.u8(0..10) {
        0..5 => Woman,
        5..9 => Man,
        _ => Elder,
    };
    match dice.f32() {
        ..0.12 if is_day => vec![Mother, Child],
        ..0.18 if is_day => vec![Child; 2],
        ..0.26 => vec![Seller],
        ..0.34 => vec![Mother],
        ..0.62 => vec![adult(dice), adult(dice)],
        ..0.72 => vec![adult(dice), adult(dice), adult(dice)],
        _ => vec![adult(dice)],
    }
}

/// Who sits together at a table of a bar: one or two adults.
pub(super) fn guests(dice: &mut Rng) -> Vec<Walker> {
    use Walker::{Elder, Man, Woman};
    let count = if dice.f32() < 0.35 { 1 } else { 2 };
    (0..count).map(|_| [Man, Man, Man, Woman, Woman, Elder][dice.usize(..6)]).collect()
}
