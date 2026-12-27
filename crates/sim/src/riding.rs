//! How a moto-taxi rides. The player and the other riders share it, so nobody cheats.
//!
//! Speeds are in metres per second.

use crate::{slip, turbo};

/// The fastest any other rider goes: 50 km/h, the pace of a town. The player has no such limit.
pub const TOP_SPEED: f32 = 14.0;
/// What the player's throttle asks for when it is fully open: 144 km/h. On flat ground
/// [the air](Handling::air) stops the bike just before it.
pub const WIDE_OPEN: f32 = 40.0;
/// The engine gives all its power from this speed on. Faster, the same power pulls less hard.
const FULL_POWER: f32 = 20.0;
/// How sharply the last part of the throttle opens the engine. Up to about half of it, the bike keeps
/// the pace of a town.
const OPENS: i32 = 6;
/// The throttle that keeps the player's bike at the pace of a town, for the riders of the tests: they
/// turn, and brake for nobody.
pub const TOWN_THROTTLE: f32 = 0.72;
/// How fast a bike gains speed, or loses it under the brakes, in metres per second squared.
pub const ACCELERATION: f32 = 10.0;
/// How fast a bike slows down when the rider lets go of the throttle.
pub const COASTING: f32 = 4.0;
/// How hard dry ground rubs on a bike, as a share of its weight.
pub const RUBS: f32 = 0.5;
/// What the pull must beat before the bike gains any speed, in metres per second squared.
const RUBS_AWAY: f32 = RUBS * 9.81;
/// Share of its weight on a slope that the rider wins back with a lower gear.
const LOW_GEAR: f32 = 0.6;
/// The steepest bank of a brook, as a share. Every hill is less steep.
const STEEPEST_BANK: f32 = 0.65;
/// Share of the top speed that a bike reaches in reverse.
const REVERSE: f32 = 0.3;
/// The sharpest turn, in radians per second.
const TURN_RATE: f32 = 1.9;
/// Share of its push that a wheel keeps while it spins on ground without any grip.
const SPINS: f32 = 0.25;
/// Hands this fast turn the handlebar at once.
const AT_ONCE: f32 = 1_000.0;

/// How a bike answers its rider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handling {
    /// The fastest that an open throttle asks for, in metres per second.
    pub top_speed: f32,
    /// How fast a bike that stands still gains speed, in metres per second squared, before the
    /// ground rubs.
    pub acceleration: f32,
    /// The same at the pace of a town.
    pub last_acceleration: f32,
    /// What the ground rubs away of that pull, in metres per second squared.
    pub(crate) rubs: f32,
    /// How hard the air holds a bike back that is faster than the pace of a town, in metres per
    /// second squared for each squared metre per second. The pulls above count the air until then.
    pub air: f32,
    /// Where the gear that the player chose ends, in metres per second.
    pub(crate) gear_ends: f32,
    /// How fast it loses speed under the brakes, in metres per second squared.
    pub braking: f32,
    /// How fast it slows down when the rider lets go of the throttle.
    pub coasting: f32,
    /// The sharpest turn, in radians per second.
    pub turn_rate: f32,
    /// The strongest pull to the side in a turn, in metres per second squared: a fast bike turns
    /// wider.
    pub grip: f32,
    /// How fast the handlebar follows the player, in full turns to one side per second.
    pub hands: f32,
}

impl Handling {
    /// How every other rider rides. Their hands plan ahead, so they need no help.
    pub const OTHERS: Self = Self {
        top_speed: TOP_SPEED,
        acceleration: ACCELERATION,
        last_acceleration: ACCELERATION,
        rubs: RUBS_AWAY,
        air: 0.0,
        gear_ends: f32::MAX,
        braking: ACCELERATION,
        coasting: COASTING,
        turn_rate: TURN_RATE,
        grip: f32::MAX,
        hands: AT_ONCE,
    };

    /// How the player rides: a key is all or nothing, so the bike takes its time.
    /// On flat ground, nothing but the engine and the air limits the speed.
    pub const PLAYER: Self = Self {
        top_speed: WIDE_OPEN,
        acceleration: 8.0,
        last_acceleration: 6.5,
        air: 0.000_67,
        grip: 14.0,
        hands: 3.5,
        ..Self::OTHERS
    };

