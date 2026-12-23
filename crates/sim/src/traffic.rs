//! What another moto-taxi rider sees, chooses and signals. Free of any engine.
//!
//! Every place is seen from the rider: `across` is measured from the middle of the road, with the
//! rider's own right positive, and `ahead` from the rider. So one rule serves both directions.
//! Lengths are in metres, times in seconds and speeds in metres per second.
//!
//! A rider never surprises anyone. They signal, wait for [`NOTICE`], and only then leave their
//! line or brake harder than a bike does without its brakes.

use fastrand::Rng;

use crate::riding::{ACCELERATION, COASTING, TOP_SPEED};

/// How long a signal shows before the move it announces.
pub const NOTICE: f32 = 0.7;
/// How long a rider stands still for a client who waves.
pub const BOARDING: f32 = 4.0;
/// Steps of the physics between two choices of one rider. At 64 steps per second, a rider chooses
/// about ten times per second.
pub const STEPS_PER_CHOICE: u32 = 6;

/// Half the width of the road that riders use, from its middle.
pub const ROAD_HALF_WIDTH: f32 = 3.25;

/// Whether this rider chooses at this step. Riders take turns, so few of them choose at once.
#[must_use]
pub fn chooses(step: u32, rider: u32) -> bool {
    step.wrapping_add(rider).is_multiple_of(STEPS_PER_CHOICE)
}

/// A side of the rider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The rider's left.
    Left,
    /// The rider's right.
    Right,
}

impl Side {
    fn of(move_right: f32) -> Self {
        if move_right > 0.0 { Self::Right } else { Self::Left }
    }
}

/// What the others can read on a rider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Signals {
    /// An arm held out: the rider goes to that side, around a hazard or to give way.
    pub arm_out: Option<Side>,
    /// An arm held up: the rider brakes.
    pub arm_up: bool,
    /// A turned head: the rider overtakes on that side.
    pub head: Option<Side>,
    /// A light: the rider keeps to their line and wants the other to give way.
    pub light: bool,
}

/// What a rider asks of the bike they face.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plea {
    /// The horn sounds.
    pub horn: bool,
    /// The headlamp flashes.
    pub headlamp: bool,
}

/// Whether a rider with this `roll` between 0 and 1 gives way to the bike they face. The horn and
/// the headlamp make it more likely, never sure.
#[must_use]
pub fn gives_way(plea: Plea, roll: f32) -> bool {
    false
}

/// What a rider carries, or how much of a hurry they are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manner {
    /// Three clients on one bike: slow.
    ThreeClients,
    /// A goat on the lap: slow.
    WithGoat,
    /// A mattress across the bike: the slowest, and wide.
    WithMattress,
    /// Nothing special.
    Ordinary,
    /// Late, so as fast as the bike goes.
    Hurried,
}

impl Manner {
    /// Every manner.
    pub const ALL: [Self; 5] =
        [Self::ThreeClients, Self::WithGoat, Self::WithMattress, Self::Ordinary, Self::Hurried];

    /// The speed the rider likes on a clear road.
    #[must_use]
    pub fn pace(self) -> f32 {
        TOP_SPEED
            * match self {
                Self::WithMattress => 0.35,
                Self::ThreeClients => 0.4,
                Self::WithGoat => 0.45,
                Self::Ordinary => 0.65,
                Self::Hurried => 1.0,
            }
    }

    /// Half the width of the bike and its load.
    #[must_use]
    pub fn half_width(self) -> f32 {
        match self {
            Self::WithMattress => 0.8,
            Self::WithGoat => 0.45,
            Self::ThreeClients | Self::Ordinary | Self::Hurried => 0.3,
        }
    }
}

/// What a rider avoids on the road.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardKind {
    /// It shakes the bike.
    Pothole,
    /// It takes the grip.
    Puddle,
    /// It walks, so the rider also slows down.
    Goat,
}

/// One hazard, as the rider sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hazard {
    /// What it is.
    pub kind: HazardKind,
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, ahead of the rider.
    pub ahead: f32,
    /// Half its width.
    pub half_width: f32,
}

