//! Eight riders share a street: four from each end, with potholes, goats and a client.

use std::{collections::BTreeSet, thread};

use benskin_sim::{
    riding::{COASTING, Handling},
    slip,
    soil::Soil,
    traffic::{
        BOARDING, Choice, Hazard, HazardKind, Manner, NOTICE, OtherBike, Plea, ROAD_HALF_WIDTH,
        Rider, SEES, Side, Sight, Signals, chooses, steer_towards,
    },
};
use fastrand::Rng;

const STEP: f32 = 1.0 / 64.0;
const STREET: f32 = 300.0;
const BIKE_LENGTH: f32 = 1.9;
/// Closer than this to the side of another bike, a rider does not ride past it at speed.
const ROOM: f32 = 0.35;
/// The slowest rider needs about 60 s alone.
const TIME_LIMIT: f32 = 240.0;
/// Two bikes that are in each other's way for longer are stuck.
const STUCK: f32 = 10.0;

/// A bike on the street. `x` is across it, `along` goes from one end to the other, and `towards` is
/// 1 or -1 for the end the rider goes to.
struct Bike {
    rider: Rider,
    towards: f32,
    x: f32,
    along: f32,
    lean: f32,
    speed: f32,
    choice: Choice,
    since_choice: f32,
    touching: bool,
    shown: Shown,
}

/// How long each signal has been shown without a break.
#[derive(Default)]
struct Shown {
    left: f32,
    right: f32,
    arm_up: f32,
}

impl Shown {
    fn add(&mut self, signals: &Signals) {
        let points = |side| signals.arm_out == Some(side) || signals.head == Some(side);
        for (shown, now) in [
            (&mut self.left, points(Side::Left)),
            (&mut self.right, points(Side::Right)),
            (&mut self.arm_up, signals.arm_up),
        ] {
            *shown = if now { *shown + STEP } else { 0.0 };
        }
    }
}

struct Street {
    bikes: Vec<Bike>,
    hazards: Vec<(HazardKind, f32, f32)>,
    client: Option<f32>,
    boarded: f32,
    /// The share of the dry grip that is left.
    grip: f32,
}

/// What happened on one street.
#[derive(Debug, Default, PartialEq)]
struct Report {
    seconds: f32,
    longest_standoff: f32,
    touches: usize,
    arrived: usize,
    sudden: Vec<String>,
}

impl Street {
    fn new(seed: u64, grip: f32) -> Self {
        let mut rng = Rng::with_seed(seed);
        let bikes = (0..8u8).map(|index| {
            let towards = if index % 2 == 0 { 1.0 } else { -1.0 };
            let manner = Manner::ALL[rng.usize(0..Manner::ALL.len())];
            let mut rider = Rider::new(manner, rng.u64(..));
            rider.rides_on(grip);
            let start = f32::from(index / 2) * -25.0;
            Bike {
                x: rider.home() * towards,
                along: if towards > 0.0 { start } else { STREET - start },
                choice: Choice {
                    line: rider.home(),
                    speed: manner.pace(),
                    brakes: false,
                    signals: Signals::default(),
                },
                speed: manner.pace(),
                rider,
                towards,
                lean: 0.0,
                since_choice: 0.0,
                touching: false,
                shown: Shown::default(),
            }
        });
        let bikes = bikes.collect();
        let hazards = (1..18u8).map(|place| {
            let kind = match rng.u8(0..6) {
                0 => HazardKind::Goat,
                1 => HazardKind::Puddle,
                _ => HazardKind::Pothole,
            };
            (kind, rng.f32() * 6.0 - 3.0, f32::from(place) * 16.0 + rng.f32() * 8.0)
        });
        let hazards = hazards.collect();
        Self { bikes, hazards, client: Some(100.0 + rng.f32() * 100.0), boarded: 0.0, grip }
    }

