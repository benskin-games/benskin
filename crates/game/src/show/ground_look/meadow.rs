//! The grass on the land that nobody can reach, and on the bank before it: `beyond.rs` draws both.

use benskin_sim::{
    map::{Area, Map},
    relief::Cover,
};
use bevy::prelude::*;

use crate::edge::{goes_on, line};

/// How thick the grass is on that land.
pub(super) const THICK: f32 = 0.8;
/// What covers it.
pub(super) const WILD: Cover = Cover {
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

/// The parts of the bank, each from one place to the next.
pub(super) struct Banks(Vec<(Vec2, Vec2)>);

impl Banks {
    pub(super) fn of(map: &Map) -> Self {
        let lines = if goes_on(map) { line::around(map) } else { Vec::new() };
        let parts = lines.iter().flat_map(|line| {
            line.iter().zip(line.iter().cycle().skip(1)).map(|(one, next)| (one.at, next.at))
        });
        Self(parts.collect())
    }

    /// The parts near an area.
    pub(super) fn near(&self, area: &Area) -> Self {
        let area = area.grown(BANK.0);
        let is_near = |&&(from, to): &&(Vec2, Vec2)| {
            let (low, high) = (from.min(to), from.max(to));
            low.x < area.high.0 && high.x > area.low.0 && low.y < area.high.1 && high.y > area.low.1
        };
        Self(self.0.iter().filter(is_near).copied().collect())
    }

    /// How thick the grass is here, where it would have this thickness without a bank.
    pub(super) fn grass(&self, at: Vec2, without: f32) -> f32 {
        let away = self.0.iter().map(|&(from, to)| {
            let ahead = to - from;
            let share = ((at - from).dot(ahead) / ahead.length_squared()).clamp(0.0, 1.0);
            at.distance(from + ahead * share)
        });
        let share = ((BANK.0 - away.fold(f32::MAX, f32::min)) / (BANK.0 - BANK.1)).clamp(0.0, 1.0);
        without.max(THICK * share)
    }
}