/// Another bike, as the rider sees it. It can be the player's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OtherBike {
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, ahead of the rider. Negative when it is behind.
    pub ahead: f32,
    /// Half its width, with its load.
    pub half_width: f32,
    /// Its speed in the rider's direction. Negative when it comes closer from the front.
    pub speed: f32,
    /// Whether it points towards the rider's end of the road.
    pub faces_me: bool,
    /// What its rider asks for.
    pub plea: Plea,
}

/// Everything a rider knows when they choose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight<'a> {
    /// Where the rider is, across the road.
    pub across: f32,
    /// The rider's forward speed.
    pub speed: f32,
    /// The hazards nearby.
    pub hazards: &'a [Hazard],
    /// The other bikes nearby.
    pub bikes: &'a [OtherBike],
    /// How far ahead a client waves, if one does. Negative when the client is behind.
    pub client: Option<f32>,
}

/// What a rider does until their next choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// The line to ride on, across the road.
    pub line: f32,
    /// The speed to go at. Negative to back away.
    pub speed: f32,
    /// What the others see.
    pub signals: Signals,
}

/// How far to turn the handlebars to reach a line: between -1 and 1, with left positive.
///
/// `lean` is the share of the bike's direction that points to the rider's right.
#[must_use]
pub fn steer_towards(line: f32, across: f32, lean: f32, speed: f32) -> f32 {
    0.0
}

/// Someone else who rides a moto-taxi.
#[derive(Debug, Clone)]
pub struct Rider {
    rng: Rng,
    manner: Manner,
    home: f32,
}

impl Rider {
    /// A rider from a seed. The same seed and the same sights always give the same choices.
    #[must_use]
    pub fn new(manner: Manner, seed: u64) -> Self {
        Self { rng: Rng::with_seed(seed), manner, home: 0.0 }
    }

    /// The line the rider likes on a clear road.
    #[must_use]
    pub fn home(&self) -> f32 {
        self.home
    }

    /// What the rider carries.
    #[must_use]
    pub fn manner(&self) -> Manner {
        self.manner
    }