    /// The same bike that reaches only this share of its top speed.
    #[must_use]
    pub fn with_top_speed(self, share: f32) -> Self {
        Self { top_speed: self.top_speed * share, ..self }
    }

    /// The same bike with only this share of its grip.
    #[must_use]
    pub fn with_grip(self, share: f32) -> Self {
        Self { grip: self.grip * share, ..self }
    }

    /// The same bike that gains speed only this share as fast. The ground rubs as hard as before, so
    /// any share above nothing still moves the bike.
    #[must_use]
    pub fn with_pickup(self, share: f32) -> Self {
        let [acceleration, last_acceleration] = [self.acceleration, self.last_acceleration]
            .map(|pull| RUBS_AWAY + (pull - RUBS_AWAY) * share);
        Self { acceleration, last_acceleration, ..self }
    }

    /// The same bike on a hill that climbs this much for each metre. In a lower gear it pulls harder,
    /// so that even a tired engine starts there. Downhill, nothing changes: its weight does the work.
    #[must_use]
    pub fn uphill(self, steep: f32) -> Self {
        let more = LOW_GEAR * 9.81 * steep.clamp(0.0, STEEPEST_BANK);
        Self {
            acceleration: self.acceleration + more,
            last_acceleration: self.last_acceleration + more,
            ..self
        }
    }

    /// The same bike, for a driver whose hands are only this share as fast.
    #[must_use]
    pub fn with_hands(self, share: f32) -> Self {
        Self { hands: self.hands * share, ..self }
    }

    /// The same bike that turns only this share as sharply while it is slow.
    #[must_use]
    pub fn with_turning(self, share: f32) -> Self {
        Self { turn_rate: self.turn_rate * share, ..self }
    }

    /// The same bike with only this share of its braking.
    #[must_use]
    pub fn with_braking(self, share: f32) -> Self {
        Self { braking: self.braking * share, ..self }
    }

    /// The same bike with its turbo on.
    #[must_use]
    pub fn with_turbo(self) -> Self {
        Self {
            top_speed: self.top_speed * turbo::TOP_SPEED / WIDE_OPEN,
            acceleration: self.acceleration + turbo::PUSH,
            last_acceleration: self.last_acceleration + turbo::PUSH,
            ..self
        }
    }

    /// The same bike on ground that leaves it only this share of its `grip`: it speeds up, brakes
    /// and rolls out more slowly, and turns wider when it is fast.
    #[must_use]
    pub fn on_ground(self, grip: f32) -> Self {
        // The others turn as sharply as they like on dry ground, but wet ground holds them too.
        let sharpest = self.turn_rate * TOP_SPEED;
        let push = SPINS + (1.0 - SPINS) * grip;
        Self {
            acceleration: self.acceleration * push,
            last_acceleration: self.last_acceleration * push,
            rubs: self.rubs * grip,
            braking: self.braking * grip,
            coasting: self.coasting * grip,
            grip: if grip < slip::DRY { self.grip.min(sharpest) * grip } else { self.grip },
            ..self
        }
    }

    /// Next forward speed of a bike whose rider holds the throttle between -1 and 1. Only the
    /// other direction brakes: with less throttle, the bike coasts.
    #[must_use]
    pub fn next_speed(&self, current: f32, throttle: f32, seconds: f32) -> f32 {
        self.speed_towards(current, self.asked(throttle), throttle * current < 0.0, seconds)
    }

    /// The speed that this much throttle asks for. A little of it rides through a town.
    fn asked(&self, throttle: f32) -> f32 {
        let town = self.top_speed.min(TOP_SPEED);
        throttle * town + throttle.max(0.0).powi(OPENS) * (self.top_speed - town)
    }

    /// Next forward speed of a bike whose rider wants to go at `target`. Without the brakes, the
    /// bike only coasts down to it.
    #[must_use]
    pub fn speed_towards(&self, current: f32, target: f32, brakes: bool, seconds: f32) -> f32 {
        let target = target.clamp(-REVERSE * TOP_SPEED, self.top_speed.min(self.gear_ends));
        let slows_down = (target - current) * current < 0.0;
        let rate = match (slows_down, brakes) {
            (false, _) => self.acceleration_at(current),
            (true, true) => self.braking,
            (true, false) => self.coasting,
        };
        current + (target - current).clamp(-rate * seconds, rate * seconds)
    }

