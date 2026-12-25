//! How far the groves reach on each level, and what they may cost.

use benskin_sim::quality::Level;

use crate::flora::{Detail, Seen};

/// What a level can pay for.
#[derive(Debug, Clone)]
pub(super) struct Reach {
    /// How far from the camera the trees have this much detail, in metres, from near to far.
    pub(super) trees: &'static [(f32, Seen)],
    /// The same for the bushes below them.
    pub(super) bushes: &'static [(f32, Seen)],
    /// The same for the high grass between the houses.
    pub(super) grass: &'static [Blades],
    /// Up to here, the trees throw a shadow.
    pub(super) shadows: f32,
    /// How many meshes share the plants further away. The ones behind the camera cost nothing.
    pub(super) parts: u8,
    /// The triangles that the camera may see at once, with those of the shadows. Where more grows, everything ends closer.
    pub(super) most: usize,
}

/// How far from the camera the high grass is this thick, in metres, how many places of the net lie
/// from one tuft to the next, and how many flat pictures each tuft has.
pub(super) type Blades = (f32, i32, u8);

const BEST: Seen = Seen::Near(Detail::Best);
const GOOD: Seen = Seen::Near(Detail::Good);
pub(super) const SOME: Seen = Seen::Near(Detail::Some);
const FAR: Seen = Seen::Near(Detail::Far);
const AFAR: Seen = Seen::Afar;
const FLAT: Seen = Seen::Flat;

pub(super) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach {
            trees: &[(12.0, SOME), (32.0, FAR), (70.0, AFAR), (150.0, FLAT)],
            bushes: &[(12.0, FAR), (40.0, AFAR)],
            grass: &[(18.0, 2, 1), (45.0, 4, 1)],
            shadows: 0.0,
            parts: 1,
            most: 14_000,
        },
        Level::Light => Reach {
            trees: &[(13.0, SOME), (35.0, FAR), (75.0, AFAR), (175.0, FLAT)],
            bushes: &[(14.0, FAR), (45.0, AFAR)],
            grass: &[(20.0, 2, 1), (55.0, 4, 1)],
            shadows: 0.0,
            parts: 1,
            most: 18_000,
        },
        Level::Medium => Reach {
            trees: &[(9.0, GOOD), (24.0, SOME), (55.0, FAR), (90.0, AFAR), (280.0, FLAT)],
            bushes: &[(8.0, GOOD), (18.0, SOME), (32.0, FAR), (70.0, AFAR)],
            grass: &[(16.0, 1, 2), (40.0, 2, 1), (85.0, 4, 1)],
            shadows: 28.0,
            parts: 6,
            most: 46_000,
        },
        Level::Strong => Reach {
            trees: &[(20.0, GOOD), (55.0, SOME), (130.0, FAR), (180.0, AFAR), (450.0, FLAT)],
            bushes: &[(18.0, GOOD), (45.0, SOME), (90.0, FAR), (180.0, AFAR)],
            grass: &[(35.0, 1, 2), (80.0, 2, 1), (180.0, 4, 1)],
            shadows: 70.0,
            parts: 6,
            most: 330_000,
        },
        Level::Full => Reach {
            trees: &[
                (12.0, BEST),
                (36.0, GOOD),
                (90.0, SOME),
                (220.0, FAR),
                (300.0, AFAR),
                (800.0, FLAT),
            ],
            bushes: &[(10.0, BEST), (28.0, GOOD), (70.0, SOME), (140.0, FAR), (280.0, AFAR)],
            grass: &[(45.0, 1, 2), (100.0, 2, 1), (280.0, 4, 1)],
            shadows: 160.0,
            parts: 8,
            most: 1_000_000,
        },
    }
}

/// How much of a plant shows at this distance, if anything does.
pub(super) fn seen_at(steps: &[(f32, Seen)], distance: f32) -> Option<Seen> {
    steps.iter().find(|(until, _)| distance < *until).map(|it| it.1)
}

pub(super) fn end(steps: &[(f32, Seen)]) -> f32 {
    steps.last().map_or(0.0, |it| it.0)
}
