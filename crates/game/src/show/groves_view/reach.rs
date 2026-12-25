//! How far the groves reach on each level, and what they may cost.

use benskin_sim::quality::Level;

use super::middle::Lead;
use crate::flora::{Detail, Seen, Span};

/// What a level can pay for.
#[derive(Debug, Clone)]
pub(super) struct Reach {
    /// How far from the camera the trees have this much detail, in metres, from near to far.
    pub(super) trees: &'static [(f32, Seen)],
    /// The same for the bushes below them.
    pub(super) bushes: &'static [(f32, Seen)],
    /// The same for the high grass between the houses.
    pub(super) grass: &'static [Blades],
    /// Up to here, the plants throw a shadow.
    pub(super) shadows: f32,
    /// How many meshes share the plants further away. The ones behind the camera cost nothing.
    pub(super) parts: u8,
    /// How far ahead of the camera they grow.
    pub(super) lead: Lead,
    /// The triangles that the camera may see at once. Where more grows, everything ends closer.
    pub(super) most: usize,
}

/// How far from the camera the high grass is this thick, in metres, how many places of the net lie
/// from one tuft to the next, and how many flat pictures each tuft has.
pub(super) type Blades = (f32, (i32, u8));

const BEST: Seen = Some(Detail::Best);
const GOOD: Seen = Some(Detail::Good);
pub(super) const SOME: Seen = Some(Detail::Some);
const FAR: Seen = Some(Detail::Far);

pub(super) fn reach(level: Level) -> Reach {
    match level {
        Level::Least => Reach {
            trees: &[(9.0, SOME), (28.0, FAR), (140.0, None)],
            bushes: &[(9.0, FAR), (38.0, None)],
            grass: &[(16.0, (2, 1)), (42.0, (4, 1))],
            shadows: 0.0,
            parts: 1,
            lead: Lead::SHORT,
            most: 19_000,
        },
        Level::Light => Reach {
            trees: &[(10.0, SOME), (32.0, FAR), (165.0, None)],
            bushes: &[(11.0, FAR), (42.0, None)],
            grass: &[(18.0, (2, 1)), (52.0, (4, 1))],
            shadows: 0.0,
            parts: 1,
            lead: Lead::SHORT,
            most: 24_000,
        },
        Level::Medium => Reach {
            trees: &[(9.0, GOOD), (28.0, SOME), (70.0, FAR), (300.0, None)],
            bushes: &[(8.0, GOOD), (20.0, SOME), (40.0, FAR), (85.0, None)],
            grass: &[(20.0, (1, 2)), (46.0, (2, 1)), (105.0, (4, 1))],
            shadows: 40.0,
            parts: 6,
            lead: Lead::SHORT,
            most: 120_000,
        },
        Level::Strong => Reach {
            trees: &[(18.0, GOOD), (50.0, SOME), (120.0, FAR), (420.0, None)],
            bushes: &[(15.0, GOOD), (40.0, SOME), (85.0, FAR), (170.0, None)],
            grass: &[(32.0, (1, 2)), (75.0, (2, 1)), (170.0, (4, 1))],
            shadows: 70.0,
            parts: 6,
            lead: Lead::MIDDLE,
            most: 330_000,
        },
        Level::Full => Reach {
            trees: &[(11.0, BEST), (33.0, GOOD), (85.0, SOME), (200.0, FAR), (750.0, None)],
            bushes: &[(9.0, BEST), (25.0, GOOD), (65.0, SOME), (130.0, FAR), (265.0, None)],
            grass: &[(42.0, (1, 2)), (95.0, (2, 1)), (265.0, (4, 1))],
            shadows: 165.0,
            parts: 8,
            lead: Lead::LONG,
            most: 850_000,
        },
    }
}

/// The copies of a plant at this distance that the camera may see before the next plants come, each
/// with the distances between which it shows. All distances are `share` times as long as usual.
pub(super) fn copies<T: Copy>(
    steps: &'static [(f32, T)],
    away: f32,
    (share, lead): (f32, Lead),
) -> impl Iterator<Item = (Span, T)> {
    let starts = std::iter::once(0.0).chain(steps.iter().map(|it| it.0));
    let spans = starts.zip(steps);
    let spans =
        spans.map(move |(from, &(until, what))| (Span::new(from * share, until * share), what));
    spans.filter(move |(span, _)| span.may_show(away, lead.margin))
}

/// From here on, nothing of these steps shows, wherever the camera goes before the next plants come.
pub(super) fn end<T>(steps: &[(f32, T)], (share, lead): (f32, Lead)) -> f32 {
    steps.last().map_or(0.0, |it| Span::new(0.0, it.0 * share).end() + lead.margin)
}