    fn acceleration_at(&self, speed: f32) -> f32 {
        let speed = speed.abs();
        let share = (speed / TOP_SPEED).min(1.0);
        let pull = self.acceleration + (self.last_acceleration - self.acceleration) * share;
        let air = self.air * (speed * speed - TOP_SPEED * TOP_SPEED).max(0.0);
        let power = FULL_POWER / speed.max(FULL_POWER);
        (self.rubs + (pull - self.rubs) * power - air).max(0.0)
    }

    /// How fast the bike turns, in radians per second. Left is positive, as for `steer`, which is
    /// between -1 and 1. A bike that stands still does not turn.
    #[must_use]
    pub fn turn_rate(&self, speed: f32, steer: f32) -> f32 {
        let sharpest = self.turn_rate * (speed / TOP_SPEED * 3.0).clamp(-1.0, 1.0);
        let widest = self.grip / speed.abs().max(1.0);
        steer * sharpest.clamp(-widest, widest)
    }

    /// Where the hands of the player are a moment later, on their way to `asked`.
    #[must_use]
    pub fn next_steer(&self, current: f32, asked: f32, seconds: f32) -> f32 {
        let reach = self.hands * seconds;
        // Not a sum, which would round: hands that get there are there.
        if (asked - current).abs() <= reach {
            asked
        } else {
            current + reach.copysign(asked - current)
        }
    }
}

/// [`Handling::next_speed`] of the other riders.
#[must_use]
pub fn next_speed(current: f32, throttle: f32, seconds: f32) -> f32 {
    Handling::OTHERS.next_speed(current, throttle, seconds)
}

/// [`Handling::speed_towards`] of the other riders.
#[must_use]
pub fn speed_towards(current: f32, target: f32, brakes: bool, seconds: f32) -> f32 {
    Handling::OTHERS.speed_towards(current, target, brakes, seconds)
}

