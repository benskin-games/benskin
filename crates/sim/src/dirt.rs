//! Mud on the bike and on the shoes of those who ride through water. Free of any engine.
//!
//! It changes no ride. In some quarters the clients pay less extra for a dirty bike: see
//! [`standards`](crate::standards). It stays until clear water rinses it off, in a
//! brook or at the edge of the sea, or until someone beside the road washes the bike: see
//! [`wash`](crate::wash).

use crate::{hazard::wetness_in_a_hole, relief::Surface, soil::Soil};

/// What a puddle throws up on each metre at full speed, as a share of what is still clean.
const PUDDLE: f32 = 0.05;
/// The same for soaked earth. Wet asphalt and paving stones carry less mud.
const SOAKED_EARTH: f32 = 0.001;
const SOAKED_ROAD: f32 = 0.0003;
/// From this wetness, water stands on the ground and wheels throw it up.
const THROWN_FROM: f32 = 0.35;
/// Share of the mud that a wheel throws up when it hardly rolls, and the speed of the rest, in
/// metres per second.
const SLOW: f32 = 0.25;
const FULL_SPEED: f32 = 9.0;
/// A foot that steps into the water gets this much more of it than a shoe on a bike.
const ON_FOOT: f32 = 4.0;
/// Less mud than this is not seen.
const SEEN: f32 = 0.02;
/// Share of the mud that each metre through a brook or the sea takes off.
const RINSED: f32 = 0.35;

/// Where someone goes through the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Whether a puddle covers the place.
    pub in_a_puddle: bool,
    /// What the place is covered with.
    pub surface: Surface,
    /// How wet the street is, from 0 to 1.
    pub wetness: f32,
    /// The share of the rain that the earth drinks here: see [`Soil::drinks`].
    pub drinks: f32,
}

impl Ground {
    /// What a wheel throws up over some `metres` at this `speed`, in metres per second, as a share of
    /// what is still clean.
    #[must_use]
    pub fn throws(self, metres: f32, speed: f32) -> f32 {
        let film = |wetness: f32| ((wetness - THROWN_FROM) / (1.0 - THROWN_FROM)).max(0.0);
        let per_metre = if self.in_a_puddle {
            PUDDLE
        } else {
            match self.surface {
                Surface::Asphalt | Surface::Paving => SOAKED_ROAD * film(self.wetness),
                Surface::Dust | Surface::RedEarth | Surface::WetEarth => {
                    SOAKED_EARTH * film(wetness_in_a_hole(self.wetness, self.drinks))
                }
            }
        };
        let fast = SLOW + (1.0 - SLOW) * (speed / FULL_SPEED).clamp(0.0, 1.0);
        per_metre * fast * metres.max(0.0)
    }

    /// The same for the shoes of someone who walks.
    #[must_use]
    pub fn soils_a_foot(self, metres: f32, speed: f32) -> f32 {
        ON_FOOT * self.throws(metres, speed)
    }
}

/// The mud on something: how much of it, and which earth it is made of.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dirt {
    amount: f32,
    /// How much of the mud is of each soil, in the order of [`Soil::ALL`]. The sum is `amount`.
    earth: [f32; Soil::ALL.len()],
}

impl Dirt {
    /// This much mud of one soil, from 0 to 1.
    #[must_use]
    pub fn of(soil: Soil, amount: f32) -> Self {
        let mut dirt = Self::default();
        dirt.add(amount, |it| if it == soil { 1.0 } else { 0.0 });
        dirt
    }

    /// This much mud of each soil, in the order of [`Soil::ALL`]. Together they are 1 at most.
    #[must_use]
    pub fn mixed(earth: [f32; Soil::ALL.len()]) -> Self {
        let earth = earth.map(|part| part.max(0.0));
        let whole: f32 = earth.iter().sum();
        let amount = whole.min(1.0);
        let fits = amount / whole.max(f32::MIN_POSITIVE);
        Self { amount, earth: earth.map(|part| part * fits) }
    }

    /// How much of the mud is of each soil, in the order of [`Soil::ALL`]. The sum is the amount.
    #[must_use]
    pub fn earth(&self) -> [f32; Soil::ALL.len()] {
        self.earth
    }

    /// Whether anybody sees it.
    #[must_use]
    pub fn is_seen(&self) -> bool {
        self.amount > SEEN
    }

    /// How dirty it is, from 0 when clean to 1.
    #[must_use]
    pub fn amount(&self) -> f32 {
        self.amount
    }

    /// Throws mud on it. `share` says how much of what is still clean gets dirty, and `soils` how much
    /// of each soil lies at the place, with a sum of 1.
    pub fn add(&mut self, share: f32, soils: impl Fn(Soil) -> f32) {
        let share = share.clamp(0.0, 1.0);
        let more = (1.0 - self.amount) * share;
        // New mud also covers some of the old one.
        let covered = self.amount * share;
        for (earth, soil) in self.earth.iter_mut().zip(Soil::ALL) {
            *earth = *earth * (1.0 - share) + soils(soil) * (more + covered);
        }
        self.amount += more;
    }

