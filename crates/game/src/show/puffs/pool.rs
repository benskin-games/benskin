//! The drops, the dust and the smoke that fly at one moment.

use std::{f32::consts::TAU, ops::Range};

use benskin_sim::{
    parts::{Broken, Part},
    relief::Surface,
};
use bevy::prelude::*;

use super::PUFFS;
use crate::{
    seeds::{Behaviour, Dice},
    sky::SKY_WATER,
    view::{CHARCOAL, CREAM, SHEET_METAL},
};

mod tyre;

pub(super) use tyre::{Load, Rolls};

const GRAVITY: f32 = 9.8;
/// A bike slower than this throws nothing up, in metres per second.
pub(super) const SLOWEST: f32 = 2.5;
/// A bike at this speed throws up as much as it can, in metres per second.
const FASTEST: f32 = 12.0;
/// Drops of the hardest kick into a puddle, and how hard a kick must be to throw some.
const KICKED: f32 = 14.0;
/// Ground wetter than this holds its dust, and ground wetter than that one splashes.
pub(super) const DUSTY_UNTIL: f32 = 0.15;
/// Share of its life after which a puff shows best.
const SHOWN: f32 = 0.12;
/// In metres per second.
const WIND: Vec3 = Vec3::new(2.4, 0.08, 0.5);
/// Half the angle ahead of the camera where puffs appear, in radians.
pub(super) const HALF_VIEW: f32 = 0.75;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Puff {
    pub(super) at: Vec3,
    /// How high the ground under it lies. Smoke and what else rises has none.
    pub(super) ground: f32,
    /// Metres per second.
    pub(super) velocity: Vec3,
    /// How much of the gravity pulls it down, from 0 to 1.
    weight: f32,
    /// How soon the wind takes it along, per second. 0 for what is too heavy.
    drag: f32,
    /// Seconds so far, and in all.
    pub(super) age: f32,
    pub(super) life: f32,
    /// Width when it appears and when it goes, in metres.
    width: (f32, f32),
    /// How long the streak of a flying drop is, in seconds of its flight. 0 for a round spot.
    pub(super) streak: f32,
    /// Its colour on a white day, and how well it shows at its best.
    pub(super) color: Color,
    alpha: f32,
}

impl Puff {
    /// Share of its life that has passed.
    pub(super) fn share(&self) -> f32 {
        self.age / self.life
    }

    pub(super) fn width_now(&self) -> f32 {
        self.width.0 + (self.width.1 - self.width.0) * self.share().sqrt()
    }

    /// Whether it gets at least this wide.
    pub(super) fn is_wide(&self, width: f32) -> bool {
        self.width.1 >= width
    }

    /// It comes quickly and goes slowly, and never at once.
    pub(super) fn alpha_now(&self) -> f32 {
        let share = self.share();
        self.alpha * (share / SHOWN).min(1.0) * (1.0 - share)
    }

    pub(super) fn step(&mut self, seconds: f32) {
        self.age += seconds;
        self.velocity.y -= GRAVITY * self.weight * seconds;
        self.velocity += (WIND - self.velocity) * (self.drag * seconds).min(1.0);
        self.at += self.velocity * seconds;
    }
}

/// Turns a rate into whole things: it keeps the rest for the next frame.
#[derive(Debug, Default)]
pub(super) struct Due(f32);

impl Due {
    pub(super) fn take(&mut self, each_second: f32, seconds: f32) -> u16 {
        self.0 += each_second * seconds;
        let whole = self.0.floor();
        self.0 -= whole;
        whole as u16
    }
}

/// Every puff that lives.
#[derive(Resource)]
pub(super) struct Puffs {
    pub(super) alive: Vec<Puff>,
    /// How many may live at once.
    pub(super) most: u16,
    /// `blow` gives it the seed of the game.
    pub(super) dice: Dice,
    pub(super) seed: u64,
    pub(super) splashes: Due,
    pub(super) mist: Due,
    pub(super) gusts: Due,
    /// Of all wheels together.
    pub(super) thrown: Due,
    /// Of all wheels too: what sticks to them first.
    pub(super) lifted: Due,
    pub(super) dust: Due,
    pub(super) smoke: Due,
}