/// [`Handling::turn_rate`] of the other riders.
#[must_use]
pub fn turn_rate(speed: f32, steer: f32) -> f32 {
    Handling::OTHERS.turn_rate(speed, steer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Hill;

    #[test]
    fn a_rider_who_wants_more_than_the_top_speed_does_not_get_it() {
        let speed = (0..1_000).fold(0.0, |speed, _| speed_towards(speed, 99.0, true, 0.1));
        assert_eq!(speed, TOP_SPEED);
    }

    #[test]
    fn a_bike_slows_down_more_gently_without_the_brakes() {
        assert!(next_speed(10.0, 0.0, 0.1) > speed_towards(10.0, 0.0, true, 0.1));
    }

    #[test]
    fn a_bike_that_stands_still_does_not_turn() {
        assert_eq!(turn_rate(0.0, 1.0), 0.0);
    }

    #[test]
    fn a_bike_in_reverse_turns_the_other_way() {
        assert!(turn_rate(5.0, 1.0) > 0.0 && turn_rate(-4.0, 1.0) < 0.0);
    }

    #[test]
    fn a_bike_in_reverse_also_stops_gently_without_the_brakes() {
        assert_eq!(next_speed(-4.0, 0.0, 0.1), -4.0 + COASTING * 0.1);
    }

    #[test]
    fn the_player_starts_slower_than_the_others_and_ends_up_much_faster() {
        let after = |handling: Handling, steps: u16| {
            (0..steps).fold(0.0, |speed, _| handling.next_speed(speed, 1.0, 0.1))
        };
        assert!(after(Handling::PLAYER, 10) < after(Handling::OTHERS, 10));
        assert!(after(Handling::PLAYER, 1_000) > 2.4 * TOP_SPEED);
    }

    /// The speed after so many seconds of open throttle on a road that rubs.
    fn on_a_road(bike: Handling, throttle: f32, seconds: u16) -> f32 {
        (0..64 * seconds).fold(0.0, |speed, _| {
            let next = bike.next_speed(speed, throttle, 1.0 / 64.0);
            (next - RUBS_AWAY / 64.0).max(0.0)
        })
    }

    #[test]
    fn the_engine_and_the_air_alone_decide_how_fast_the_player_goes() {
        let kmh = |seconds| 3.6 * on_a_road(Handling::PLAYER, 1.0, seconds);
        assert!((95.0..110.0).contains(&kmh(18)), "{} km/h", kmh(18));
        assert!((120.0..140.0).contains(&kmh(40)), "{} km/h", kmh(40));
        assert!(kmh(120) < 3.6 * WIDE_OPEN - 1.0, "only the throttle stops it: {}", kmh(120));
    }

    #[test]
    fn a_little_throttle_keeps_the_pace_of_a_town() {
        let speed = |throttle| on_a_road(Handling::PLAYER, throttle, 60);
        assert!(speed(0.36) < 0.4 * TOP_SPEED && speed(0.6) < 0.8 * TOP_SPEED);
        assert!(speed(0.9) > 1.5 * TOP_SPEED);
    }

    #[test]
    fn the_throttle_of_a_town_keeps_its_pace() {
        let pace = Handling::PLAYER.asked(TOWN_THROTTLE);
        assert!((0.95..1.0).contains(&(pace / TOP_SPEED)), "{pace} m/s");
    }

    #[test]
    fn a_tired_engine_is_far_slower_on_an_open_road() {
        let weak = on_a_road(Handling::PLAYER.with_pickup(0.55), 1.0, 120);
        assert!(weak < 0.9 * on_a_road(Handling::PLAYER, 1.0, 120), "{weak} m/s");
    }

    #[test]
    fn the_player_turns_wider_at_speed_and_as_sharply_as_the_others_when_slow() {
        let [player, others] = [Handling::PLAYER, Handling::OTHERS];
        assert_eq!(player.turn_rate(4.0, 1.0), others.turn_rate(4.0, 1.0));
        assert!(player.turn_rate(TOP_SPEED, 1.0) < 0.6 * others.turn_rate(TOP_SPEED, 1.0));
        assert!(player.turn_rate(TOP_SPEED, 0.5) < player.turn_rate(TOP_SPEED, 1.0));
    }

    #[test]
    fn a_weak_engine_still_beats_the_ground_at_any_speed() {
        let (whole, weak) = (Handling::PLAYER, Handling::PLAYER.with_pickup(0.55));
        for speed in [0.0, 5.0, 0.9 * TOP_SPEED] {
            let gains = |bike: Handling| bike.acceleration_at(speed) - RUBS_AWAY;
            assert!((gains(weak) - 0.55 * gains(whole)).abs() < 1e-4 && gains(weak) > 0.5);
        }
    }

    #[test]
    fn a_tired_engine_gains_speed_on_the_steepest_hill() {
        let steep = Hill::STEEPEST;
        for grip in [slip::DRY, 0.42] {
            let bike = Handling::PLAYER.with_pickup(0.55).uphill(steep).on_ground(grip);
            let left = bike.acceleration_at(0.0) - grip * RUBS_AWAY - 9.81 * steep;
            assert!(left > 0.5, "{left} m/s² at a grip of {grip}");
        }
        assert_eq!(Handling::PLAYER.uphill(-steep), Handling::PLAYER);
    }

    #[test]
    fn the_hands_of_the_player_take_a_moment_then_reach_what_is_asked() {
        assert!((Handling::PLAYER.next_steer(0.0, -1.0, 0.1) + 0.35).abs() < 1e-6);
        assert_eq!(Handling::PLAYER.next_steer(0.0, 0.7, 0.2), 0.7);
    }

    #[test]
    fn wet_ground_holds_the_player_and_the_others_less() {
        for dry in [Handling::PLAYER, Handling::OTHERS] {
            let wet = dry.on_ground(0.5);
            assert_eq!(wet.speed_towards(10.0, 0.0, true, 0.1), 10.0 - dry.braking * 0.05);
            assert!(wet.next_speed(5.0, 1.0, 0.1) < dry.next_speed(5.0, 1.0, 0.1));
            assert!(wet.turn_rate(TOP_SPEED, 1.0) < 0.6 * dry.turn_rate(TOP_SPEED, 1.0));
            assert_eq!(wet.turn_rate(1.0, 1.0), dry.turn_rate(1.0, 1.0));
        }
    }

    #[test]
    fn a_fast_bike_coasts_down_to_a_lower_throttle() {
        assert_eq!(Handling::PLAYER.next_speed(10.0, 0.3, 0.1), 10.0 - COASTING * 0.1);
    }
}
