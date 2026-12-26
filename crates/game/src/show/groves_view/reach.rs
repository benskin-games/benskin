//! How far the groves reach on each level, and what they may cost.

use benskin_sim::quality::Level;

use super::{cut::Cut, middle::Lead};
use crate::flora::{Detail, Seen, Span};

/// Where too much grows, every distance is this many times as long as before, until it fits. It never
/// falls below the least one. The step is so small that nobody sees it.
pub(super) const CLOSER: f32 = 0.98;
/// With this share of its triangles or less, a level has room for longer distances again.
pub(super) const ROOM: f32 = 0.93;
pub(super) const CLOSEST: f32 = 0.5;

/// What a level can pay for.
#[derive(Debug, Clone)]
pub(super) struct Reach {
    /// How far from the camera the trees have this much detail, in metres, from near to far.
    pub(super) trees: &'static [(f32, Seen)],
    /// The same for the bushes below them.
    pub(super) bushes: &'static [(f32, Seen)],
    /// The same for the high grass between the houses.
    pub(super) grass: &'static [Blades],
    /// Up to here from the camera, the trees throw a shadow.
    pub(super) shadows: f32,
    /// The rings around the camera, from the nearest to the furthest. What a single one holds comes
    /// again all together.
    pub(super) rings: &'static [Ring],
    /// The triangles that the camera may see at once, with those of the shadows. Where more grows,
    /// everything ends closer.
    pub(super) most: usize,
}

/// The steps of detail that grow together.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ring {
    /// It holds the steps that end after the first distance and not after the second one, in metres.
    pub(super) steps: (f32, f32),
    /// How far ahead of the camera they grow.
    pub(super) lead: Lead,
    /// How many meshes share the plants with a shadow, and those without one. The ones behind the
    /// camera cost nothing. One mesh goes to the graphics chip in each frame, so a large one makes
    /// that frame late.
    pub(super) casters: u8,
    pub(super) cut: Cut,
}

impl Ring {
    /// One mesh: another one costs a phone more than the plants behind the camera do.
    const WHOLE: &[Self] =
        &[Self { steps: (0.0, f32::MAX), lead: Lead::SHORT, casters: 0, cut: Cut::Slices(1) }];
    const MEDIUM: &[Self] =
        &[Self { steps: (0.0, f32::MAX), lead: Lead::SHORT, casters: 1, cut: Cut::Squares(12.0) }];

    fn holds(&self, until: f32) -> bool {
        until > self.steps.0 && until <= self.steps.1
    }
}

/// How far from the camera the high grass is this thick, in metres, how many places of the net lie
/// from one tuft to the next, and how many pictures each tuft has. A single one is flat.
pub(super) type Blades = (f32, (i32, u8));

const BEST: Seen = Seen::Near(Detail::Best);
const GOOD: Seen = Seen::Near(Detail::Good);
pub(super) const SOME: Seen = Seen::Near(Detail::Some);
const FAR: Seen = Seen::Near(Detail::Far);
const AFAR: Seen = Seen::Afar;
const FLAT: Seen = Seen::Flat;