    fn see(&self, index: usize) -> (Vec<Hazard>, Vec<OtherBike>, Option<f32>) {
        let me = &self.bikes[index];
        let ahead = |along: f32| (along - me.along) * me.towards;
        let hazards = self.hazards.iter().map(|&(kind, x, along)| Hazard {
            kind,
            across: x * me.towards,
            ahead: ahead(along),
            half_width: if kind == HazardKind::Puddle { 1.5 } else { 0.6 },
        });
        let others = self.bikes.iter().enumerate().filter(|&(other, _)| other != index);
        let bikes = others.map(|(_, other)| OtherBike {
            across: other.x * me.towards,
            ahead: ahead(other.along),
            half_width: other.rider.manner().half_width(),
            speed: other.speed * other.towards * me.towards,
            faces_me: other.towards != me.towards,
            plea: Plea { horn: false, headlamp: other.choice.signals.light },
            signals: other.choice.signals,
        });
        (
            hazards.filter(|hazard| hazard.ahead.abs() < SEES).collect(),
            bikes.filter(|bike| bike.ahead.abs() < SEES).collect(),
            self.client.map(ahead).filter(|ahead| ahead.abs() < SEES),
        )
    }

    fn choose(&mut self, index: usize, report: &mut Report) {
        let (hazards, bikes, client) = self.see(index);
        let me = &mut self.bikes[index];
        let sight = Sight {
            across: me.x * me.towards,
            speed: me.speed,
            hazards: &hazards,
            bikes: &bikes,
            client,
        };
        let choice = me.rider.choose(&sight, me.since_choice);
        me.since_choice = 0.0;
        let step = choice.line - me.choice.line;
        let shown = if step > 0.0 { me.shown.right } else { me.shown.left };
        let stays = choice.line == me.x * me.towards;
        if !stays && step != 0.0 && shown < NOTICE - 0.01 {
            report.sudden.push(format!("bike {index} leaves its line after {shown} s"));
        }
        me.choice = choice;
    }

    /// Whether this bike would push into another one.
    fn blocked(&self, index: usize, x: f32, along: f32) -> bool {
        let me = &self.bikes[index];
        self.bikes.iter().enumerate().filter(|&(other, _)| other != index).any(|(_, other)| {
            let width = me.rider.manner().half_width() + other.rider.manner().half_width();
            let gap = |x: f32, along: f32| {
                ((x - other.x).abs() - width).max((along - other.along).abs() - BIKE_LENGTH)
            };
            gap(x, along) < 0.0 && gap(x, along) < gap(me.x, me.along)
        })
    }

    fn ride(&mut self, index: usize, report: &mut Report) {
        let me = &self.bikes[index];
        let ride = Handling::OTHERS.on_ground(self.grip);
        let speed = ride.speed_towards(me.speed, me.choice.speed, me.choice.brakes, STEP);
        if me.speed.abs() - speed.abs() > COASTING * STEP + 1e-4 && me.shown.arm_up < NOTICE - 0.01
        {
            report.sudden.push(format!("bike {index} brakes after {} s", me.shown.arm_up));
        }
        let steer = steer_towards(me.choice.line, me.x * me.towards, me.lean, speed);
        let lean = (me.lean - ride.turn_rate(speed, steer) * STEP).clamp(-0.9, 0.9);
        let x = me.x + speed * lean * me.towards * STEP;
        let along = me.along + speed * (1.0 - lean * lean).sqrt() * me.towards * STEP;
        // A bike that touches another one slides along it.
        let free = [(x, along), (x, me.along), (me.x, along)]
            .into_iter()
            .position(|(x, along)| !self.blocked(index, x, along));
        let me = &mut self.bikes[index];
        me.lean = lean;
        me.since_choice += STEP;
        me.shown.add(&me.choice.signals);
        report.touches += usize::from(free != Some(0) && !me.touching);
        me.touching = free != Some(0);
        match free {
            Some(0) => (me.x, me.along, me.speed) = (x, along, speed),
            Some(1) => (me.x, me.speed) = (x, speed.clamp(-1.0, 1.0)),
            Some(2) => (me.along, me.speed) = (along, speed),
            _ => me.speed = 0.0,
        }
    }

    fn board(&mut self) {
        let Some(client) = self.client else { return };
        let stopped = |bike: &Bike| bike.speed.abs() < 0.1 && (bike.along - client).abs() < 8.0;
        if self.bikes.iter().any(stopped) {
            self.boarded += STEP;
        }
        if self.boarded > BOARDING {
            self.client = None;
        }
    }

