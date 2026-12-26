//! The grass on the land that nobody can reach, and on the bank before it: `beyond.rs` draws both.

use benskin_sim::{
    grove::Groves,
    map::{Area, Map},
    relief::Cover,
    verge::Verge,
};
use bevy::prelude::*;

use super::texels::{lane, texel};
use crate::{
    edge::{goes_on, line},
    weeds::planted,
};

/// How thick the grass is on that land.
const THICK: f32 = 0.8;
/// What covers it.
const WILD: Cover = Cover {
    asphalt: -Cover::FAR_INSIDE,
    dust: -0.4,
    across: Cover::FAR_ACROSS,
    side: Cover::FAR_ACROSS,
    along: 0.0,
    kept: 0.0,
    paving: -1.0,
};
/// The grass of the bank starts this far from its middle, and is thick this far from it, in metres.
const BANK: (f32, f32) = (8.0, 3.5);

/// What this many texels show beyond the ground: their cover, then the grass on it.
pub(super) fn wild(texels: usize) -> (Vec<u8>, Vec<u8>) {
    (texel(WILD).repeat(texels), lane(WILD, THICK).repeat(texels))
}

/// The grass beside the streets and on the bank.
pub(super) struct Grass {
    verge: Verge,
    groves: Groves,
    /// The parts of the bank, each from one place to the next.
    banks: Vec<(Vec2, Vec2)>,
}

impl Grass {
    pub(super) fn of(map: &Map, groves: &Groves) -> Self {
        let lines = if goes_on(map) { line::around(map) } else { Vec::new() };
        let parts = lines.iter().flat_map(|line| {
            line.iter().zip(line.iter().cycle().skip(1)).map(|(one, next)| (one.at, next.at))
        });
        Self { verge: Verge::of(map), groves: groves.clone(), banks: parts.collect() }
    }

    /// The grass of one area.
    pub(super) fn within(&self, area: &Area) -> Self {
        let (verge, groves) = (self.verge.within(area), self.groves.grass_within(area));
        let area = area.grown(BANK.0);
        let is_near = |&&(from, to): &&(Vec2, Vec2)| {
            let (low, high) = (from.min(to), from.max(to));
            low.x < area.high.0 && high.x > area.low.0 && low.y < area.high.1 && high.y > area.low.1
        };
        Self { verge, groves, banks: self.banks.iter().filter(is_near).copied().collect() }
    }

    /// How thick the grass is at a place.
    pub(super) fn at(&self, x: f32, z: f32) -> f32 {
        let at = Vec2::new(x, z);
        let away = self.banks.iter().map(|&(from, to)| {
            let ahead = to - from;
            let share = ((at - from).dot(ahead) / ahead.length_squared()).clamp(0.0, 1.0);
            at.distance(from + ahead * share)
        });
        let share = ((BANK.0 - away.fold(f32::MAX, f32::min)) / (BANK.0 - BANK.1)).clamp(0.0, 1.0);
        planted((&self.verge, &self.groves), x, z).max(THICK * share)
    }
}
