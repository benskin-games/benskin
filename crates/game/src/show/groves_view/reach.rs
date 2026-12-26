//! How far the groves reach on each level, and what they may cost.

use benskin_sim::quality::Level;

use super::{cut::Cut, grown::Kind, middle::Lead};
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
    /// The copies of the trees that throw a shadow, and up to where. They have few leaves, because each
    /// step of the shadows draws them again. No share makes these distances shorter.
    pub(super) casts: &'static [(f32, Seen)],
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
    /// How many slices share the pictures of whole plants, which have a material of their own.
    pub(super) portraits: u8,
}

impl Ring {
    /// Nine squares of leaves, as on Medium. A phone leaves out those behind the camera: about 2,400
    /// triangles fewer in a busy street, for two more draw calls.
    const LIGHT: &[Self] = &[Self {
        steps: (0.0, f32::MAX),
        lead: Lead::SHORT,
        casters: 0,
        cut: Cut::Squares(8.0),
        portraits: 1,
    }];
    const MEDIUM: &[Self] = &[Self {
        steps: (0.0, f32::MAX),
        lead: Lead::SHORT,
        casters: 1,
        cut: Cut::Squares(12.0),
        portraits: 1,
    }];

    /// The first mesh with pictures of whole plants: they come after all others.
    pub(super) fn portraits_from(&self) -> usize {
        usize::from(self.casters) + self.cut.count()
    }

    /// How many meshes it has.
    pub(super) fn parts(&self) -> usize {
        self.portraits_from() + usize::from(self.portraits)
    }

    pub(super) fn kind_of(&self, part: usize) -> Kind {
        if part < usize::from(self.casters) {
            Kind::Casters
        } else if part < self.portraits_from() {
            Kind::Leaves
        } else {
            Kind::Portraits
        }
    }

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
const PORTRAIT: Seen = Seen::Portrait;

pub(super) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach {
            trees: &[(16.0, SOME), (135.0, PORTRAIT)],
            bushes: &[(10.0, SOME), (45.0, PORTRAIT)],
            grass: &[(9.0, (2, 3)), (18.0, (2, 1)), (45.0, (4, 1))],
            casts: &[],
            rings: Ring::LIGHT,
            most: 15_500,
        },
        Level::Light => Reach {
            trees: &[(20.0, SOME), (157.0, PORTRAIT)],
            bushes: &[(14.0, SOME), (55.0, PORTRAIT)],
            grass: &[(10.0, (2, 3)), (20.0, (2, 1)), (55.0, (4, 1))],
            casts: &[],
            rings: Ring::LIGHT,
            most: 22_500,
        },
        Level::Medium => Reach {
            trees: &[(10.0, GOOD), (26.0, SOME), (250.0, PORTRAIT)],
            bushes: &[(7.0, GOOD), (18.0, SOME), (70.0, PORTRAIT)],
            grass: &[(5.0, (1, 5)), (13.0, (1, 3)), (36.0, (2, 1)), (76.0, (4, 1))],
            casts: &[(25.0, FAR)],
            rings: Ring::MEDIUM,
            most: 74_000,
        },
        Level::Strong => Reach {
            trees: &[(16.0, GOOD), (44.0, SOME), (400.0, PORTRAIT)],
            bushes: &[(11.0, GOOD), (26.0, SOME), (180.0, PORTRAIT)],
            grass: &[(12.0, (1, 6)), (32.0, (1, 3)), (80.0, (2, 1)), (180.0, (4, 1))],
            casts: &[(15.0, SOME), (61.0, FAR)],
            rings: &[
                Ring {
                    steps: (0.0, 50.0),
                    lead: Lead::MIDDLE,
                    casters: 2,
                    cut: Cut::Slices(8),
                    portraits: 0,
                },
                Ring {
                    steps: (50.0, f32::MAX),
                    lead: Lead::WIDE,
                    casters: 3,
                    cut: Cut::Slices(12),
                    portraits: 6,
                },
            ],
            most: 360_000,
        },
        Level::Full => Reach {
            trees: &[(12.0, BEST), (33.0, GOOD), (78.0, SOME), (720.0, PORTRAIT)],
            bushes: &[(7.0, BEST), (21.0, GOOD), (47.0, SOME), (280.0, PORTRAIT)],
            grass: &[(15.0, (1, 7)), (42.0, (1, 3)), (100.0, (2, 1)), (280.0, (4, 1))],
            casts: &[(28.0, SOME), (153.0, FAR)],
            rings: &[
                Ring {
                    steps: (0.0, 50.0),
                    lead: Lead::LONG,
                    casters: 2,
                    cut: Cut::Slices(20),
                    portraits: 0,
                },
                Ring {
                    steps: (50.0, 150.0),
                    lead: Lead::WIDE,
                    casters: 4,
                    cut: Cut::Slices(12),
                    portraits: 0,
                },
                Ring {
                    steps: (150.0, f32::MAX),
                    lead: Lead::WIDEST,
                    casters: 4,
                    cut: Cut::Slices(16),
                    portraits: 8,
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

/// From here on, nothing of these steps shows, wherever the camera goes before the next plants come.
pub(super) fn end<T: Copy>(steps: &'static [(f32, T)], scale: (f32, &'static Ring)) -> f32 {
    let last = steps_of(steps, scale).last();
    last.map_or(0.0, |(_, until, _)| Span::new(0.0, until).end() + scale.1.lead.margin)
}