impl Default for Puffs {
    fn default() -> Self {
        Self {
            alive: Vec::new(),
            most: PUFFS,
            dice: Dice::default(),
            seed: Behaviour::Puffs as u64,
            splashes: Due::default(),
            mist: Due::default(),
            gusts: Due::default(),
            thrown: Due::default(),
            lifted: Due::default(),
            dust: Due::default(),
            smoke: Due::default(),
        }
    }
}

impl Puffs {
    pub(super) fn step(&mut self, seconds: f32) {
        for puff in &mut self.alive {
            puff.step(seconds);
        }
        self.alive.retain(|puff| puff.age < puff.life);
    }

    /// Adds one, unless there are enough.
    pub(super) fn add(&mut self, puff: Puff) {
        if self.alive.len() < usize::from(self.most) {
            self.alive.push(puff);
        }
    }

    fn between(&mut self, range: Range<f32>) -> f32 {
        range.start + (range.end - range.start) * self.dice.of(self.seed).f32()
    }

    /// A place on the map that the camera looks towards.
    pub(super) fn place_ahead(&mut self, camera: &Transform, distance: Range<f32>) -> Vec2 {
        let angle = self.between(-HALF_VIEW..HALF_VIEW);
        // As many on each square metre, near and far.
        let away = self.between(distance.start.powi(2)..distance.end.powi(2)).sqrt();
        let ahead = camera.forward().xz().normalize_or(Vec2::NEG_Y);
        camera.translation.xz() + Vec2::from_angle(angle).rotate(ahead) * away
    }