    /// Chooses what to do next. `seconds` is the time since the last choice.
    pub fn choose(&mut self, sight: &Sight, seconds: f32) -> Choice {
        Choice { line: self.home, speed: self.manner.pace(), signals: Signals::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Time between two choices.
    const BEAT: f32 = 0.1;
    const HORN: Plea = Plea { horn: true, headlamp: false };
    const HEADLAMP: Plea = Plea { horn: false, headlamp: true };
    const BOTH: Plea = Plea { horn: true, headlamp: true };

    /// What stands or moves on the road, seen from where the rider starts.
    #[derive(Default, Clone)]
    struct Scene {
        hazards: Vec<Hazard>,
        bikes: Vec<OtherBike>,
        client: Option<f32>,
    }

    /// One moment of a ride, after the choice.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Moment {
        across: f32,
        along: f32,
        speed: f32,
        choice: Choice,
    }

    /// Rides straight at the chosen line, without the handling of a real bike. The other bikes keep
    /// their speed.
    fn ride(rider: &mut Rider, scene: &Scene, seconds: f32) -> Vec<Moment> {
        let (mut across, mut along, mut speed) = (rider.home(), 0.0, rider.manner().pace());
        let beats = (seconds / BEAT) as u16;
        (0..beats)
            .map(|beat| {
                let time = f32::from(beat) * BEAT;
                let seen = |ahead: f32| ahead - along;
                let hazards: Vec<_> =
                    scene.hazards.iter().map(|h| Hazard { ahead: seen(h.ahead), ..*h }).collect();
                let bikes: Vec<_> = scene
                    .bikes
                    .iter()
                    .map(|b| OtherBike { ahead: seen(b.ahead + b.speed * time), ..*b })
                    .collect();
                let sight = Sight {
                    across,
                    speed,
                    hazards: &hazards,
                    bikes: &bikes,
                    client: scene.client.map(seen),
                };
                let choice = rider.choose(&sight, BEAT);
                across += (choice.line - across).clamp(-0.3, 0.3);
                speed = crate::riding::speed_towards(speed, choice.speed, BEAT);
                along += speed * BEAT;
                Moment { across, along, speed, choice }
            })
            .collect()
    }

    fn pothole(across: f32, ahead: f32) -> Hazard {
        Hazard { kind: HazardKind::Pothole, across, ahead, half_width: 0.6 }
    }

    fn goat(across: f32, ahead: f32) -> Hazard {
        Hazard { kind: HazardKind::Goat, across, ahead, half_width: 0.5 }
    }

    fn bike(across: f32, ahead: f32, speed: f32) -> OtherBike {
        OtherBike {
            across,
            ahead,
            half_width: 0.3,
            speed,
            faces_me: speed < 0.0,
            plea: Plea::default(),
        }
    }

    /// Bikes side by side over the whole road.
    fn wall(ahead: f32, speed: f32) -> Vec<OtherBike> {
        (-3..=3i8).map(|across| bike(f32::from(across), ahead, speed)).collect()
    }

    /// A crowded road, drawn from a seed.
    fn crowded(seed: u64) -> Scene {
        let mut rng = Rng::with_seed(seed);
        let mut across = || rng.f32() * 6.0 - 3.0;
        let mut scene = Scene::default();
        for place in 1..=6u8 {
            let ahead = f32::from(place) * 25.0;
            scene.hazards.push(if place % 3 == 0 {
                goat(across(), ahead)
            } else {
                pothole(across(), ahead)
            });
            scene.bikes.push(bike(across(), ahead + 10.0, -6.0));
            scene.bikes.push(bike(across(), ahead - 5.0, 4.0));
        }
        scene.client = (seed % 2 == 0).then_some(90.0);
        scene
    }

    fn crowded_rides() -> impl Iterator<Item = Vec<Moment>> {
        (0..200u64).map(|seed| {
            let manner = Manner::ALL[(seed % 5) as usize];
            ride(&mut Rider::new(manner, seed), &crowded(seed), 20.0)
        })
    }

    /// How long a signal has been shown without a break, before each moment.
    fn shown_for(ride: &[Moment], shows: impl Fn(&Signals) -> bool) -> Vec<f32> {
        let mut shown = 0.0;
        ride.iter()
            .map(|moment| {
                let before = shown;
                shown = if shows(&moment.choice.signals) { shown + BEAT } else { 0.0 };
                before
            })
            .collect()
    }

    fn points_to(signals: &Signals, side: Side) -> bool {
        signals.arm_out == Some(side) || signals.head == Some(side)
    }

    #[test]
    fn the_same_seed_makes_the_same_choices() {
        let choices = |seed| ride(&mut Rider::new(Manner::Ordinary, seed), &crowded(3), 20.0);
        assert_eq!(choices(7), choices(7));
        assert_ne!(choices(7), choices(8));
    }

    #[test]
    fn a_rider_never_leaves_their_line_without_a_clue() {
        let mut moves = 0;
        for ride in crowded_rides() {
            for side in [Side::Left, Side::Right] {
                let shown = shown_for(&ride, |signals| points_to(signals, side));
                for (pair, shown) in ride.windows(2).zip(&shown[1..]) {
                    let step = pair[1].choice.line - pair[0].choice.line;
                    if step != 0.0 && Side::of(step) == side {
                        moves += 1;
                        assert!(*shown > NOTICE - 0.01, "a clue of {shown} s before {pair:?}");
                    }
                }
            }
        }
        assert!(moves > 200, "only {moves} moves");
    }

    #[test]
    fn a_rider_never_brakes_hard_without_a_clue() {
        let mut brakes = 0;
        for ride in crowded_rides() {
            let shown = shown_for(&ride, |signals| signals.arm_up);
            for (pair, shown) in ride.windows(2).zip(&shown[1..]) {
                if pair[0].speed - pair[1].speed > COASTING * BEAT + 0.01 {
                    brakes += 1;
                    assert!(*shown > NOTICE - 0.01, "a clue of {shown} s before {pair:?}");
                }
            }
        }
        assert!(brakes > 200, "only {brakes} brakes");
    }

    #[test]
    fn a_rider_goes_around_a_pothole_with_an_arm_out() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let scene = Scene { hazards: vec![pothole(rider.home(), 60.0)], ..Scene::default() };
            let ride = ride(&mut rider, &scene, 12.0);
            let passing = ride.iter().find(|moment| moment.along >= 60.0).unwrap();
            assert!(
                (passing.across - scene.hazards[0].across).abs() > 0.6,
                "seed {seed}: {passing:?}"
            );
            assert!(ride.iter().any(|moment| moment.choice.signals.arm_out.is_some()));
        }
    }

    #[test]
    fn a_rider_slows_down_for_a_goat() {
        let mut rider = Rider::new(Manner::Hurried, 1);
        let scene = Scene { hazards: vec![goat(rider.home(), 80.0)], ..Scene::default() };
        let ride = ride(&mut rider, &scene, 12.0);
        let passing = ride.iter().find(|moment| moment.along >= 79.0).unwrap();
        assert!(passing.speed < TOP_SPEED / 2.0, "{passing:?}");
    }

    #[test]
    fn a_hurried_rider_turns_their_head_then_overtakes_on_the_free_side() {
        for (blocked, free) in [(1.0, Side::Left), (-1.0, Side::Right)] {
            let mut rider = Rider::new(Manner::Hurried, 1);
            let home = rider.home();
            let mut scene = Scene { bikes: vec![bike(home, 50.0, 5.0)], ..Scene::default() };
            for further in 1..=6u8 {
                let across = home + blocked * f32::from(further);
                scene.bikes.push(bike(across, 50.0, 5.0));
            }
            let ride = ride(&mut rider, &scene, 15.0);
            let heads: Vec<_> = ride.iter().filter_map(|m| m.choice.signals.head).collect();
            assert_eq!(heads.first(), Some(&free));
            assert!(ride.last().unwrap().along > 50.0 + 15.0 * 5.0, "still behind");
        }
    }

    #[test]
    fn a_rider_without_room_follows_the_slower_bike() {
        let mut rider = Rider::new(Manner::Hurried, 1);
        let ride = ride(&mut rider, &Scene { bikes: wall(50.0, 5.0), ..Scene::default() }, 30.0);
        let last = ride.last().unwrap();
        let gap = 50.0 + 30.0 * 5.0 - last.along;
        assert!((2.0..12.0).contains(&gap), "{gap} m behind");
        assert!((last.speed - 5.0).abs() < 1.0, "{last:?}");
    }

    #[test]
    fn every_rider_stops_for_a_client_then_goes_on() {
        for (manner, seed) in Manner::ALL.into_iter().zip(0..) {
            let mut rider = Rider::new(manner, seed);
            let ride = ride(&mut rider, &Scene { client: Some(60.0), ..Scene::default() }, 40.0);
            let still: Vec<_> = ride.iter().filter(|moment| moment.speed.abs() < 0.1).collect();
            let waited = still.len() as f32 * BEAT;
            assert!((BOARDING - 0.5..BOARDING + 1.5).contains(&waited), "{manner:?}: {waited} s");
            assert!((still[0].along - 60.0).abs() < 6.0, "{manner:?} stops at {}", still[0].along);
            assert!(ride.last().unwrap().along > 80.0, "{manner:?} never leaves");
        }
    }

    #[test]
    fn a_rider_signals_as_soon_as_a_client_waves() {
        let mut rider = Rider::new(Manner::Ordinary, 1);
        let ride = ride(&mut rider, &Scene { client: Some(10.0), ..Scene::default() }, 0.1);
        assert!(ride[0].choice.signals.arm_up);
    }

    #[test]
    fn the_horn_and_the_headlamp_each_make_giving_way_more_likely() {
        let chance =
            |plea| (0..100u8).filter(|&roll| gives_way(plea, f32::from(roll) / 100.0)).count();
        assert!(chance(Plea::default()) > 0);
        assert!(chance(HORN) > chance(Plea::default()));
        assert!(chance(HEADLAMP) > chance(Plea::default()));
        assert!(chance(BOTH) > chance(HORN).max(chance(HEADLAMP)));
    }

    #[test]
    fn nothing_makes_giving_way_sure() {
        assert!(!gives_way(BOTH, 0.99));
    }

    /// The first moments of a meeting on the rider's own line, one for each of 200 riders.
    fn meetings(plea: Plea) -> impl Iterator<Item = (f32, Moment)> {
        (0..200).map(move |seed| {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let home = rider.home();
            let scene = Scene {
                bikes: vec![OtherBike { plea, ..bike(home, 36.0, -5.0) }],
                ..Scene::default()
            };
            (home, *ride(&mut rider, &scene, 1.0).last().unwrap())
        })
    }

    fn holding(plea: Plea) -> usize {
        meetings(plea).filter(|(_, moment)| moment.choice.signals.light).count()
    }

    #[test]
    fn a_rider_who_keeps_their_line_shows_a_light() {
        for (home, moment) in meetings(Plea::default()) {
            let signals = moment.choice.signals;
            assert!(signals.light != signals.arm_out.is_some(), "{moment:?} from {home}");
        }
    }

    #[test]
    fn some_riders_give_way_and_some_do_not() {
        assert!((20..180).contains(&holding(Plea::default())), "{}", holding(Plea::default()));
    }

    #[test]
    fn more_riders_give_way_to_a_horn_but_not_all() {
        assert!((1..holding(Plea::default())).contains(&holding(HORN)), "{}", holding(HORN));
    }

    #[test]
    fn a_rider_stops_before_a_bike_that_blocks_the_whole_road() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Hurried, seed);
            let bikes = wall(80.0, 0.0).into_iter().map(|b| OtherBike { faces_me: true, ..b });
            let ride =
                ride(&mut rider, &Scene { bikes: bikes.collect(), ..Scene::default() }, 15.0);
            let furthest = ride.iter().map(|moment| moment.along).fold(0.0, f32::max);
            assert!(furthest < 80.0 - 2.0, "seed {seed} rides to {furthest}");
        }
    }

    #[test]
    fn a_rider_ends_up_going_around_a_bike_that_never_moves() {
        for seed in 0..200 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let other = OtherBike { faces_me: true, ..bike(rider.home(), 50.0, 0.0) };
            let ride = ride(&mut rider, &Scene { bikes: vec![other], ..Scene::default() }, 25.0);
            assert!(ride.last().unwrap().along > 60.0, "seed {seed} is stuck");
            let through = ride.iter().find(|moment| {
                (moment.along - 50.0).abs() < 1.5 && (moment.across - other.across).abs() < 0.6
            });
            assert_eq!(through, None, "seed {seed} rides through the bike");
        }
    }

    #[test]
    fn a_loaded_bike_is_slower_and_a_hurried_one_never_beats_the_player() {
        for loaded in [Manner::ThreeClients, Manner::WithGoat, Manner::WithMattress] {
            assert!(loaded.pace() < Manner::Ordinary.pace());
        }
        assert!(Manner::Ordinary.pace() < Manner::Hurried.pace());
        assert!(Manner::Hurried.pace() <= TOP_SPEED);
    }

    #[test]
    fn eight_riders_never_choose_more_than_two_at_a_time() {
        for step in (0..64).chain(u32::MAX - 64..=u32::MAX) {
            assert!((0..8).filter(|&rider| chooses(step, rider)).count() <= 2);
        }
    }

    #[test]
    fn a_rider_chooses_about_ten_times_a_second() {
        for rider in 0..8 {
            let choices = (0..64).filter(|&step| chooses(step, rider)).count();
            assert!((10..=11).contains(&choices), "{choices}");
        }
    }

    #[test]
    fn steering_turns_towards_the_line_forwards_and_in_reverse() {
        assert!(steer_towards(1.0, 0.0, 0.0, 8.0) < 0.0, "the line is on the right");
        assert!(steer_towards(-1.0, 0.0, 0.0, 8.0) > 0.0, "the line is on the left");
        assert!(
            steer_towards(1.0, 0.0, 0.0, -3.0) > 0.0,
            "in reverse, the bike turns the other way"
        );
    }
}