    /// Some `metres` through a brook or the sea take most of the mud off.
    pub fn rinse(&mut self, metres: f32) {
        self.keep((1.0 - RINSED).powf(metres.max(0.0)));
    }

    /// Leaves only this share of the mud, from 0 to 1.
    pub fn keep(&mut self, share: f32) {
        let share = share.clamp(0.0, 1.0);
        self.amount *= share;
        self.earth = self.earth.map(|part| part * share);
    }

    /// Something that each soil has, mixed like the soils of the mud. Nothing without mud.
    pub fn mix(&self) -> impl Iterator<Item = (Soil, f32)> {
        let whole = self.amount.max(f32::MIN_POSITIVE);
        Soil::ALL.into_iter().zip(self.earth).map(move |(soil, part)| (soil, part / whole))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRY: Ground =
        Ground { in_a_puddle: false, surface: Surface::RedEarth, wetness: 0.0, drinks: 0.3 };

    /// How dirty a clean bike is after this many metres, one at a time.
    fn after(ground: Ground, metres: u32, speed: f32) -> f32 {
        let mut dirt = Dirt::default();
        for _ in 0..metres {
            dirt.add(ground.throws(1.0, speed), |soil| f32::from(u8::from(soil == Soil::RedClay)));
        }
        dirt.amount()
    }

    #[test]
    fn a_dry_street_dirties_nothing() {
        assert_eq!(after(DRY, 5_000, 12.0), 0.0);
        assert_eq!(after(Ground { surface: Surface::Asphalt, ..DRY }, 5_000, 12.0), 0.0);
    }

    #[test]
    fn a_puddle_shows_at_once_and_a_shower_on_an_earth_road_covers_the_bike() {
        let puddle = after(Ground { in_a_puddle: true, ..DRY }, 3, 9.0);
        assert!((0.1..0.25).contains(&puddle), "{puddle}");
        let soaked = Ground { wetness: 1.0, ..DRY };
        let earth = after(soaked, 2_000, 9.0);
        let asphalt = after(Ground { surface: Surface::Asphalt, ..soaked }, 2_000, 9.0);
        assert!(earth > 0.8 && (0.2..0.6).contains(&asphalt), "{earth} and {asphalt}");
    }

    #[test]
    fn more_speed_and_more_water_throw_more_mud() {
        let at = |wetness, speed| Ground { wetness, ..DRY }.throws(1.0, speed);
        assert!(at(1.0, 9.0) > 2.0 * at(1.0, 1.0) && at(1.0, 9.0) > at(0.7, 9.0));
        let sand = Ground { wetness: 0.7, drinks: 0.95, ..DRY };
        assert!(sand.throws(1.0, 9.0) < at(0.7, 9.0));
    }

    #[test]
    fn a_step_in_a_puddle_dirties_a_shoe_more_than_the_bike_does() {
        let puddle = Ground { in_a_puddle: true, ..DRY };
        assert!(puddle.soils_a_foot(1.0, 1.4) > puddle.throws(1.0, 1.4));
    }

    #[test]
    fn a_brook_of_two_metres_takes_more_than_half_of_the_mud_and_ten_metres_all_that_is_seen() {
        let mut dirt = Dirt::of(Soil::RedClay, 1.0);
        dirt.rinse(2.0);
        assert!(dirt.amount() < 0.5, "{}", dirt.amount());
        assert!((dirt.mix().map(|it| it.1).sum::<f32>() - 1.0).abs() < 1e-5);
        dirt.rinse(8.0);
        assert!(dirt.amount() < 0.02, "{}", dirt.amount());
    }

    #[test]
    fn mud_comes_back_from_its_soils() {
        let mut dirt = Dirt::of(Soil::Laterite, 0.6);
        dirt.add(0.5, |soil| f32::from(u8::from(soil == Soil::RedClay)));
        let back = Dirt::mixed(dirt.earth());
        assert!((back.amount() - dirt.amount()).abs() < 1e-5);
        assert_eq!(Dirt::mixed([0.0; Soil::ALL.len()]), Dirt::default());
        assert!((Dirt::mixed([1.0; Soil::ALL.len()]).amount() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn it_never_gets_dirtier_than_dirty() {
        let mut dirt = Dirt::of(Soil::Laterite, 5.0);
        dirt.add(0.7, |_| 1.0 / Soil::ALL.len() as f32);
        assert_eq!(dirt.amount(), 1.0);
    }

    #[test]
    fn the_mud_has_the_soils_that_it_came_from_and_the_last_one_shows_most() {
        let mut dirt = Dirt::of(Soil::Laterite, 0.6);
        dirt.add(0.8, |soil| f32::from(u8::from(soil == Soil::ValleyClay)));
        let share = |wanted| dirt.mix().find(|it| it.0 == wanted).map_or(0.0, |it| it.1);
        let (old, new) = (share(Soil::Laterite), share(Soil::ValleyClay));
        assert!(new > old && old > 0.0, "{new} and {old}");
        assert!((dirt.mix().map(|it| it.1).sum::<f32>() - 1.0).abs() < 1e-5);
        assert!(Dirt::default().mix().all(|it| it.1 == 0.0));
    }
}
