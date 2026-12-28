//! Grows the plants of one ring around a place, on another thread.

use std::sync::Arc;

use benskin_sim::{
    grove::{self, Plant},
    map::Area,
    quality::Level,
    relief::Relief,
};
use bevy::prelude::*;

use super::{
    cut::{Cut, in_view},
    reach::{Blades, CLOSER, CLOSEST, ROOM, Reach, Ring, copies, end, reach},
};
use crate::{
    flora::{Copse, Net, Nursery, Seen, Span, holds},
    ground::Piece,
    measured::measured,
    view::SeenGround,
};

/// Up to here, a tree stands on the ground as the camera sees it. Further away, nobody sees the
/// difference to its exact shape.
const EXACT_GROUND: f32 = 45.0;
/// Side of a square of ground whose trees are asked for together, in metres.
const SQUARE: f32 = 50.0;

/// From one place of the net of high grass to the next, in metres.
const TUFT_EVERY: f32 = 0.7;
/// The highest grass, in metres: a rider sees over it, and a child does not.
const HIGHEST_GRASS: f32 = 1.5;
/// Lower than this share of it, it does not show.
const LOWEST_GRASS: f32 = 0.15;

/// The plants of a ring.
pub(super) struct Grown {
    pub(super) parts: Vec<Part>,
    /// The share of their usual distances, and that of the next ones.
    pub(super) share: f32,
    pub(super) next: f32,
}

/// Some of the plants around the camera, as one mesh.
pub(super) struct Part {
    pub(super) mesh: Mesh,
    pub(super) kind: Kind,
    pub(super) bytes: usize,
}

/// What a mesh holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Trees that throw a shadow.
    Casters,
    Leaves,
    /// Pictures of whole plants.
    Portraits,
}

/// The squares that lie at most this far from a place.
fn squares(at: Vec2, reach: f32) -> impl Iterator<Item = Area> {
    let around = (reach / SQUARE).ceil() as i32 + 1;
    let (column, row) = ((at.x / SQUARE).round() as i32, (at.y / SQUARE).round() as i32);
    (-around..=around)
        .flat_map(move |dx| (-around..=around).map(move |dz| (column + dx, row + dz)))
        .map(|(column, row)| {
            let half = SQUARE / 2.0;
            Area::around((column as f32 * SQUARE, row as f32 * SQUARE), (half, half))
        })
        .filter(move |area| area.distance(at.x, at.y) < reach)
}

/// A place for high grass.
struct Tuft {
    at: Vec2,
    /// Between which distances it shows.
    span: Span,
    /// How many times as wide as a single tuft it is, to hide the ground up to the next one.
    wide: f32,
    pictures: u8,
    /// Its own number: the tuft looks the same from every distance.
    seed: u64,
}

/// The places for high grass in this part of the country. Further away there are fewer, and each of them
/// is also a place up close.
fn tufts(
    area: &Area,
    at: Vec2,
    (steps, scale): (&'static [Blades], (f32, &'static Ring)),
) -> impl Iterator<Item = Tuft> {
    let places =
        |low: f32, high: f32| (low / TUFT_EVERY).ceil() as i32..(high / TUFT_EVERY).ceil() as i32;
    let (columns, rows) = (places(area.low.0, area.high.0), places(area.low.1, area.high.1));
    rows.flat_map(move |row| columns.clone().map(move |column| (column, row))).flat_map(
        move |(column, row)| {
            let place = Vec2::new(column as f32, row as f32) * TUFT_EVERY;
            let seed = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
            let mut rng = fastrand::Rng::with_seed(seed ^ 0x6a55);
            rng.u64(..);
            let aside = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * TUFT_EVERY * 1.5;
            let seed = rng.u64(..);
            let copies = copies(steps, place.distance(at), scale);
            let copies =
                copies.filter(move |(_, (stride, _))| column % stride == 0 && row % stride == 0);
            copies.map(move |(span, (stride, pictures))| Tuft {
                at: place + aside,
                span,
                wide: (stride as f32).sqrt(),
                pictures,
                seed,
            })
        },
    )
}

/// What a level grows from, and where.
pub(super) struct Soil {
    pub(super) groves: Arc<grove::Groves>,
    pub(super) relief: Arc<Relief>,
    /// The pieces of ground that are not level.
    pub(super) pieces: Arc<Vec<Piece>>,
    pub(super) level: Level,
    pub(super) nursery: Arc<Nursery>,
    pub(super) net: Net,
}

impl Soil {
    /// The plants of one ring around a place of the country, seen from there, at this share of their distances. The
    /// last ring finds the share for all rings. While the camera rides on, it changes by one small step
    /// at a time.
    pub(super) fn grow(&self, at: Vec2, number: usize, share: Option<f32>) -> Grown {
        let rings = reach(self.level).rings;
        let (copses, share, next) = match share {
            Some(share) if number + 1 < rings.len() => {
                (self.up_to(share, at, &rings[number]), share, share)
            }
            _ => {
                let (mut copses, share, next) = self.rings(at, share);
                (copses.pop().unwrap_or_default(), share, next)
            }
        };
        let ring = &rings[number];
        let parts = copses.into_iter().enumerate().filter_map(|(number, copse)| {
            let bytes = copse.bytes();
            Some(Part { mesh: measured(copse.mesh()?), kind: ring.kind_of(number), bytes })
        });
        Grown { parts: parts.collect(), share, next }
    }