    /// A drop that hits the ground.
    pub(super) fn splash(&mut self, at: Vec3) {
        let up = self.between(0.9..2.1);
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.5);
        self.add(Puff {
            at,
            ground: at.y,
            velocity: Vec3::new(side.x, up, side.y),
            weight: 1.0,
            drag: 0.0,
            age: 0.0,
            life: 0.24,
            width: (0.04, 0.1),
            streak: 0.05,
            color: SKY_WATER,
            alpha: 0.85,
        });
    }

    /// The finest drops of a downpour, which hang low over the ground.
    pub(super) fn mist(&mut self, ground: Vec3) {
        let width = self.between(1.6..3.2);
        let life = self.between(0.9..1.6);
        self.add(Puff {
            at: ground + Vec3::Y * width * 0.2,
            ground: ground.y,
            velocity: WIND * 0.5,
            weight: 0.0,
            drag: 0.0,
            age: 0.0,
            life,
            width: (width * 0.6, width),
            streak: 0.0,
            color: SKY_WATER,
            alpha: 0.1,
        });
    }

    /// Somewhere on the way that a wheel has just ridden, or the puffs of one frame would show as
    /// one bead.
    fn behind(&mut self, ridden: Vec3) -> Vec3 {
        -ridden * self.between(0.0..0.05)
    }

    /// Water that a wheel throws up.
    pub(super) fn spray(&mut self, wheel: Vec3, ridden: Vec3, muddy: Color) {
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.7);
        let up = self.between(0.8..2.2);
        let back = self.behind(ridden);
        let life = self.between(0.25..0.5);
        let is_mist = self.dice.of(self.seed).f32() < 0.3;
        self.add(Puff {
            at: wheel + back,
            ground: wheel.y,
            velocity: ridden * 0.45 + Vec3::new(side.x, up, side.y),
            weight: 0.8,
            drag: 0.0,
            age: 0.0,
            life,
            width: if is_mist { (0.12, 0.5) } else { (0.03, 0.05) },
            streak: if is_mist { 0.0 } else { 0.045 },
            color: SKY_WATER.mix(&muddy, 0.5),
            alpha: if is_mist { 0.13 } else { 0.6 },
        });
    }

    /// Water that a wheel pushes out of a puddle, to its left or its right: large drops that fall
    /// back, and some mist.
    pub(super) fn sheet(&mut self, wheel: Vec3, ridden: Vec3, share: f32, muddy: Color) {
        let side = if self.dice.of(self.seed).bool() { 1.0 } else { -1.0 };
        let across = ridden.cross(Vec3::Y).normalize_or_zero() * side;
        let force = 0.45 + 0.55 * share;
        let out = self.between(0.9..3.4) * force;
        let up = self.between(1.6..4.2) * force;
        let back = self.behind(ridden);
        let is_mist = self.dice.of(self.seed).f32() < 0.2;
        let thick = self.between(0.03..0.075);
        let (width, alpha) = if is_mist { ((0.2, 0.9), 0.16) } else { ((thick, thick), 0.85) };
        // Mist falls slowly, so it starts slowly, or it would rise above the drops.
        let weight = if is_mist { 0.6 } else { 1.0 };
        self.add(Puff {
            at: wheel + back + across * 0.12,
            ground: wheel.y,
            velocity: ridden * 0.35 + across * out + Vec3::Y * up * weight,
            weight,
            drag: 0.0,
            age: 0.0,
            life: 2.0 * up / GRAVITY + 0.08,
            width,
            streak: if is_mist { 0.0 } else { 0.05 },
            color: SKY_WATER.mix(&muddy, 0.65),
            alpha,
        });
    }

    /// Drops of something that hits the water of a puddle, to all sides.
    pub(super) fn kick(&mut self, at: Vec3, strength: f32, muddy: Color) {
        for _ in 0..(KICKED * strength * strength).round() as u16 {
            let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.3..1.5) * strength;
            let up = self.between(1.2..3.2) * strength.sqrt();
            let thick = self.between(0.025..0.06);
            self.add(Puff {
                at,
                ground: at.y,
                velocity: Vec3::new(side.x, up, side.y),
                weight: 1.0,
                drag: 0.0,
                age: 0.0,
                life: 2.0 * up / GRAVITY + 0.05,
                width: (thick, thick),
                streak: 0.045,
                color: SKY_WATER.mix(&muddy, 0.65),
                alpha: 0.85,
            });
        }
    }

    /// Smoke of an engine.
    pub(super) fn smoke(&mut self, engine: Vec3, ridden: Vec3) {
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.25);
        let life = self.between(0.9..1.6);
        let up = self.between(0.9..1.5);
        let back = self.behind(ridden);
        self.add(Puff {
            at: engine + back,
            ground: f32::NEG_INFINITY,
            velocity: ridden * 0.5 + Vec3::new(side.x, up, side.y),
            weight: 0.0,
            drag: 0.0,
            age: 0.0,
            life,
            width: (0.3, 1.7),
            color: SHEET_METAL.mix(&CHARCOAL, 0.7),
            alpha: 0.75,
            streak: 0.0,
        });
    }

    /// Dust in the wind.
    pub(super) fn gust(&mut self, ground: Vec3, strength: f32, earth: Color) {
        let width = self.between(2.0..3.6);
        let life = self.between(3.0..4.5);
        self.add(Puff {
            at: ground + Vec3::Y * width * 0.35,
            ground: ground.y,
            velocity: WIND,
            weight: 0.0,
            drag: 0.0,
            age: 0.0,
            life,
            width: (width * 0.6, width),
            streak: 0.0,
            color: earth.mix(&CREAM, 0.5),
            alpha: 0.4 * strength,
        });
    }
}

/// How much dust or water a wheel throws up at this speed, from 0 to 1.
pub(super) fn thrown_at(speed: f32) -> f32 {
    ((speed - SLOWEST) / (FASTEST - SLOWEST)).clamp(0.0, 1.0)
}

/// How much the bike smokes, from 0 to 1. A tired engine always smokes. Of the other parts, one
/// alone does not make it smoke.
pub(super) fn smoke_of(broken: Broken) -> f32 {
    let engine: f32 = if broken.has(Part::Engine) { 0.5 } else { 0.0 };
    engine.max(broken.parts().skip(1).count() as f32 / (Part::ALL.len() - 1) as f32)
}

/// How well the dust behind a wheel shows on this ground: wet earth and asphalt have little.
pub(super) fn dust_of(surface: Surface, wetness: f32, sun: f32) -> f32 {
    let loose = match surface {
        Surface::Dust => 1.0,
        Surface::RedEarth => 0.8,
        Surface::Asphalt | Surface::Paving => 0.25,
        Surface::WetEarth => 0.0,
    };
    let dry = (1.0 - wetness / DUSTY_UNTIL).max(0.0);
    loose * dry * (0.42 + 0.33 * sun)
}
