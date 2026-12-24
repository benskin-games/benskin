//! What another moto-taxi rider sees, chooses and signals. Free of any engine.
//!
//! Every place is seen from the rider: `across` is measured from the middle of the road, with the
//! rider's own right positive, and `ahead` from the rider. So one rule serves both directions.
//! Lengths are in metres, times in seconds and speeds in metres per second.
//!
//! A rider never surprises anyone. They signal, wait for [`NOTICE`], and only then leave their
//! line or brake harder than a bike does without its brakes.

use fastrand::Rng;

use crate::riding::TOP_SPEED;

/// How long a signal shows before the move it announces.
pub const NOTICE: f32 = 0.7;
/// The shortest time a rider holds an arm, or the others could not read it. Only the light replaces
/// an arm sooner.
pub const READABLE: f32 = 0.5;
/// How long a rider stands still for a client who waves.
pub const BOARDING: f32 = 4.0;
/// Steps of the physics between two choices of one rider. At 64 steps per second, a rider chooses
/// about ten times per second.
pub const STEPS_PER_CHOICE: u32 = 6;

/// Half the width of the road. No part of a rider or of a load goes beyond it.
pub const ROAD_HALF_WIDTH: f32 = 4.0;

/// How far beside the road people wait, in metres.
pub(crate) const BESIDE_THE_ROAD: f32 = 0.8;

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
    /// An arm held up: the rider brakes, or backs away.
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
    let horn = if plea.horn { 0.2 } else { 0.0 };
    let headlamp = if plea.headlamp { 0.15 } else { 0.0 };
    roll < 0.55 + horn + headlamp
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

