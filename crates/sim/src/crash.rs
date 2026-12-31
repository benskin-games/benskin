//! How hard a crash is, and how much of the bike it breaks. Nobody is ever hurt.
//!
//! Three things count: how fast the bike meets the obstacle, how many clients it carries, and
//! how hard the obstacle is.

use crate::parts::{Broken, Part};

/// Weight that one client adds, as a share of the bike with its driver.
const CLIENT: f32 = 0.25;
/// A weaker crash breaks nothing. A careful driver only gets there against a wall, a car, a zebu
/// or a handcart.
const HARMLESS: f32 = 2.5;
/// How much stronger a crash must be to break one more part.
const ONE_MORE_PART: f32 = 4.0;

/// What the bike runs into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Obstacle {
    /// Another moto-taxi, which is pushed aside.
    Bike,
    /// A pothole, a speed bump, or the ground after a jump.
    Road,
    /// A goat, or another animal that a bike pushes aside.
    Animal,
    /// A bench, which gives way.
    Wood,
    /// Someone on foot: soft, but as heavy as a wheel can take.
    Person,
    /// A zebu.
    Cattle,
    /// A loaded handcart.
    Cart,
    /// A car, a minibus or a truck: its metal gives way a little.
    Vehicle,
    /// A building, a pole, or anything else that never gives way.
    Wall,
}

impl Obstacle {
    /// Every obstacle, from the softest to the hardest.
    pub const ALL: [Self; 9] = [
        Self::Bike,
        Self::Road,
        Self::Animal,
        Self::Wood,
        Self::Person,
        Self::Cattle,
        Self::Cart,
        Self::Vehicle,
        Self::Wall,
    ];

    /// Share of the speed that the bike itself has to take.
    fn hardness(self) -> f32 {
        match self {
            Self::Bike => 0.18,
            Self::Road => 0.19,
            Self::Animal => 0.2,
            Self::Wood => 0.3,
            Self::Person => 0.35,
            Self::Cattle | Self::Cart => 0.5,
            Self::Vehicle => 0.7,
            Self::Wall => 1.0,
        }
    }
}

/// One crash of a bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crash {
    /// What the bike ran into.
    pub obstacle: Obstacle,
    /// How fast the two came together, in metres per second. A wall that the bike only brushes
    /// counts less than one in front of it.
    pub closing: f32,
    /// How many clients are on the bike.
    pub clients: u8,
}

impl Crash {
    /// Speed, load and hardness together. A wall hit without a client is as strong as its speed.
    #[must_use]
    pub fn strength(&self) -> f32 {
        let load = 1.0 + CLIENT * f32::from(self.clients);
        self.closing.abs() * self.obstacle.hardness() * load
    }

    /// Whether this crash can break something.
    #[must_use]
    pub fn is_hard(&self) -> bool {
        self.strength() > HARMLESS
    }

    /// The parts that this crash breaks. All rolls are between 0 and 1: `roll` rounds their
    /// number up or down, and the parts with the lowest numbers in `order` break first.
    #[must_use]
    pub fn breaks(&self, roll: f32, order: [f32; Part::ALL.len()]) -> Broken {
        if !self.is_hard() {
            return Broken::default();
        }
        let parts = (self.strength() - HARMLESS) / ONE_MORE_PART;
        let count = parts as usize + usize::from(roll < parts.fract());
        let mut first = Part::ALL;
        first.sort_by(|&one, &other| order[one as usize].total_cmp(&order[other as usize]));
        first.into_iter().take(count).fold(Broken::default(), Broken::with)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::riding::TOP_SPEED;

    /// A driver who holds 30% of the throttle.
    const CAREFUL: f32 = 0.3 * TOP_SPEED;
    const ORDER: [f32; Part::ALL.len()] = [0.4, 0.1, 0.3, 0.2, 0.5, 0.9, 0.6, 0.8, 0.7, 1.0];

    fn crash(obstacle: Obstacle, closing: f32, clients: u8) -> Crash {
        Crash { obstacle, closing, clients }
    }

    /// How many parts break on average.
    fn parts(crash: Crash) -> f32 {
        let count = |roll: u8| crash.breaks(f32::from(roll) / 100.0, ORDER).parts().count();
        (0..100).map(count).sum::<usize>() as f32 / 100.0
    }

    #[test]
    fn a_faster_crash_breaks_more() {
        for obstacle in Obstacle::ALL {
            let slow = parts(crash(obstacle, TOP_SPEED, 1));
            let fast = parts(crash(obstacle, 2.0 * TOP_SPEED, 1));
            assert!(slow < fast, "{obstacle:?}: {slow}, then {fast}");
        }
    }

    #[test]
    fn each_client_makes_a_crash_worse() {
        for obstacle in Obstacle::ALL {
            let [alone, one, two] =
                [0, 1, 2].map(|clients| parts(crash(obstacle, 1.1 * TOP_SPEED, clients)));
            assert!(alone < one && one < two, "{obstacle:?}: {alone}, {one}, {two}");
        }
    }

    #[test]
    fn a_harder_obstacle_never_breaks_less() {
        let broken = Obstacle::ALL.map(|obstacle| parts(crash(obstacle, TOP_SPEED, 1)));
        assert!(broken.is_sorted(), "{broken:?}");
        assert!(broken[0] < broken[3] && broken[3] < broken[8], "{broken:?}");
    }

    #[test]
    fn a_wall_at_full_speed_wrecks_the_bike_and_a_pothole_rarely_breaks_one_part() {
        assert!(parts(crash(Obstacle::Wall, TOP_SPEED, 0)) > 2.0);
        assert!(parts(crash(Obstacle::Wall, TOP_SPEED, 1)) > 3.0);
        let pothole = parts(crash(Obstacle::Road, TOP_SPEED, 1));
        assert!(0.0 < pothole && pothole < 0.3, "{pothole}");
    }

    #[test]
    fn a_careful_driver_breaks_nothing_on_the_road() {
        for clients in 0..=2 {
            for obstacle in [Obstacle::Road, Obstacle::Animal, Obstacle::Wood, Obstacle::Person] {
                assert!(!crash(obstacle, CAREFUL, clients).is_hard(), "{obstacle:?}");
            }
            assert!(!crash(Obstacle::Bike, 2.0 * CAREFUL, clients).is_hard());
        }
    }

    #[test]
    fn someone_on_foot_costs_a_fast_driver_a_part() {
        let hit = |closing| parts(crash(Obstacle::Person, closing, 1));
        assert_eq!(hit(5.0), 0.0);
        assert!((0.5..1.5).contains(&hit(TOP_SPEED)), "{}", hit(TOP_SPEED));
        assert!(hit(crate::turbo::TOP_SPEED) > 3.0, "{}", hit(crate::turbo::TOP_SPEED));
    }

    #[test]
    fn nothing_breaks_more_parts_than_the_bike_has() {
        assert_eq!(crash(Obstacle::Wall, 1_000.0, 2).breaks(0.0, ORDER), Broken::ALL);
    }

    #[test]
    fn the_order_chooses_the_parts() {
        let two = crash(Obstacle::Wall, HARMLESS + 2.0 * ONE_MORE_PART, 0).breaks(0.5, ORDER);
        assert_eq!(two.parts().collect::<Vec<_>>(), [Part::Wheel, Part::Seat]);
    }
}
