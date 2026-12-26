//! Who crosses the road.

use crate::{map::Area, traffic::ROAD_HALF_WIDTH};

/// From the edge of the road to the first of those who wait.
const BESIDE_THE_ROAD: f32 = 0.8;
/// Room left beside a passing bike.
pub(super) const ROOM: f32 = 0.35;
/// How deep a bike must stand in the way of a herd or a cart to stop it. One that waits with its
/// front wheel against them does not.
const IN_THE_WAY: f32 = 0.15;
/// Half the room along the road that a party needs beside it.
const WAITING_ROOM: f32 = 2.5;

/// Who crosses together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One adult, who stops in the middle to let a bike pass.
    Walker,
    /// Three pupils in a line, the first with an arm up.
    Pupils,
    /// A ball, then the child who runs after it, then a friend.
    ChildrenAtPlay,
    /// Four zebus that do not care about bikes, and their herder.
    Herd,
    /// A hen that runs, stops and runs again, and her chicks.
    Hens,
    /// A loaded cart with the one who pushes it. Once on its way, it does not stop.
    Handcart,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 6] =
        [Self::Walker, Self::Pupils, Self::ChildrenAtPlay, Self::Herd, Self::Hens, Self::Handcart];

    /// Each member: who, how far behind the first, how far aside, and how much later they start.
    pub(super) fn members(self) -> &'static [(Who, f32, f32, f32)] {
        match self {
            Self::Walker => &[(Who::Adult, 0.0, 0.0, 0.0)],
            Self::Pupils => &[
                (Who::LeadingPupil, 0.0, 0.0, 0.0),
                (Who::Pupil, 1.0, 0.15, 0.0),
                (Who::Pupil, 2.0, -0.1, 0.0),
            ],
            Self::ChildrenAtPlay => &[
                (Who::Ball, 0.0, 0.0, 0.0),
                (Who::Child, 1.0, 0.1, 1.0),
                (Who::Child, 1.6, -1.0, 1.8),
            ],
            Self::Herd => &[
                (Who::Zebu, 0.0, -0.9, 0.0),
                (Who::Zebu, 0.7, 0.9, 0.0),
                (Who::Zebu, 2.5, -0.8, 0.0),
                (Who::Zebu, 3.2, 1.0, 0.0),
                (Who::Herder, 4.35, 0.0, 0.0),
            ],
            Self::Hens => &[
                (Who::Hen, 0.0, 0.0, 0.0),
                (Who::Chick, 0.5, 0.2, 0.0),
                (Who::Chick, 0.7, -0.2, 0.0),
                (Who::Chick, 0.9, 0.05, 0.0),
            ],
            Self::Handcart => &[(Who::Handcart, 0.0, 0.0, 0.0)],
        }
    }

    /// Whether there are people in it whose hands are free to run.
    pub(crate) fn has_people(self) -> bool {
        matches!(self, Self::Walker | Self::Pupils | Self::ChildrenAtPlay)
    }

    /// From the middle of the road to the first who waits, to their middle.
    pub(super) fn front(self) -> f32 {
        ROAD_HALF_WIDTH + BESIDE_THE_ROAD + self.longest()
    }

    /// From the first to the last.
    pub(super) fn depth(self) -> f32 {
        self.members().iter().map(|&(_, behind, ..)| behind).fold(0.0, f32::max)
    }

    /// Half the length of the longest member.
    fn longest(self) -> f32 {
        self.members().iter().map(|&(who, ..)| who.half_length()).fold(0.0, f32::max)
    }

    /// The ground that a party needs when it crosses the main street at `along`: the road, and room
    /// to wait on both sides.
    #[must_use]
    pub fn ground(self, along: f32) -> Area {
        Area::around((0.0, along), (self.front() + self.depth() + self.longest(), WAITING_ROOM))
    }

    /// How long the nearest bike must need to arrive before they start.
    pub(super) fn gap(self) -> f32 {
        if self == Self::Pupils { 4.0 } else { 0.0 }
    }
}

/// One of those who cross.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    /// A grown-up.
    Adult,
    /// The first pupil of the line, with an arm up.
    LeadingPupil,
    /// A pupil in uniform.
    Pupil,
    /// A child at play.
    Child,
    /// A football.
    Ball,
    /// A humped cow with long horns.
    Zebu,
    /// The one who walks behind the zebus with a stick.
    Herder,
    /// A hen.
    Hen,
    /// Her chick.
    Chick,
    /// A cart and the one who pushes it.
    Handcart,
}

impl Who {
    /// Length in the direction they go, height, and width, in metres.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Adult | Self::Herder => [0.4, 1.7, 0.5],
            Self::LeadingPupil | Self::Pupil => [0.35, 1.4, 0.4],
            Self::Child => [0.35, 1.2, 0.4],
            Self::Ball => [0.24, 0.24, 0.24],
            // As high at the shoulder as the zebus of Cameroon, 1.3 to 1.4 m: a Goudali is a
            // little lower, and a Bororo a little higher.
            Self::Zebu => [2.3, 1.6, 0.8],
            Self::Hen => [0.4, 0.4, 0.25],
            Self::Chick => [0.16, 0.16, 0.12],
            Self::Handcart => [2.7, 1.35, 1.2],
        }
    }

    /// Whether a bike runs into them like into a wall. The others step aside.
    #[must_use]
    pub fn is_solid(self) -> bool {
        matches!(self, Self::Zebu | Self::Handcart)
    }

    /// Whether this is a person that a bike could frighten.
    #[must_use]
    pub fn is_person(self) -> bool {
        matches!(self, Self::Adult | Self::Herder | Self::LeadingPupil | Self::Pupil | Self::Child)
    }

    /// How many looks there are. Someone with this `number` has the look `number % looks`.
    #[must_use]
    pub fn looks(self) -> u8 {
        match self {
            Self::Adult | Self::Zebu | Self::Child => 3,
            Self::Pupil => 2,
            _ => 1,
        }
    }

    /// Whether the one with this number has a baby on her back.
    #[must_use]
    pub fn has_a_baby(self, number: u8) -> bool {
        self == Self::Adult && number.is_multiple_of(self.looks())
    }

    /// Whether a fast bike may knock them over. No child, and nobody with one.
    pub(super) fn may_fall(self) -> bool {
        matches!(self, Self::Adult | Self::Herder | Self::Hen)
    }

    /// How close to the end of a vehicle, along the road, it is still in their way. Negative when
    /// it has to stand in front of them.
    pub(crate) fn stands_off(self) -> f32 {
        if self.is_solid() { -IN_THE_WAY } else { ROOM }
    }

    pub(super) fn pace(self) -> f32 {
        match self {
            Self::Adult | Self::LeadingPupil | Self::Pupil => 1.4,
            Self::Child => 2.6,
            Self::Ball => 3.0,
            Self::Zebu | Self::Herder => 1.15,
            Self::Hen | Self::Chick => 1.6,
            Self::Handcart => 0.9,
        }
    }

    /// Whether they stop on the road to let a bike pass.
    pub(super) fn lets_pass(self) -> bool {
        matches!(self, Self::Adult | Self::Herder)
    }

    pub(super) fn half_length(self) -> f32 {
        self.size()[0] / 2.0
    }

    pub(super) fn half_width(self) -> f32 {
        self.size()[2] / 2.0
    }
}
