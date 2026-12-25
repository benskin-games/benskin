//! Someone else who rides a moto-taxi, and who gives way when two of them meet.

use fastrand::Rng;

use super::{Choice, Manner, NOTICE, OtherBike, Plea, READABLE, Side, Sight, Signals, gives_way};
use crate::slip;

mod line;
mod speed;

/// How far ahead a rider plans for hazards and slower bikes.
const LOOKS_AHEAD: f32 = 30.0;
/// How long before two bikes meet a rider starts to care.
const MEETS_WITHIN: f32 = 3.0;
/// Closer than this, two bikes are about to meet, however slow they are.
const FACE_TO_FACE: f32 = 9.0;
/// Distance a rider keeps to a bike they follow, from middle to middle.
const FOLLOWS_AT: f32 = 3.5;
/// Room a rider leaves beside another bike.
const ROOM: f32 = 0.35;
/// How long before a rider asks themselves again whether to give way.
const SECOND_THOUGHTS: f32 = 1.0;
/// How long two bikes are in each other's way before both make way.
pub(super) const STUBBORN_FOR: f32 = 3.0;

/// How far to turn the handlebars to reach a line: between -1 and 1, with left positive.
///
/// `lean` is the share of the bike's direction that points to the rider's right.
#[must_use]
pub fn steer_towards(line: f32, across: f32, lean: f32, speed: f32) -> f32 {
    let steepest = (3.0 / speed.abs().max(0.1)).clamp(0.15, 0.6);
    // In reverse, the bike goes to the side its back points to.
    let forwards = if speed < 0.0 { -1.0 } else { 1.0 };
    let wanted = ((line - across) * 0.9).clamp(-steepest, steepest) * forwards;
    ((lean - wanted) * 4.0 * forwards).clamp(-1.0, 1.0)
}

/// What a rider made up their mind about, when they face another bike.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meeting {
    yields: bool,
    plea: Plea,
    /// Time since the last decision.
    decided: f32,
    /// Time spent face to face, even when a bike moves to and fro.
    blocked: f32,
}

/// What a rider does about a client who waves.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Boarding {
    Riding,
    Waiting(f32),
    Done,
}

/// A move to another line that the rider announces.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Move {
    side: Side,
    overtakes: bool,
    shown: f32,
}

/// Someone else who rides a moto-taxi.
#[derive(Debug, Clone)]
pub struct Rider {
    rng: Rng,
    manner: Manner,
    home: f32,
    /// Room left beside a hazard. A rider who misjudges it clips the edge.
    care: f32,
    line: f32,
    leaving: Option<Move>,
    /// How long the arm has been up.
    braking: Option<f32>,
    meeting: Option<Meeting>,
    backs_away: bool,
    boarding: Boarding,
    /// The share of the dry grip that is left on the ground.
    grip: f32,
    /// How easily the rider cuts in: from 0, at once, to 1.
    temper: f32,
    cuts_in: bool,
    /// How long a crash near the road still makes the rider careful.
    careful: f32,
}

impl Rider {
    /// A rider from a seed. The same seed and the same sights always give the same choices.
    #[must_use]
    pub fn new(manner: Manner, seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed);
        let home = rng.f32() * 2.0 - 0.5;
        let care = rng.f32() * 0.5 - 0.1;
        Self {
            rng,
            manner,
            home,
            care,
            line: home,
            leaving: None,
            braking: None,
            meeting: None,
            backs_away: false,
            boarding: Boarding::Riding,
            grip: slip::DRY,
            // A source of its own, so that the rider rides as before.
            temper: Rng::with_seed(!seed).f32(),
            cuts_in: false,
            careful: 0.0,
        }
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

    /// Tells the rider how much of the dry grip is left. With less, they go slower and brake
    /// sooner.
    pub fn rides_on(&mut self, grip: f32) {
        self.grip = grip;
    }

    /// Tells the rider about a crash that they heard. They go slower for so many `seconds`, to see
    /// what happened.
    pub fn hears(&mut self, seconds: f32) {
        self.careful = self.careful.max(seconds);
    }

    /// Chooses what to do next. `seconds` is the time since the last choice.
    pub fn choose(&mut self, sight: &Sight, seconds: f32) -> Choice {
        self.careful = (self.careful - seconds).max(0.0);
        self.meet(sight, seconds);
        self.pick_line(sight, seconds);
        let speed = self.pick_speed(sight, seconds);
        let moving = self.leaving;
        Choice {
            line: self.line,
            speed,
            brakes: self.brakes(),
            signals: Signals {
                arm_out: moving.filter(|to| !to.overtakes).map(|to| to.side),
                arm_up: self.braking.is_some(),
                head: moving.filter(|to| to.overtakes).map(|to| to.side),
                light: moving.is_none() && self.meeting.is_some_and(|meeting| !meeting.yields),
            },
        }
    }

