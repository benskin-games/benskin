//! What sticks to a wheel, and what it throws. A wheel takes water out of a puddle and mud out of
//! soaked earth, lifts it at its back, and throws it up and backwards until its tyre is clean again.
//! On dry earth it leaves a cloud of dust.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{hazard::wetness_in_a_hole, relief::Surface, soil::Soils};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    Eye, IN_THE_AIR, SPLASHES_FROM, WHEELS_SEEN,
    pool::{DUSTY_UNTIL, Load, Puffs, Rolls, dust_of, thrown_at},
};
use crate::{
    bike::{self, Motorbike},
    cars::Car,
    ground::{Shape, Town},
    sky::{Air, SKY_WATER},
    soil_look,
    stir::Waters,
    weather::Wetness,
};

/// Drops that one soaked wheel throws at full speed each second, for each puff that may live.
const LIFTED: f32 = 0.8;
/// Puffs of dust behind a bike at full speed each second, on the levels that show the most. Each of
/// the two tyres behind a car raises as many.
const DUST: f32 = 60.0;
/// How far away the dust behind a wheel still shows, in metres.
const DUST_SEEN: f32 = 70.0;
/// How far a wheel rolls until a third of its load is left, in metres.
const CLEAN_AFTER: f32 = 4.0;
/// How much a wheel takes from a soaked road and from soaked earth, where a puddle gives 1.
const FROM_THE_ROAD: f32 = 0.35;
const FROM_THE_EARTH: f32 = 0.7;
/// Share of lumps in what a wheel takes from damp earth, from soaked earth and from a puddle.
const LUMPS: (f32, f32, f32) = (0.95, 0.5, 0.12);
/// Spots on the back of one soaked tyre, and the distance up to which anyone sees them, in metres.
const CLINGING: f32 = 18.0;
const CLINGING_SEEN: f32 = 20.0;
/// All tyres together show so many of them at most: one for this many puffs that may live. Else a car
/// in a puddle would leave no room for its own splashes.
const PUFFS_FOR_ONE: u16 = 6;
/// A wheel deeper in the water than this share of its radius throws nothing: the water holds it.
const TOO_DEEP: f32 = 0.7;
/// How much of the colour of water a lump of wet mud has: it shines.
const WET_SHINE: f32 = 0.25;
/// Less than this is not seen.
const SEEN: f32 = 0.02;

/// What one tyre carries.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Coat {
    /// From 0 to 1.
    amount: f32,
    /// Share of it that is lumps of mud.
    earth: f32,
}

impl Coat {
    /// What a wheel can take here, with water of a puddle or a river over it or without.
    fn on(surface: Surface, wetness: f32, drinks: f32, is_water: bool) -> Self {
        let (damp, soaked, puddle) = LUMPS;
        let wet = match surface {
            _ if is_water => return Self { amount: 1.0, earth: puddle },
            Surface::Asphalt | Surface::Paving => {
                let amount = if wetness > SPLASHES_FROM { FROM_THE_ROAD * wetness } else { 0.0 };
                return Self { amount, earth: 0.0 };
            }
            Surface::WetEarth => wetness.max(SPLASHES_FROM),
            Surface::Dust | Surface::RedEarth => wetness_in_a_hole(wetness, drinks),
        };
        let wet = ((wet - DUSTY_UNTIL) / (1.0 - DUSTY_UNTIL)).max(0.0);
        // Damp earth sticks at once, and rain makes it thin.
        Self { amount: FROM_THE_EARTH * wet.sqrt(), earth: damp + (soaked - damp) * wet }
    }

    /// What is on the tyre after it rolled this far, in metres, over ground that gives so much.
    fn after(self, given: Self, rolled: f32) -> Self {
        let left = self.amount * (-rolled / CLEAN_AFTER).exp();
        if given.amount >= left { given } else { Self { amount: left, ..self } }
    }
}

/// What each tyre carries. A bike uses two of them, and a car four.
#[derive(Component, Debug, Default)]
pub(super) struct WetTyres([Coat; 4]);

/// How a wheel is made.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tyre {
    /// In metres.
    pub(super) radius: f32,
    /// Half of its width, in metres.
    pub(super) half: f32,
    /// How far up its back the mudguard leaves it open, in radians from the ground.
    pub(super) open: f32,
    /// How much of its load gets past the mudguard, from 0 to 1.
    past: f32,
    /// How much dust it raises, from 0 to 1.
    dust: f32,
}