/// Where someone waits for a moto-taxi, beside a road that is `length` long. The first number is
/// across the road, from its middle, and the second along it, from its start. `turn` counts the
/// people who waited there before.
#[must_use]
pub fn waiting_place(seed: u64, turn: u32, length: f32) -> (f32, f32) {
    let mut rng = Rng::with_seed(seed ^ u64::from(turn).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let side = if rng.bool() { 1.0 } else { -1.0 };
    (side * (ROAD_HALF_WIDTH + BESIDE_THE_ROAD), rng.f32() * length)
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
    /// Someone who crosses. The rider slows down as for a goat.
    Person,
    /// A herd or a handcart: nobody pushes it aside, so the rider stops until it has passed.
    Block,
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
    /// What its rider announces.
    pub signals: Signals,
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
    /// Whether the rider brakes to get there. Without the brakes, the bike only coasts.
    pub brakes: bool,
    /// What the others see.
    pub signals: Signals,
}

/// How far a rider sees along the road, in both directions.
pub const SEES: f32 = 60.0;
/// How far ahead a rider plans for hazards and slower bikes.
const LOOKS_AHEAD: f32 = 30.0;
/// How long before two bikes meet a rider starts to care.
const MEETS_WITHIN: f32 = 3.0;
/// How long before two bikes meet a rider no longer moves into the way of the other.
const TOO_LATE: f32 = 2.0;
/// Closer than this, two bikes are about to meet, however slow they are.
const FACE_TO_FACE: f32 = 9.0;
/// Distance a rider keeps to a bike they face, from middle to middle. It leaves room to turn.
const STANDOFF: f32 = 6.0;
/// Closer than this to a bike they face, a rider who gives way backs away first.
const TOO_CLOSE: f32 = 3.2;
/// Distance a rider keeps to a bike they follow, from middle to middle.
const FOLLOWS_AT: f32 = 3.5;
/// Room a rider leaves beside another bike.
const ROOM: f32 = 0.35;
/// How long before a rider asks themselves again whether to give way.
const SECOND_THOUGHTS: f32 = 1.0;
/// How long two bikes are in each other's way before both make way.
const STUBBORN_FOR: f32 = 3.0;
/// How far behind and how far ahead a client can be for a rider to stop for them.
pub const SEES_CLIENT: (f32, f32) = (-5.0, 24.0);
/// How hard a rider brakes when they plan a stop.
const PLANNED_BRAKING: f32 = 6.0;
/// Speed past a goat, as a share of the top speed.
const PAST_A_GOAT: f32 = 0.3;
/// Distance a rider keeps to a herd or a handcart, from middle to middle.
const WAITS_AT: f32 = 4.0;
/// Closer than this, the herd is already beside the rider, who goes on.
const BESIDE_A_BLOCK: f32 = 1.5;
/// Room a rider leaves beside a herd or a handcart, which moves across the road.
const ROOM_FOR_A_BLOCK: f32 = 2.5;
/// Speed at which a rider squeezes past a bike they give way to.
const CREEPING: f32 = 2.5;
/// Speed at which a rider backs away.
const BACKING: f32 = -2.0;
/// Slower than this, a bike stands still.
const STILL: f32 = 0.3;

/// Distance between two lines a rider compares.
const LINE_STEP: f32 = 0.5;
/// How much better another line must be before a rider bothers.
const WORTH_MOVING: f32 = 0.4;
/// What each thing in the way of a line costs. The rider takes the line with the lowest sum.
mod cost {
    /// Moving across the road, per metre.
    pub const MOVE: f32 = 0.3;
    /// Being away from the favourite line, per metre.
    pub const AWAY: f32 = 0.15;
    /// Passing the other bike on the left, against the habit of the road.
    pub const LEFT: f32 = 0.5;
    /// Going to the side where the other bike goes too. Worse than a pothole.
    pub const SAME_SIDE: f32 = 4.0;
    pub const PUDDLE: f32 = 1.2;
    pub const SHAKE: f32 = 3.0;
    /// A slower bike ahead.
    pub const WAIT: f32 = 1.6;
    /// A bike from the front, for a rider who does not give way.
    pub const RISK: f32 = 1.0;
    /// The same, for a rider who gives way.
    pub const YIELD: f32 = 8.0;
    /// A bike alongside.
    pub const TOUCH: f32 = 20.0;
}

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

    /// Chooses what to do next. `seconds` is the time since the last choice.
    pub fn choose(&mut self, sight: &Sight, seconds: f32) -> Choice {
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

    fn pick_line(&mut self, sight: &Sight, seconds: f32) {
        let stands_firm = sight.speed < 1.0
            && self.meeting.is_some_and(|meeting| meeting.blocked > 0.0 && !meeting.yields);
        if stands_firm {
            self.line = sight.across;
            if !self.holds_the_arm(seconds) {
                self.leaving = None;
            }
            return;
        }
        let edge = ROAD_HALF_WIDTH - self.manner.half_width();
        let steps = (2.0 * edge / LINE_STEP) as u8;
        let stay = self.cost_of(self.line, sight);
        let (cost, line) = (0..=steps)
            .map(|step| f32::from(step) * LINE_STEP - edge)
            .chain([self.home])
            .map(|line| (self.cost_of(line, sight), line))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .unwrap_or((stay, self.line));
        if line == self.line || cost > stay - WORTH_MOVING {
            let arrived = (sight.across - self.line).abs() < 0.2;
            let announced = self.leaving.is_some_and(|to| to.shown >= NOTICE);
            if (arrived || !announced) && !self.holds_the_arm(seconds) {
                self.leaving = None;
            }
            return;
        }
        let side = Side::of(line - self.line);
        if self.leaving.is_some_and(|to| to.side != side) && self.holds_the_arm(seconds) {
            return;
        }
        let overtakes = !self.yields()
            && sight.bikes.iter().any(|bike| self.slows(bike) && self.touches(self.line, bike));
        match &mut self.leaving {
            Some(to) if to.side == side => to.shown += seconds,
            _ => self.leaving = Some(Move { side, overtakes, shown: 0.0 }),
        }
        if self.leaving.is_some_and(|to| to.shown >= NOTICE) {
            self.line = line;
        }
    }

    /// Whether a bike that goes the same way holds this rider up.
    fn slows(&self, bike: &OtherBike) -> bool {
        let catching_up = self.manner.pace() - bike.speed;
        !bike.faces_me
            && bike.ahead > 0.0
            && catching_up > 1.0
            && bike.ahead < LOOKS_AHEAD.min(FOLLOWS_AT + catching_up * MEETS_WITHIN)
    }

    fn cost_of(&self, line: f32, sight: &Sight) -> f32 {
        let own = self.manner.half_width();
        let mut total =
            (line - self.line).abs() * cost::MOVE + (line - self.home).abs() * cost::AWAY;
        for hazard in sight.hazards {
            let near = (0.0..LOOKS_AHEAD).contains(&hazard.ahead);
            if near && (line - hazard.across).abs() < own + hazard.half_width + self.care {
                total += if hazard.kind == HazardKind::Puddle { cost::PUDDLE } else { cost::SHAKE };
            }
        }
        for bike in sight.bikes {
            let enters = self.sweeps(sight.across, line, bike) && !self.touches(sight.across, bike);
            if beside(sight, bike) && enters {
                total += cost::TOUCH;
            }
            if comes_soon(sight, bike) {
                let too_late = bike.ahead < (sight.speed - bike.speed) * TOO_LATE;
                if enters && too_late {
                    total += cost::TOUCH;
                } else if self.yields() {
                    total += if self.touches(line, bike) || enters {
                        cost::YIELD
                    } else {
                        self.cost_of_side(line, bike)
                    };
                } else if line != self.line && enters {
                    total += cost::RISK;
                }
            } else if self.slows(bike) && self.touches(line, bike) {
                total += cost::WAIT;
            }
        }
        total
    }

    /// What it costs to pass a bike from the front on this side. A rider goes where the other does
    /// not go, and to the right when the other shows nothing.
    fn cost_of_side(&self, line: f32, bike: &OtherBike) -> f32 {
        // The right of someone who faces the rider is on the rider's left.
        let (taken, cost) = match bike.signals.arm_out {
            Some(Side::Right) => (Side::Left, cost::SAME_SIDE),
            Some(Side::Left) => (Side::Right, cost::SAME_SIDE),
            None if self.jammed() => (Side::Left, cost::SAME_SIDE),
            None => (Side::Left, cost::LEFT),
        };
        if Side::of(line - bike.across) == taken { cost } else { 0.0 }
    }

    fn pick_speed(&mut self, sight: &Sight, seconds: f32) -> f32 {
        let wanted = self.wanted_speed(sight, seconds);
        let stops = self.boarding == Boarding::Riding && sees_client(sight).is_some();
        let slower = wanted < (sight.speed - STILL).max(0.0);
        self.braking = match self.braking {
            Some(shown) if stops || slower || shown < READABLE => Some(shown + seconds),
            None if stops || slower => Some(0.0),
            _ => None,
        };
        if self.brakes() { wanted } else { wanted.max(0.0) }
    }

    fn wanted_speed(&mut self, sight: &Sight, seconds: f32) -> f32 {
        let mut speed = self.manner.pace().min(self.speed_for_a_client(sight, seconds));
        for hazard in sight.hazards {
            let in_the_way = (sight.across - hazard.across).abs() < hazard.half_width + 1.5;
            if matches!(hazard.kind, HazardKind::Goat | HazardKind::Person)
                && in_the_way
                && (-0.5..LOOKS_AHEAD).contains(&hazard.ahead)
            {
                let slow = PAST_A_GOAT * TOP_SPEED;
                speed = speed.min(stopping_speed(hazard.ahead - 3.0).max(slow));
            }
            let blocked = (sight.across - hazard.across).abs()
                < hazard.half_width + self.manner.half_width() + ROOM_FOR_A_BLOCK;
            if hazard.kind == HazardKind::Block
                && blocked
                && (BESIDE_A_BLOCK..LOOKS_AHEAD).contains(&hazard.ahead)
            {
                let before_braking =
                    if self.brakes() { 0.0 } else { sight.speed.max(0.0) * NOTICE };
                let room = hazard.ahead - WAITS_AT - before_braking;
                speed = speed.min(stopping_speed(room));
            }
        }
        for bike in sight.bikes {
            if bike.ahead <= 0.0 || !self.in_the_way(sight, bike) {
                continue;
            }
            if !bike.faces_me && bike.ahead < LOOKS_AHEAD && self.touches(sight.across, bike) {
                let follow = bike.speed.max(0.0) + stopping_speed(bike.ahead - FOLLOWS_AT);
                speed = speed.min(follow);
            }
        }
        let facing = sight
            .bikes
            .iter()
            .filter(|bike| bike.faces_me && bike.ahead > 0.0 && self.in_the_way(sight, bike))
            .min_by(|one, other| one.ahead.total_cmp(&other.ahead));
        match facing {
            Some(bike) => speed.min(self.speed_towards_a_meeting(sight, bike)),
            None => speed,
        }
    }

    /// Stops in time, and leaves half of the way to the other bike.
    fn speed_towards_a_meeting(&mut self, sight: &Sight, bike: &OtherBike) -> f32 {
        let share = if bike.speed < -STILL { 0.5 } else { 1.0 };
        let before_braking = if self.brakes() { 0.0 } else { sight.speed.max(0.0) * NOTICE };
        let speed = stopping_speed((bike.ahead - STANDOFF) * share - before_braking);
        if !self.yields() {
            return speed;
        }
        let width = self.manner.half_width() + bike.half_width;
        let clear = (sight.across - bike.across).abs() > width;
        let free_behind = !sight
            .bikes
            .iter()
            .any(|other| (-5.0..0.0).contains(&other.ahead) && self.touches(sight.across, other));
        let nowhere_to_go = self.touches(self.line, bike) && self.jammed();
        let room = STANDOFF + if nowhere_to_go { TOO_CLOSE } else { width };
        let starts = if nowhere_to_go { room } else { TOO_CLOSE };
        self.backs_away =
            !clear && free_behind && bike.ahead < if self.backs_away { room } else { starts };
        if self.backs_away {
            BACKING
        } else if self.touches(self.line, bike) {
            speed
        } else {
            speed.max(CREEPING)
        }
    }

    fn speed_for_a_client(&mut self, sight: &Sight, seconds: f32) -> f32 {
        let Some(ahead) = sees_client(sight) else {
            self.boarding = Boarding::Riding;
            return TOP_SPEED;
        };
        if let Boarding::Waiting(waited) = &mut self.boarding {
            *waited += seconds;
            if *waited >= BOARDING {
                self.boarding = Boarding::Done;
            }
        }
        if self.boarding == Boarding::Riding && sight.speed.abs() < STILL {
            self.boarding = Boarding::Waiting(0.0);
        }
        if self.boarding == Boarding::Done { TOP_SPEED } else { stopping_speed(ahead) }
    }
}

/// How far ahead a client waves, when the rider can still stop for them.
fn sees_client(sight: &Sight) -> Option<f32> {
    let (behind, before) = SEES_CLIENT;
    sight.client.filter(|ahead| (behind..before).contains(ahead))
}

/// Whether a bike from the front is about to meet the rider.
fn comes_soon(sight: &Sight, bike: &OtherBike) -> bool {
    let closing = sight.speed - bike.speed;
    let near = bike.ahead < FACE_TO_FACE || bike.ahead < closing * MEETS_WITHIN;
    bike.faces_me && bike.ahead > -1.0 && near
}

/// Whether a bike that goes the same way is next to the rider, or about to be.
fn beside(sight: &Sight, bike: &OtherBike) -> bool {
    let closing = bike.speed - sight.speed;
    let behind = (closing.max(0.0) * 1.5).max(3.0);
    !bike.faces_me && bike.ahead > -behind && bike.ahead < 2.5
}

/// The highest speed from which a planned stop fits in this distance.
fn stopping_speed(distance: f32) -> f32 {
    (2.0 * PLANNED_BRAKING * distance.max(0.0)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::riding::COASTING;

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
                speed = crate::riding::speed_towards(speed, choice.speed, choice.brakes, BEAT);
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
            signals: Signals::default(),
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
        scene.client = seed.is_multiple_of(2).then_some(90.0);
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
    fn a_rider_never_shows_an_arm_too_short_to_be_read() {
        let mut arms = 0;
        for ride in crowded_rides() {
            for shows in [
                (|signals| signals.arm_up) as fn(&Signals) -> bool,
                |signals| signals.arm_out == Some(Side::Left),
                |signals| signals.arm_out == Some(Side::Right),
            ] {
                let shown = shown_for(&ride, shows);
                for (moment, shown) in ride.iter().zip(shown) {
                    let signals = moment.choice.signals;
                    if shown > 0.0 && !shows(&signals) && !signals.light {
                        arms += 1;
                        assert!(shown > READABLE - 0.01, "an arm for {shown} s before {moment:?}");
                    }
                }
            }
        }
        assert!(arms > 200, "only {arms} arms");
    }

    #[test]
    fn a_rider_never_leaves_their_line_without_a_clue() {
        let mut moves = 0;
        for ride in crowded_rides() {
            for side in [Side::Left, Side::Right] {
                let shown = shown_for(&ride, |signals| points_to(signals, side));
                for (pair, shown) in ride.windows(2).zip(&shown[1..]) {
                    let step = pair[1].choice.line - pair[0].choice.line;
                    let stays = pair[1].choice.line == pair[0].across;
                    if !stays && step != 0.0 && Side::of(step) == side {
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
    fn a_rider_goes_around_a_pothole_or_a_puddle_with_an_arm_out() {
        for (kind, seed) in [HazardKind::Pothole, HazardKind::Puddle]
            .into_iter()
            .flat_map(|kind| (0..50).map(move |seed| (kind, seed)))
        {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let hazard = Hazard { kind, ..pothole(rider.home(), 60.0) };
            let scene = Scene { hazards: vec![hazard], ..Scene::default() };
            let ride = ride(&mut rider, &scene, 12.0);
            let passing = ride.iter().find(|moment| moment.along >= 60.0).unwrap();
            assert!((passing.across - hazard.across).abs() > 0.6, "seed {seed}: {passing:?}");
            assert!(ride.iter().any(|moment| moment.choice.signals.arm_out.is_some()));
        }
    }

    /// The choices of a rider for whom nothing changes.
    fn choices(rider: &mut Rider, sight: &Sight, seconds: f32) -> Vec<Choice> {
        (0..(seconds / BEAT) as u16).map(|_| rider.choose(sight, BEAT)).collect()
    }

    #[test]
    fn a_rider_never_moves_into_a_bike_alongside() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let (across, speed) = (rider.home(), rider.manner().pace());
            let hazards = [pothole(across, 25.0)];
            let bikes = [bike(across + 1.2, 0.0, speed)];
            let sight = Sight { across, speed, hazards: &hazards, bikes: &bikes, client: None };
            let choices = choices(&mut rider, &sight, 3.0);
            let furthest = choices.iter().map(|choice| choice.line).fold(across, f32::max);
            assert!(furthest < across + 0.6, "seed {seed} moves to {furthest} from {across}");
        }
    }

    #[test]
    fn a_rider_never_moves_into_the_way_of_a_bike_that_is_already_close() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let (across, speed) = (rider.home(), rider.manner().pace());
            // Only the way in front of the other bike is smooth.
            let hazards = [0.0, 1.2, 2.4, 3.6].map(|left| pothole(across - left, 25.0));
            let bikes = [bike(across + 1.2, 20.0, -9.0)];
            let sight = Sight { across, speed, hazards: &hazards, bikes: &bikes, client: None };
            let choices = choices(&mut rider, &sight, 3.0);
            let furthest = choices.iter().map(|choice| choice.line).fold(across, f32::max);
            assert!(furthest < across + 0.6, "seed {seed} moves to {furthest} from {across}");
        }
    }

    #[test]
    fn a_rider_keeps_their_line_when_the_other_already_makes_way() {
        for seed in 0..200 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let (across, speed) = (rider.home(), rider.manner().pace());
            let signals = Signals { arm_out: Some(Side::Right), ..Signals::default() };
            let bikes = [OtherBike { signals, ..bike(across, 36.0, -5.0) }];
            let sight = Sight { across, speed, hazards: &[], bikes: &bikes, client: None };
            let moved = choices(&mut rider, &sight, 1.0).iter().any(|choice| choice.line != across);
            assert!(!moved, "seed {seed} also moves");
        }
    }

    #[test]
    fn no_load_ever_sticks_out_of_the_road() {
        for (seed, side) in (0..50).flat_map(|seed| [(seed, 1.0), (seed, -1.0)]) {
            let mut rider = Rider::new(Manner::WithMattress, seed);
            // Only the edge of the road is smooth.
            let hazards = [0.0, 1.0, 2.0, 3.0, 4.0].map(|step| pothole((step - 2.0) * side, 25.0));
            let sight = Sight {
                across: rider.home(),
                speed: 4.9,
                hazards: &hazards,
                bikes: &[],
                client: None,
            };
            for choice in choices(&mut rider, &sight, 3.0) {
                let edge = choice.line.abs() + Manner::WithMattress.half_width();
                assert!(edge <= ROAD_HALF_WIDTH, "seed {seed} reaches {edge}");
            }
        }
    }

    #[test]
    fn a_rider_who_backed_away_once_does_not_do_it_sooner_the_next_time() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let across = rider.home();
            let close = [OtherBike { faces_me: true, ..bike(across, 2.4, 0.0) }];
            let further = [OtherBike { ahead: 5.0, ..close[0] }];
            let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &close, client: None };
            let backs = |choices: Vec<Choice>| choices.iter().any(|choice| choice.speed < 0.0);
            assert!(backs(choices(&mut rider, &sight, 15.0)));
            choices(&mut rider, &Sight { bikes: &[], ..sight }, 3.0);
            let again = choices(&mut rider, &Sight { bikes: &further, ..sight }, 2.0);
            assert!(!backs(again), "seed {seed}");
        }
    }

    #[test]
    fn a_rider_stays_stubborn_for_three_seconds_at_most() {
        for seed in 0..50 {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let across = rider.home();
            let signals = Signals { arm_out: Some(Side::Right), ..Signals::default() };
            let bikes = [OtherBike { signals, faces_me: true, ..bike(across, 5.0, 0.0) }];
            let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &bikes, client: None };
            let choices = choices(&mut rider, &sight, STUBBORN_FOR + 0.5);
            let stubborn = choices.iter().filter(|choice| choice.signals.light).count();
            let seconds = stubborn as f32 * BEAT;
            assert!((STUBBORN_FOR - 0.2..STUBBORN_FOR + 0.2).contains(&seconds), "{seconds} s");
        }
    }

    /// Whether a rider backs away from a bike right in front of them.
    fn backs_away(seed: u64, behind: Option<OtherBike>) -> bool {
        let mut rider = Rider::new(Manner::Ordinary, seed);
        let across = rider.home();
        let front = OtherBike { faces_me: true, ..bike(across, 2.4, 0.0) };
        let bikes: Vec<_> = [front].into_iter().chain(behind).collect();
        let sight = Sight { across, speed: 0.0, hazards: &[], bikes: &bikes, client: None };
        choices(&mut rider, &sight, 15.0).iter().any(|choice| choice.speed < 0.0)
    }

    #[test]
    fn a_rider_too_close_to_turn_backs_away() {
        assert!((0..50).all(|seed| backs_away(seed, None)));
    }

    #[test]
    fn a_rider_never_backs_into_the_bike_behind_them() {
        for seed in 0..50 {
            let across = Rider::new(Manner::Ordinary, seed).home();
            assert!(!backs_away(seed, Some(bike(across, -2.4, 0.0))), "seed {seed}");
        }
    }

    #[test]
    fn a_horn_that_starts_makes_some_riders_change_their_mind_at_once() {
        let changed = (0..200).filter(|&seed| {
            let mut rider = Rider::new(Manner::Ordinary, seed);
            let (across, speed) = (rider.home(), rider.manner().pace());
            let quiet = [bike(across, 36.0, -5.0)];
            let loud = [OtherBike { plea: HORN, ..quiet[0] }];
            let sight = Sight { across, speed, hazards: &[], bikes: &quiet, client: None };
            let held = rider.choose(&sight, BEAT).signals.light;
            held && !rider.choose(&Sight { bikes: &loud, ..sight }, BEAT).signals.light
        });
        assert!(changed.count() > 20);
    }

    fn herd(across: f32, ahead: f32) -> Hazard {
        Hazard { kind: HazardKind::Block, across, ahead, half_width: 1.0 }
    }

    #[test]
    fn a_rider_stops_before_a_herd_until_it_has_passed() {
        for (seed, manner) in (0..40u64).flat_map(|seed| Manner::ALL.map(|manner| (seed, manner))) {
            let mut rider = Rider::new(manner, seed);
            let over_the_road = [-3.0, 0.0, 3.0].map(|across| herd(across, 45.0));
            let blocked = Scene { hazards: over_the_road.to_vec(), ..Scene::default() };
            let waits = ride(&mut rider, &blocked, 20.0);
            let last = waits[waits.len() - 1];
            assert!((35.0..43.0).contains(&last.along), "{manner:?}, seed {seed}: {last:?}");
            let after = ride(&mut rider, &Scene::default(), 5.0);
            assert!(after[after.len() - 1].speed > 3.0, "{manner:?}, seed {seed} never went on");
        }
    }

    #[test]
    fn a_rider_slows_down_for_someone_who_crosses() {
        let mut rider = Rider::new(Manner::Hurried, 1);
        let walker = Hazard { kind: HazardKind::Person, ..goat(rider.home(), 80.0) };
        let ride = ride(&mut rider, &Scene { hazards: vec![walker], ..Scene::default() }, 12.0);
        let passing = ride.iter().find(|moment| moment.along >= 79.0).unwrap();
        assert!(passing.speed < TOP_SPEED / 2.0, "{passing:?}");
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
    fn a_client_is_on_the_bike_once_the_rider_has_waited() {
        let mut rider = Rider::new(Manner::Ordinary, 1);
        let sight = Sight { across: 0.0, speed: 0.0, hazards: &[], bikes: &[], client: Some(1.0) };
        let mut waited = 0.0;
        while !rider.took_the_client() && waited < 20.0 {
            rider.choose(&sight, BEAT);
            waited += BEAT;
        }
        assert!((waited - BOARDING).abs() < 0.3, "{waited} s");
        rider.choose(&Sight { client: None, ..sight }, BEAT);
        assert!(!rider.took_the_client(), "the next client is another one");
    }

    #[test]
    fn people_wait_beside_the_road_on_both_sides_and_all_along_it() {
        let places: Vec<_> = (0..200).map(|turn| waiting_place(3, turn, 500.0)).collect();
        assert!(places.iter().all(|(across, _)| across.abs() > ROAD_HALF_WIDTH + 0.5));
        assert!(
            places.iter().any(|place| place.0 > 0.0) && places.iter().any(|place| place.0 < 0.0)
        );
        assert!(places.iter().all(|(_, along)| (0.0..500.0).contains(along)));
        assert!(
            places.iter().any(|place| place.1 < 50.0) && places.iter().any(|place| place.1 > 450.0)
        );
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
            steer_towards(1.0, 0.0, 0.0, -3.0) < 0.0,
            "in reverse, the back of the bike goes right"
        );
    }
}