    /// Whether the client who waved is on the bike now.
    #[must_use]
    pub fn took_the_client(&self) -> bool {
        self.boarding == Boarding::Done
    }

    /// Whether the rider has stopped and bargains with a client.
    #[must_use]
    pub fn bargains(&self) -> bool {
        matches!(self.boarding, Boarding::Waiting(_))
    }

    /// How easily the rider cuts in on someone else, from 0, at once, to 1.
    #[must_use]
    pub fn temper(&self) -> f32 {
        self.temper
    }

    /// Tells the rider to talk a client over in half the time, or to take all of it.
    pub fn cut_in(&mut self, cuts_in: bool) {
        self.cuts_in = cuts_in;
    }

    fn brakes(&self) -> bool {
        self.braking.is_some_and(|shown| shown >= NOTICE)
    }

    fn yields(&self) -> bool {
        self.meeting.is_some_and(|meeting| meeting.yields)
    }

    /// Whether this rider and another one have been in each other's way for too long.
    fn jammed(&self) -> bool {
        self.meeting.is_some_and(|meeting| meeting.blocked > STUBBORN_FOR)
    }

    fn touches(&self, line: f32, bike: &OtherBike) -> bool {
        (line - bike.across).abs() < self.manner.half_width() + bike.half_width + ROOM
    }

    /// Whether the way from one line to another passes through the other bike.
    fn sweeps(&self, from: f32, to: f32, bike: &OtherBike) -> bool {
        self.touches(bike.across.clamp(from.min(to), from.max(to)), bike)
    }

    /// Whether the other bike is in the way, on the rider's line or on the way to it.
    fn in_the_way(&self, sight: &Sight, bike: &OtherBike) -> bool {
        self.sweeps(sight.across, self.line, bike)
    }

    /// Decides who gives way to a bike from the front, and thinks again when it does not move.
    fn meet(&mut self, sight: &Sight, seconds: f32) {
        let mut coming = sight.bikes.iter().filter(|bike| comes_soon(sight, bike)).peekable();
        if coming.peek().is_none() {
            self.meeting = None;
            self.backs_away = false;
            return;
        }
        let nearest = coming
            .filter(|bike| self.in_the_way(sight, bike))
            .min_by(|one, other| one.ahead.total_cmp(&other.ahead));
        let Some(nearest) = nearest else {
            // The rider keeps their decision until the other bikes have passed, or they would go
            // back in front of them.
            if let Some(meeting) = &mut self.meeting {
                meeting.blocked = 0.0;
            }
            return;
        };
        let before = self.meeting;
        let face_to_face = (0.0..FACE_TO_FACE).contains(&nearest.ahead);
        let blocked = match before {
            Some(meeting) if face_to_face => meeting.blocked + seconds,
            _ => 0.0,
        };
        let decided = before.map_or(0.0, |meeting| meeting.decided + seconds);
        let makes_way = nearest.signals.arm_out.is_some();
        let jammed = blocked > STUBBORN_FOR;
        let think = match before {
            None => true,
            Some(meeting) if jammed => !meeting.yields,
            Some(meeting) if meeting.yields => {
                let committed = self.leaving.is_some_and(|to| to.shown >= NOTICE);
                makes_way && !committed && self.rng.bool()
            }
            Some(meeting) => decided >= SECOND_THOUGHTS || meeting.plea != nearest.plea,
        };
        self.meeting = Some(if think {
            let persuaded = gives_way(nearest.plea, self.rng.f32());
            // Two bikes that both make way would meet again on the other side.
            let yields = jammed || (persuaded && !makes_way);
            Meeting { yields, plea: nearest.plea, decided: 0.0, blocked }
        } else {
            Meeting { yields: self.yields(), plea: nearest.plea, decided, blocked }
        });
    }

    /// Whether the arm or the head has to show its side a little longer, or nobody could read it.
    /// A light replaces it at once: the rider just decided to keep their line.
    fn holds_the_arm(&mut self, seconds: f32) -> bool {
        if self.meeting.is_some_and(|meeting| !meeting.yields) {
            return false;
        }
        match &mut self.leaving {
            Some(to) if to.shown < READABLE => {
                to.shown += seconds;
                true
            }
            _ => false,
        }
    }
}

/// Whether a bike from the front is about to meet the rider.
fn comes_soon(sight: &Sight, bike: &OtherBike) -> bool {
    let closing = sight.speed - bike.speed;
    let near = bike.ahead < FACE_TO_FACE || bike.ahead < closing * MEETS_WITHIN;
    bike.faces_me && bike.ahead > -1.0 && near
}