/// The wheels of a bike, the front one first: its mudguard keeps most from the driver.
pub(super) const OF_A_BIKE: [Tyre; 2] = [
    Tyre { radius: 0.31, half: 0.04, open: 0.7, past: 0.35, dust: 0.0 },
    Tyre { radius: 0.31, half: 0.04, open: 1.2, past: 1.0, dust: 1.0 },
];
/// The wheels of a car, those in front first.
const OF_A_CAR: [Tyre; 4] = {
    let front = Tyre { radius: 0.33, half: 0.1, open: 0.8, past: 0.4, dust: 0.0 };
    let rear = Tyre { past: 0.7, dust: 1.0, ..front };
    [front, front, rear, rear]
};

/// What the wheels roll over.
#[derive(SystemParam)]
pub(super) struct Street<'w, 's> {
    air: Res<'w, Air>,
    wetness: Res<'w, Wetness>,
    shape: Res<'w, Shape>,
    town: Res<'w, Town>,
    waters: Waters<'w, 's>,
}

impl Street<'_, '_> {
    /// One tyre rolls for this many `seconds`. The camera is `away` from it, in metres.
    fn roll(
        &self,
        soils: &Soils,
        puffs: &mut Puffs,
        coat: &mut Coat,
        (wheel, ridden, tyre): (Vec3, Vec3, Tyre),
        (away, seconds): (f32, f32),
        room: &mut u16,
    ) {
        if away > DUST_SEEN {
            *coat = Coat::default();
            return;
        }
        let at = wheel.xz();
        let ground = self.shape.0.height(at.x, at.y);
        let speed = ridden.length();
        let is_down = wheel.y - ground < IN_THE_AIR;
        let surface = self.shape.0.surface(at.x, at.y);
        let level = self.waters.level(at);
        let given = if is_down {
            Coat::on(surface, self.wetness.0, soils.drinks(at.x, at.y), level.is_some())
        } else {
            Coat::default()
        };
        *coat = coat.after(given, speed * seconds);
        let fast = thrown_at(speed);
        if !is_down || fast == 0.0 {
            return;
        }
        let deep = level.map_or(0.0, |level| (level - ground).max(0.0));
        let rolls = Rolls { tyre, ground: Vec3::new(at.x, ground, at.y), ridden, deep };

        let alpha = dust_of(surface, self.wetness.0, self.air.dust());
        if alpha > 0.0 && level.is_none() {
            let earth = soil_look::dust(soils, at);
            let rate = DUST * puffs.richness() * tyre.dust * fast.sqrt();
            for _ in 0..puffs.dust.take(rate, seconds) {
                puffs.dust(rolls, alpha, earth);
            }
        }

        let strength = coat.amount * tyre.past * fast;
        if away > WHEELS_SEEN || strength < SEEN || deep > TOO_DEEP * tyre.radius {
            return;
        }
        let water = SKY_WATER.mix(&soil_look::muddy_water(soils, at), 0.6);
        let load = Load {
            water,
            mud: Color::from(LinearRgba::from_vec3(soil_look::mud(soils, at)))
                .mix(&water, WET_SHINE),
            earth: coat.earth,
        };
        let rate = LIFTED * f32::from(puffs.most) * strength;
        for _ in 0..puffs.lifted.take(rate, seconds) {
            puffs.lift(rolls, load, seconds);
        }
        if away < CLINGING_SEEN {
            let count = clinging(strength, room);
            for _ in 0..count {
                puffs.cling(rolls, load, strength);
            }
        }
    }
}

/// How many spots stick to a tyre that throws this much. They take from the `room` that is left.
fn clinging(strength: f32, room: &mut u16) -> u16 {
    let count = ((CLINGING * strength).ceil() as u16).min(*room);
    *room -= count;
    count
}

