//! What sticks to the back of a tyre, and what the tyre throws: water, mud and dust.

use std::ops::Range;

use bevy::prelude::*;

use super::{super::wheels::Tyre, GRAVITY, Puff, Puffs, SHOWN};
use crate::{sky::SKY_WATER, view::CREAM};

/// How much of the speed of its tyre a drop keeps, once the air has slowed it down. A lump of mud is
/// heavy and sticks longer, so it flies lower.
const KEPT: Range<f32> = 0.4..0.68;
const KEPT_BY_MUD: Range<f32> = 0.25..0.5;
/// However fast a tyre goes, the air holds its drops back, and they rise no higher than those of a
/// tyre at this speed, in metres per second. So they stay under the seat and out of the view.
const LIFTS_AT_MOST: f32 = 6.3;
/// How far the water on a tyre stands off the rubber, in metres.
const STANDS_OFF: Range<f32> = 0.02..0.1;
/// Shorter than any frame, in seconds.
const AN_INSTANT: f32 = 1e-4;
/// A level with so many puffs shows the dust at its thickest.
const MANY: f32 = 400.0;

/// What a tyre carries.
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct Load {
    /// The colour of water with mud in it, and that of the soaked earth.
    pub(in super::super) water: Color,
    pub(in super::super) mud: Color,
    /// Share of it that is lumps of mud, from 0 to 1.
    pub(in super::super) earth: f32,
}

/// Where a tyre touches the ground, and how it rolls.
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct Rolls {
    pub(in super::super) tyre: Tyre,
    pub(in super::super) ground: Vec3,
    /// How fast it goes, in metres per second.
    pub(in super::super) ridden: Vec3,
    /// How deep it stands in water, in metres.
    pub(in super::super) deep: f32,
}

impl Rolls {
    fn ahead(self) -> Vec3 {
        self.ridden.with_y(0.0).normalize_or_zero()
    }
}

impl Puffs {
    /// A place on the back of a tyre, above the water, and how fast the tyre moves there. The tyre
    /// stands still where it touches the ground, and goes up at its back.
    fn on_the_back(&mut self, rolls: Rolls) -> (Vec3, Vec3) {
        let Rolls { tyre, ground, ridden, deep } = rolls;
        let ahead = rolls.ahead();
        let lowest = (1.0 - deep / tyre.radius).clamp(0.0, 1.0).acos().clamp(0.12, tyre.open);
        let (sin, cos) = self.between(lowest..tyre.open).sin_cos();
        let aside = ahead.cross(Vec3::Y) * self.between(-tyre.half..tyre.half);
        let at = ground + aside + (Vec3::Y * (1.0 - cos) - ahead * sin) * tyre.radius;
        (at, (ahead * (1.0 - cos) + Vec3::Y * sin) * ridden.length())
    }

    /// What a wheel took along and lets go at its back, within the last `seconds`: it flies up, and
    /// the wheel leaves it behind.
    pub(in super::super) fn lift(&mut self, rolls: Rolls, load: Load, seconds: f32) {
        let (at, speed) = self.on_the_back(rolls);
        let ago = self.between(0.0..seconds.min(0.05));
        let is_mud = self.dice.of(self.seed).f32() < load.earth;
        let is_mist = !is_mud && self.dice.of(self.seed).f32() < 0.25;
        let kept = self.between(if is_mud { KEPT_BY_MUD } else { KEPT });
        let aside = rolls.ahead().cross(Vec3::Y) * self.between(-0.45..0.45);
        let weight = if is_mist { 0.7 } else { 1.0 };
        let ridden = rolls.ridden.length().max(AN_INSTANT);
        // A slow wheel throws as it turns, and a fast one comes near the limit little by little.
        let held = LIFTS_AT_MOST * (ridden / LIFTS_AT_MOST).tanh() / ridden;
        // Mist falls slowly, so it starts slowly, or it would rise above the drops.
        let velocity = speed * Vec3::new(1.0, held * weight, 1.0) * kept + aside;
        let thick = self.between(if is_mud { 0.07..0.18 } else { 0.03..0.085 });
        // Until it is back on the ground.
        let high = (at.y - rolls.ground.y).max(0.0);
        let fall = (velocity.y.powi(2) + 2.0 * GRAVITY * high).sqrt();
        let flight = (velocity.y + fall) / GRAVITY + 0.05;
        let mut puff = Puff {
            at: at - rolls.ridden * ago,
            ground: rolls.ground.y,
            velocity,
            weight,
            drag: 0.0,
            // It was on the tyre already, so it does not appear little by little.
            age: SHOWN * flight / (1.0 - SHOWN),
            life: flight / (1.0 - SHOWN),
            width: if is_mist { (0.15, 0.95) } else { (thick, thick) },
            streak: match (is_mud, is_mist) {
                (true, _) => 0.012,
                (_, true) => 0.0,
                _ => 0.05,
            },
            color: if is_mud { load.mud } else { load.water },
            alpha: match (is_mud, is_mist) {
                (true, _) => 1.0,
                (_, true) => 0.32,
                _ => 0.8,
            },
        };
        puff.step(ago);
        self.add(puff);
    }

    /// What still sticks to the back of a tyre. It lives for one frame, because the tyre takes it
    /// along.
    pub(in super::super) fn cling(&mut self, rolls: Rolls, load: Load, amount: f32) {
        let (at, speed) = self.on_the_back(rolls);
        let is_mud = self.dice.of(self.seed).f32() < load.earth;
        let width = rolls.tyre.half * self.between(1.4..2.2);
        // It stands off the rubber, or the tyre would hide it.
        let axle = rolls.ground + Vec3::Y * rolls.tyre.radius;
        let off = (at - axle).normalize_or_zero() * self.between(STANDS_OFF);
        self.add(Puff {
            at: at + off,
            ground: rolls.ground.y,
            velocity: speed,
            weight: 0.0,
            drag: 0.0,
            age: SHOWN * AN_INSTANT,
            life: AN_INSTANT,
            width: (width, width),
            streak: 0.1 / speed.length().max(1.0),
            color: if is_mud { load.mud } else { load.water.mix(&SKY_WATER, 0.2) },
            alpha: 0.8 * amount.sqrt(),
        });
    }

    /// How much of the dust this level can pay for, from 0 to 1. Its large soft spots cost a phone
    /// more than drops do.
    pub(in super::super) fn richness(&self) -> f32 {
        (f32::from(self.most) / MANY).clamp(0.3, 1.0)
    }

    /// Dust that a wheel throws up. It hangs over the road until the wind takes it away. A wide tyre
    /// raises a larger cloud.
    pub(in super::super) fn dust(&mut self, rolls: Rolls, alpha: f32, earth: Color) {
        let side = Vec2::from_angle(self.between(0.0..std::f32::consts::TAU));
        let side = side * self.between(0.0..1.1);
        let up = self.between(0.5..1.3);
        let life = self.between(1.6..3.4) * (0.35 + 0.65 * self.richness());
        let size = 1.0 + 10.0 * (rolls.tyre.half - 0.04);
        let wide = self.between(1.7..2.7) * size;
        let back = self.behind(rolls.ridden);
        self.add(Puff {
            at: rolls.ground + back + Vec3::Y * 0.15,
            ground: rolls.ground.y,
            velocity: rolls.ridden * 0.3 + Vec3::new(side.x, up, side.y),
            weight: 0.0,
            drag: 1.8,
            age: 0.0,
            life,
            width: (0.8 * size, wide),
            streak: 0.0,
            color: earth.mix(&CREAM, 0.25),
            alpha,
        });
    }
}