    /// The pairs that face each other and are in each other's way, even when one of them moves to
    /// and fro.
    fn standoffs(&self) -> impl Iterator<Item = (usize, usize)> {
        let pairs = (0..self.bikes.len()).flat_map(|one| (0..one).map(move |other| (one, other)));
        pairs.filter(|&(one, other)| {
            let (one, other) = (&self.bikes[one], &self.bikes[other]);
            let width = one.rider.manner().half_width() + other.rider.manner().half_width();
            one.towards != other.towards
                && (0.0..10.0).contains(&((other.along - one.along) * one.towards))
                && (one.x - other.x).abs() < width + ROOM
        })
    }
}

fn cross(seed: u64, grip: f32) -> Report {
    let mut street = Street::new(seed, grip);
    let mut report = Report::default();
    let mut since = std::collections::BTreeMap::new();
    let riders = street.bikes.len();
    for step in 0u32.. {
        report.seconds += STEP;
        for (index, rider) in (0..riders).zip(0u32..) {
            if chooses(step, rider) {
                street.choose(index, &mut report);
            }
        }
        for index in 0..riders {
            street.ride(index, &mut report);
        }
        street.board();
        let now: BTreeSet<_> = street.standoffs().collect();
        since.retain(|pair, _| now.contains(pair));
        for pair in now {
            let seconds = since.entry(pair).or_insert(0.0);
            *seconds += STEP;
            report.longest_standoff = report.longest_standoff.max(*seconds);
        }
        let arrived = |bike: &&Bike| {
            if bike.towards > 0.0 { bike.along > STREET } else { bike.along < 0.0 }
        };
        report.arrived = street.bikes.iter().filter(arrived).count();
        if report.arrived == riders || report.seconds > TIME_LIMIT {
            break;
        }
    }
    report
}

/// 1,000 streets with this grip, four at a time.
fn crossings(grip: f32) -> Vec<Report> {
    thread::scope(|scope| {
        let workers = [0, 1, 2, 3].map(|part| {
            scope.spawn(move || {
                (0..250).map(|seed| cross(seed * 4 + part, grip)).collect::<Vec<_>>()
            })
        });
        workers.into_iter().flat_map(|worker| worker.join().unwrap_or_default()).collect()
    })
}

#[test]
fn a_thousand_streets_never_leave_two_bikes_stuck_face_to_face() {
    nobody_is_stuck(slip::DRY);
}

#[test]
fn a_thousand_soaked_streets_of_clay_never_do_either() {
    nobody_is_stuck(Soil::ValleyClay.soaked_grip());
}

fn nobody_is_stuck(grip: f32) {
    let reports = crossings(grip);
    assert_eq!(reports.len(), 1_000);
    let standoff = reports.iter().map(|report| report.longest_standoff).fold(0.0, f32::max);
    let longest = reports.iter().map(|report| report.seconds).fold(0.0, f32::max);
    let touches: usize = reports.iter().map(|report| report.touches).sum();
    println!("longest standoff {standoff} s, longest crossing {longest} s, {touches} touches");
    let sudden: Vec<_> = reports.iter().flat_map(|report| &report.sudden).take(5).collect();
    assert!(sudden.is_empty(), "sudden moves: {sudden:?}");
    let late = reports.iter().filter(|report| report.arrived < 8).count();
    assert_eq!(late, 0, "streets where a bike never arrives");
    // Everyone goes slower on wet ground, so they also need longer to make room.
    let stuck = STUCK / slip::careful_pace(grip);
    assert!(standoff < stuck, "two bikes face each other for {standoff} s");
}

#[test]
fn the_same_seed_gives_the_same_traffic() {
    assert_eq!(cross(5, slip::DRY), cross(5, slip::DRY));
    assert_ne!(cross(5, slip::DRY), cross(6, slip::DRY));
}

#[test]
fn the_road_is_wide_enough_for_two_mattresses() {
    assert!(4.0 * Manner::WithMattress.half_width() < 2.0 * ROAD_HALF_WIDTH);
}