    /// The plants of all rings, the share of its distances that the level reaches here, and the share
    /// for the next ones. The first ones that grow fit at once.
    pub(super) fn rings(&self, at: Vec2, before: Option<f32>) -> (Vec<Vec<Copse>>, f32, f32) {
        let Reach { most, rings, .. } = reach(self.level);
        let mut share = before.unwrap_or(1.0);
        loop {
            let copses: Vec<_> = rings.iter().map(|ring| self.up_to(share, at, ring)).collect();
            let seen: usize =
                rings.iter().zip(&copses).map(|(ring, all)| in_view(self.level, ring, all)).sum();
            let is_too_much = seen > most && share * CLOSER >= CLOSEST;
            if is_too_much && before.is_none() {
                // The plants grow with the square of the distance, so this comes close at once.
                share = (share * (most as f32 / seen as f32).sqrt().min(CLOSER)).max(CLOSEST);
                continue;
            }
            let has_room = (seen as f32) < most as f32 * ROOM;
            let next = match (is_too_much, has_room) {
                (true, _) => share * CLOSER,
                (_, true) => (share / CLOSER).min(1.0),
                _ => share,
            };
            return (copses, share, next);
        }
    }

    /// The plants of a ring, in slices around its middle. The first ones hold those with a shadow.
    fn up_to(&self, share: f32, at: Vec2, ring: &'static Ring) -> Vec<Copse> {
        let Self { groves, relief, pieces, nursery, net, .. } = self;
        let reach = reach(self.level);
        let scale = (share, ring);
        let mut copses: Vec<Copse> = Vec::new();
        copses.resize_with(ring.parts(), Copse::default);
        let caster_of = |away: Vec2| Cut::Slices(ring.casters).part_of(away);
        let part_of = |away: Vec2| usize::from(ring.casters) + ring.cut.part_of(away);
        let part_for = |away: Vec2, seen: Seen| match seen {
            Seen::Portrait => ring.portraits_from() + Cut::Slices(ring.portraits).part_of(away),
            Seen::Near(_) => part_of(away),
        };
        let ends = [
            end(reach.trees, scale),
            end(reach.casts, (1.0, ring)),
            end(reach.bushes, scale),
            end(reach.grass, scale),
        ];
        for area in squares(at, ends.into_iter().fold(0.0, f32::max)) {
            let away = area.distance(at.x, at.y);
            let on_map = net.part(&area);
            let exact = (away < EXACT_GROUND).then(|| {
                let near: Vec<Piece> =
                    pieces.iter().filter(|it| it.area().overlaps(&on_map)).copied().collect();
                SeenGround::within(&relief.within(&on_map.grown(SQUARE)), &near, &on_map)
            });
            let ground = relief.within(&on_map).smooth();
            // Where something stands, seen from the middle.
            let foot = |away: Vec2| {
                let (x, z) = net.back(at + away).into();
                let height = exact
                    .as_ref()
                    .map_or_else(|| ground.lifted(x, z) + ground.bed(x, z), |it| it.height(x, z));
                Vec3::new(away.x, height, away.y)
            };
            // The plants of the map that stand in this square of the country.
            let in_country = |plants: Vec<Plant>| {
                let all = plants.into_iter().map(|it| {
                    let turn = net.turned(it.turn);
                    Plant { at: net.out(it.at.into()).into(), turn, ..it }
                });
                all.filter(|it| holds(&area, it.at.into())).collect::<Vec<_>>()
            };
            if away < end(reach.grass, scale) {
                let part = groves.within(&on_map);
                for tuft in tufts(&area, at, (reach.grass, scale)) {
                    let (x, z) = net.back(tuft.at).into();
                    let share = part.high_grass(x, z);
                    if share > LOWEST_GRASS {
                        let away = tuft.at - at;
                        let high = share * HIGHEST_GRASS;
                        copses[part_of(away)].grass(
                            (foot(away), high),
                            (tuft.wide, tuft.pictures),
                            tuft.span,
                            tuft.seed,
                        );
                    }
                }
            }
            for tree in in_country(groves.trees(&on_map)) {
                let away = Vec2::from(tree.at) - at;
                let seen = || copies(reach.trees, away.length(), scale);
                let throws = || copies(reach.casts, away.length(), (1.0, ring)).map(|it| it.1);
                for copy in throws() {
                    // It also shows itself, or it is there only for its shadow.
                    let own = seen().find(|it| it.1 == copy).map_or(Span::NOWHERE, |it| it.0);
                    copses[caster_of(away)].add(&tree, foot(away), (own, copy), nursery);
                }
                for copy in seen().filter(|it| !throws().any(|other| other == it.1)) {
                    copses[part_for(away, copy.1)].add(&tree, foot(away), copy, nursery);
                }
            }
            if away < end(reach.bushes, scale) {
                for bush in in_country(groves.low_plants(&on_map)) {
                    let away = Vec2::from(bush.at) - at;
                    for copy in copies(reach.bushes, away.length(), scale) {
                        copses[part_for(away, copy.1)].add(&bush, foot(away), copy, nursery);
                    }
                }
            }
        }
        copses
    }
}