pub(super) fn roll(
    time: Res<Time>,
    street: Street,
    camera: Single<&Transform, Eye>,
    mut bikes: Query<(&Transform, &LinearVelocity, &mut WetTyres), With<Motorbike>>,
    mut cars: Query<(&Transform, &Car, &mut WetTyres), Without<Motorbike>>,
    mut puffs: ResMut<Puffs>,
) {
    let seconds = time.delta_secs();
    // What sticks to a tyre lives for one frame, so a stopped clock would pile it up.
    if seconds == 0.0 {
        return;
    }
    let soils = street.town.0.shown().soils();
    let mut room = puffs.most / PUFFS_FOR_ONE;
    let mut roll = |coat: &mut Coat, wheel: Vec3, ridden: Vec3, tyre: Tyre| {
        let away = wheel.distance(camera.translation);
        street.roll(&soils, &mut puffs, coat, (wheel, ridden, tyre), (away, seconds), &mut room);
    };
    for (bike, velocity, mut coats) in &mut bikes {
        let half = bike::heading(bike) * (bike::WHEELBASE / 2.0);
        let wheels = [bike.translation + half, bike.translation - half];
        for ((coat, wheel), tyre) in coats.0.iter_mut().zip(wheels).zip(OF_A_BIKE) {
            roll(coat, wheel, velocity.0, tyre);
        }
    }
    for (place, car, mut coats) in &mut cars {
        // A car that waits for its next road is nowhere.
        if !car.is_here() {
            *coats = WetTyres::default();
            continue;
        }
        let ridden = place.rotation * Vec3::Z * car.speed();
        for ((coat, (x, z)), tyre) in coats.0.iter_mut().zip(car.kind().tyres()).zip(OF_A_CAR) {
            roll(coat, place.transform_point(Vec3::new(x, 0.0, z)), ridden, tyre);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::pool::Puff, *};

    fn rolls(speed: f32) -> Rolls {
        let ridden = Vec3::NEG_Z * speed;
        Rolls { tyre: OF_A_BIKE[1], ground: Vec3::ZERO, ridden, deep: 0.0 }
    }

    fn load(earth: f32) -> Load {
        Load { water: Color::WHITE, mud: Color::BLACK, earth }
    }

    fn lifted(speed: f32, earth: f32) -> Vec<Puff> {
        let mut puffs = Puffs::default();
        for _ in 0..80 {
            puffs.lift(rolls(speed), load(earth), 0.016);
        }
        puffs.alive
    }

    fn highest(puffs: &[Puff]) -> f32 {
        puffs.iter().map(|puff| puff.velocity.y).fold(0.0, f32::max)
    }

    #[test]
    fn a_wheel_takes_water_out_of_a_puddle_and_is_clean_after_some_metres() {
        let dry = Coat::on(Surface::Asphalt, 0.0, 0.5, false);
        let soaked = Coat::default().after(Coat::on(Surface::Asphalt, 0.0, 0.5, true), 0.1);
        let soon = soaked.after(dry, 2.0);
        assert_eq!((dry.amount, soaked.amount), (0.0, 1.0));
        assert!((0.4..0.8).contains(&soon.amount), "{soon:?}");
        assert!(soon.after(dry, 20.0).amount < SEEN);
    }

    #[test]
    fn earth_gives_mud_after_the_rain_and_a_road_gives_none() {
        let on = |surface, wetness| Coat::on(surface, wetness, 0.5, false);
        assert_eq!(on(Surface::RedEarth, 0.0).amount, 0.0);
        assert_eq!(on(Surface::Asphalt, 1.0).earth, 0.0);
        let (damp, soaked) = (on(Surface::RedEarth, 0.6), on(Surface::RedEarth, 1.0));
        assert!(0.0 < damp.amount && damp.amount < soaked.amount, "{damp:?} {soaked:?}");
        assert!(damp.earth > soaked.earth && soaked.earth > 0.4, "{damp:?} {soaked:?}");
    }

    #[test]
    fn no_wheel_raises_dust_where_it_throws_mud() {
        for step in 0..=20u8 {
            let wetness = f32::from(step) / 20.0;
            let mud = Coat::on(Surface::RedEarth, wetness, 0.0, false).amount;
            assert!(mud == 0.0 || dust_of(Surface::RedEarth, wetness, 1.0) == 0.0, "{wetness}");
        }
    }

    #[test]
    fn a_wheel_throws_its_water_up_and_behind_the_bike() {
        for puff in lifted(9.0, 0.3) {
            assert!(puff.velocity.y > -0.5, "{puff:?}");
            // The bike leaves it behind, and it never flies back along the road.
            assert!((-9.0..=0.0).contains(&puff.velocity.z), "{puff:?}");
        }
    }

    #[test]
    fn a_faster_wheel_throws_higher_and_mud_flies_lower_than_water() {
        let water = highest(&lifted(10.0, 0.0));
        assert!(water > 1.5 * highest(&lifted(4.0, 0.0)));
        assert!(water > highest(&lifted(10.0, 1.0)));
    }

    #[test]
    fn the_water_on_many_tyres_leaves_room_for_the_splashes() {
        let mut room = 13;
        let all: u16 = (0..8).map(|_| clinging(1.0, &mut room)).sum();
        assert_eq!((all, room), (13, 0));
    }

    #[test]
    fn what_sticks_to_a_tyre_stays_on_its_back_and_goes_with_the_next_frame() {
        let mut puffs = Puffs::default();
        for _ in 0..40 {
            puffs.cling(rolls(9.0), load(0.5), 1.0);
        }
        let radius = OF_A_BIKE[1].radius;
        for puff in &puffs.alive {
            let off = puff.at.with_x(0.0).distance(Vec3::Y * radius);
            assert!((0.0..0.12).contains(&(off - radius)) && puff.at.z >= 0.0, "{puff:?}");
        }
        puffs.step(0.001);
        assert!(puffs.alive.is_empty());
    }
}
