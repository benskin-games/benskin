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
    /// Up to here, the trees throw a shadow.
    pub(super) shadows: f32,
    /// How the plants further away share their meshes. The ones behind the camera cost nothing.
    pub(super) cut: Cut,
    /// How far ahead of the camera they grow.
    pub(super) lead: Lead,
    /// The triangles that the camera may see at once, with those of the shadows. Where more grows,
    /// everything ends closer.
    pub(super) most: usize,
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
            cut: Cut::Squares(8.0),
            lead: Lead::SHORT,
            most: 15_500,
        },
        Level::Light => Reach {
            trees: &[(11.0, SOME), (31.0, FAR), (67.0, AFAR), (157.0, FLAT)],
            bushes: &[(14.0, FAR), (45.0, AFAR)],
            grass: &[(10.0, (2, 3)), (20.0, (2, 1)), (55.0, (4, 1))],
            shadows: 0.0,
            cut: Cut::Squares(8.0),
            lead: Lead::SHORT,
            most: 20_000,
        },
        Level::Medium => Reach {
            trees: &[(8.0, GOOD), (20.0, SOME), (42.0, FAR), (75.0, AFAR), (250.0, FLAT)],
            bushes: &[(5.0, GOOD), (13.0, SOME), (26.0, FAR), (62.0, AFAR)],
            grass: &[(5.0, (1, 5)), (13.0, (1, 3)), (36.0, (2, 1)), (76.0, (4, 1))],
            shadows: 32.0,
            cut: Cut::Slices(6),
            lead: Lead::SHORT,
            most: 60_000,
        },
        Level::Strong => Reach {
            trees: &[(20.0, GOOD), (55.0, SOME), (130.0, FAR), (180.0, AFAR), (400.0, FLAT)],
            bushes: &[(18.0, GOOD), (45.0, SOME), (90.0, FAR), (180.0, AFAR)],
            grass: &[(12.0, (1, 6)), (32.0, (1, 3)), (80.0, (2, 1)), (180.0, (4, 1))],
            shadows: 70.0,
            cut: Cut::Slices(6),
            lead: Lead::MIDDLE,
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
            shadows: 165.0,
            cut: Cut::Slices(8),
            lead: Lead::LONG,
            most: 1_100_000,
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

/// The copy of a tree that throws its shadow: the one that shows at this distance, but not the ones
/// with the most leaves, because each step of the shadows draws it again. In the picture itself it
/// shows only between its own distances.
pub(super) fn shadow_copy(
    steps: &'static [(f32, Seen)],
    away: f32,
    share: f32,
) -> Option<(Span, Seen)> {
    let starts = std::iter::once(0.0).chain(steps.iter().map(|it| it.0));
    let mut plain = starts.zip(steps).skip_while(|(_, step)| [BEST, GOOD].contains(&step.1));
    let (from, &(until, seen)) = plain.find(|(_, step)| away < step.0 * share)?;
    Some((Span::new(from * share, until * share), seen))
}

/// From here on, nothing of these steps shows, wherever the camera goes before the next plants come.
pub(super) fn end<T>(steps: &[(f32, T)], (share, lead): (f32, Lead)) -> f32 {
    steps.last().map_or(0.0, |it| Span::new(0.0, it.0 * share).end() + lead.margin)
}