pub(super) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach {
            trees: &[(10.0, SOME), (28.0, FAR), (62.0, AFAR), (135.0, FLAT)],
            bushes: &[(12.0, FAR), (40.0, AFAR)],
            grass: &[(9.0, (2, 3)), (18.0, (2, 1)), (45.0, (4, 1))],
            shadows: 0.0,
            rings: Ring::WHOLE,
            most: 15_500,
        },
        Level::Light => Reach {
            trees: &[(11.0, SOME), (31.0, FAR), (67.0, AFAR), (157.0, FLAT)],
            bushes: &[(14.0, FAR), (45.0, AFAR)],
            grass: &[(10.0, (2, 3)), (20.0, (2, 1)), (55.0, (4, 1))],
            shadows: 0.0,
            rings: Ring::WHOLE,
            most: 20_000,
        },
        Level::Medium => Reach {
            trees: &[(8.0, GOOD), (20.0, SOME), (42.0, FAR), (75.0, AFAR), (250.0, FLAT)],
            bushes: &[(5.0, GOOD), (13.0, SOME), (26.0, FAR), (62.0, AFAR)],
            grass: &[(5.0, (1, 5)), (13.0, (1, 3)), (36.0, (2, 1)), (76.0, (4, 1))],
            shadows: 25.0,
            rings: Ring::MEDIUM,
            most: 74_000,
        },
        Level::Strong => Reach {
            trees: &[(20.0, GOOD), (55.0, SOME), (130.0, FAR), (180.0, AFAR), (400.0, FLAT)],
            bushes: &[(18.0, GOOD), (45.0, SOME), (90.0, FAR), (180.0, AFAR)],
            grass: &[(12.0, (1, 6)), (32.0, (1, 3)), (80.0, (2, 1)), (180.0, (4, 1))],
            shadows: 61.0,
            rings: &[
                Ring { steps: (0.0, 50.0), lead: Lead::MIDDLE, casters: 0, cut: Cut::Slices(8) },
                Ring {
                    steps: (50.0, f32::MAX),
                    lead: Lead::WIDE,
                    casters: 3,
                    cut: Cut::Slices(12),
                },
            ],
            most: 360_000,
        },
        Level::Full => Reach {
            trees: &[
                (12.0, BEST),
                (36.0, GOOD),
                (90.0, SOME),
                (220.0, FAR),
                (300.0, AFAR),
                (720.0, FLAT),
            ],
            bushes: &[(10.0, BEST), (28.0, GOOD), (70.0, SOME), (140.0, FAR), (280.0, AFAR)],
            grass: &[(15.0, (1, 7)), (42.0, (1, 3)), (100.0, (2, 1)), (280.0, (4, 1))],
            shadows: 153.0,
            rings: &[
                Ring { steps: (0.0, 50.0), lead: Lead::LONG, casters: 0, cut: Cut::Slices(20) },
                Ring { steps: (50.0, 150.0), lead: Lead::WIDE, casters: 4, cut: Cut::Slices(12) },
                Ring {
                    steps: (150.0, f32::MAX),
                    lead: Lead::WIDEST,
                    casters: 4,
                    cut: Cut::Slices(16),
                },
            ],
            most: 1_250_000,
        },
    }
}

/// The steps of a ring, each with the distance where it starts, where it ends, and what shows. All
/// distances are `share` times as long as usual.
fn steps_of<T: Copy>(
    steps: &'static [(f32, T)],
    (share, ring): (f32, &'static Ring),
) -> impl Iterator<Item = (f32, f32, T)> {
    let starts = std::iter::once(0.0).chain(steps.iter().map(|it| it.0));
    let steps = starts.zip(steps).filter(|(_, step)| ring.holds(step.0));
    steps.map(move |(from, &(until, what))| (from * share, until * share, what))
}

/// The copies of a plant at this distance in a ring that the camera may see before the next plants
/// come, each with the distances between which it shows.
pub(super) fn copies<T: Copy>(
    steps: &'static [(f32, T)],
    away: f32,
    scale: (f32, &'static Ring),
) -> impl Iterator<Item = (Span, T)> {
    let spans = steps_of(steps, scale).map(|(from, until, what)| (Span::new(from, until), what));
    spans.filter(move |(span, _)| span.may_show(away, scale.1.lead.margin))
}

/// The copy of a tree that throws its shadow, if this ring has it: the one that shows at this
/// distance, but not the ones with the most leaves, because each step of the shadows draws it again.
/// In the picture itself it shows only between its own distances.
///
/// Two rings have different middles. Where they meet, both may throw it, but never none of them.
pub(super) fn shadow_copy(
    steps: &'static [(f32, Seen)],
    away: f32,
    (share, ring): (f32, &'static Ring),
) -> Option<(Span, Seen)> {
    let is_plain = |seen: Seen| ![BEST, GOOD].contains(&seen);
    let first = steps.iter().find(|it| is_plain(it.1))?.0 * share;
    let mut plain = steps_of(steps, (share, ring)).filter(|it| is_plain(it.2)).peekable();
    let (from, until, _) = *plain.peek()?;
    if until > first && away < from - ring.lead.margin {
        return None;
    }
    let mut last = None;
    for (from, until, seen) in plain {
        last = Some((until, (Span::new(from, until), seen)));
        if away < until {
            break;
        }
    }
    last.filter(|(until, _)| away < until + ring.lead.margin).map(|it| it.1)
}

/// From here on, nothing of these steps shows, wherever the camera goes before the next plants come.
pub(super) fn end<T: Copy>(steps: &'static [(f32, T)], scale: (f32, &'static Ring)) -> f32 {
    let last = steps_of(steps, scale).last();
    last.map_or(0.0, |(_, until, _)| Span::new(0.0, until).end() + scale.1.lead.margin)
}
