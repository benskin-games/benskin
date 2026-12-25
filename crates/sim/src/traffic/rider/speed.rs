//! How fast a rider goes, and what they stop for.

use super::{Boarding, FOLLOWS_AT, LOOKS_AHEAD, Rider};
use crate::{
    riding::TOP_SPEED,
    slip,
    traffic::{BOARDING, HazardKind, NOTICE, OtherBike, READABLE, SEES_CLIENT, Sight},
};

/// Distance a rider keeps to a bike they face, from middle to middle. It leaves room to turn.
const STANDOFF: f32 = 6.0;
/// Closer than this to a bike they face, a rider who gives way backs away first.
const TOO_CLOSE: f32 = 3.2;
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
/// Share of their speed at which riders pass when they just heard a crash.
const AFTER_A_CRASH: f32 = 0.55;
/// Slower than this, a bike stands still.
const STILL: f32 = 0.3;

impl Rider {
    pub(super) fn pick_speed(&mut self, sight: &Sight, seconds: f32) -> f32 {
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
        let calm = if self.careful > 0.0 { AFTER_A_CRASH } else { 1.0 };
        let pace = self.manner.pace() * slip::careful_pace(self.grip) * calm;
        let mut speed = pace.min(self.speed_for_a_client(sight, seconds));
        for hazard in sight.hazards {
            let in_the_way = (sight.across - hazard.across).abs() < hazard.half_width + 1.5;
            if matches!(hazard.kind, HazardKind::Goat | HazardKind::Person)
                && in_the_way
                && (-0.5..LOOKS_AHEAD).contains(&hazard.ahead)
            {
                let slow = PAST_A_GOAT * TOP_SPEED;
                speed = speed.min(self.stopping_speed(hazard.ahead - 3.0).max(slow));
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
                speed = speed.min(self.stopping_speed(room));
            }
        }
        for bike in sight.bikes {
            if bike.ahead <= 0.0 || !self.in_the_way(sight, bike) {
                continue;
            }
            if !bike.faces_me && bike.ahead < LOOKS_AHEAD && self.touches(sight.across, bike) {
                let follow = bike.speed.max(0.0) + self.stopping_speed(bike.ahead - FOLLOWS_AT);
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
        let speed = self.stopping_speed((bike.ahead - STANDOFF) * share - before_braking);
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
            if *waited >= if self.cuts_in { BOARDING / 2.0 } else { BOARDING } {
                self.boarding = Boarding::Done;
            }
        }
        if self.boarding == Boarding::Riding && sight.speed.abs() < STILL {
            self.boarding = Boarding::Waiting(0.0);
        }
        if self.boarding == Boarding::Done { TOP_SPEED } else { self.stopping_speed(ahead) }
    }

    /// The highest speed from which a planned stop fits in this distance.
    fn stopping_speed(&self, distance: f32) -> f32 {
        (2.0 * PLANNED_BRAKING * self.grip * distance.max(0.0)).sqrt()
    }
}

/// How far ahead a client waves, when the rider can still stop for them.
fn sees_client(sight: &Sight) -> Option<f32> {
    let (behind, before) = SEES_CLIENT;
    sight.client.filter(|ahead| (behind..before).contains(ahead))
}
