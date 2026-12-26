//! A bike, as someone who crosses sees it.

use super::{Member, kind::ROOM};

/// How long a player may take before they brake.
const REACTION: f32 = 1.0;
/// The weakest brakes of any handling, in metres per second squared.
pub(super) const WEAK_BRAKES: f32 = 8.0;
/// Room left between a bike that braked and those who cross.
const SPARE: f32 = 3.0;
/// A bike slower than this stands in the way, and people walk around it.
pub(super) const STANDS: f32 = 1.0;
/// How close anyone comes to a bike that stands in the way.
const KEEPS_OFF: f32 = 0.6;

/// A bike near a party.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bike {
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, along the road.
    pub along: f32,
    /// Its speed across the road.
    pub speed_across: f32,
    /// Its speed along the road.
    pub speed_along: f32,
    /// Half its size across the road.
    pub half_width: f32,
    /// Half its size along the road.
    pub half_length: f32,
    /// The share of the dry grip that is left between here and the party.
    pub grip: f32,
}

/// The part of the way of one member that a bike is about to take.
#[derive(Debug, Clone, Copy)]
pub(super) struct Path {
    pub(super) bike: usize,
    pub(super) from: f32,
    pub(super) to: f32,
    pub(super) arrives: f32,
    leaves: f32,
    pub(super) speed: f32,
}

impl Path {
    pub(super) fn holds(&self, across: f32) -> bool {
        self.from < across && across < self.to
    }

    /// Whether someone who keeps this speed is in the path while the bike is there.
    pub(super) fn meets(&self, across: f32, speed: f32) -> bool {
        let (one, other) = (across + speed * self.arrives, across + speed * self.leaves);
        one.min(other) < self.to && one.max(other) > self.from
    }
}

impl Bike {
    /// How far ahead of the bike a place is, along the road. Negative when it is behind.
    fn ahead(&self, along: f32) -> f32 {
        (along - self.along) * self.speed_along.signum()
    }

    /// Whether a careful player still stops before someone who steps on the road now.
    pub(super) fn could_stop(&self, member: &Member) -> bool {
        let (ahead, speed) = (self.ahead(member.along), self.speed_along.abs());
        let reach = self.half_length + member.who.half_width();
        ahead < -reach
            || speed < STANDS
            || ahead - reach
                > speed * REACTION + speed * speed / (2.0 * WEAK_BRAKES * self.grip) + SPARE
    }

    /// Where and when the bike passes the place of a member, if it keeps its speed.
    pub(super) fn path(&self, bike: usize, member: &Member) -> Option<Path> {
        let speed = self.speed_along.abs();
        if speed < STANDS {
            return None;
        }
        let ahead = self.ahead(member.along);
        let reach = self.half_length + member.who.half_width();
        let (arrives, leaves) = (((ahead - reach) / speed).max(0.0), (ahead + reach) / speed);
        if leaves < 0.0 {
            return None;
        }
        let side = self.half_width + member.who.half_length() + ROOM;
        let at = |time: f32| self.across + self.speed_across * time;
        let (one, other) = (at(arrives), at(leaves));
        let (from, to) = (one.min(other) - side, one.max(other) + side);
        Some(Path { bike, from, to, arrives, leaves, speed })
    }

    /// Whether the bike is just in front of a member who goes in this `direction`.
    pub(super) fn blocks(&self, member: &Member, direction: f32) -> bool {
        let beside = (self.along - member.along).abs();
        let before = (self.across - member.across) * direction;
        let near = self.half_width + member.who.half_length() + KEEPS_OFF;
        beside < self.half_length + member.who.half_width() + member.who.stands_off()
            && (0.0..near).contains(&before)
    }
}
