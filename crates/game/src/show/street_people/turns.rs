//! Who comes and who goes when more people work and shop near the player than the level draws.

use bevy::prelude::*;

use crate::{in_view::InView, on_foot::Player};

use super::STAYS_FOR;

/// Someone this far behind the player counts as this many times further away, in metres.
const BEHIND: f32 = 6.0;
const COUNTS_BEHIND: f32 = 3.0;
/// Whoever the camera sees stays up to this share of the reach.
const SEEN_UNTIL: f32 = 1.6;
/// Nobody comes nearer than this share of the reach while the camera sees the place.
const COMES_FROM: f32 = 0.5;

/// Where the player is, and what they see.
pub(super) struct Turns {
    eye: Vec2,
    ahead: Vec2,
    seen: InView,
    /// How near people are, in metres.
    reach: f32,
    /// Whether nobody is there yet: then all may come at once.
    is_empty: bool,
}

impl Turns {
    /// `there` are the places of those who are there already.
    pub(super) fn new<F: bevy::ecs::query::QueryFilter + 'static>(
        player: &Player<F>,
        seen: Option<Res<InView>>,
        reach: f32,
        mut there: impl Iterator<Item = Vec2>,
    ) -> Self {
        let eye = player.place().translation.xz();
        let seen = seen.map_or_else(InView::default, |it| *it);
        let is_empty = !there.any(|at| at.distance(eye) < reach);
        Self { eye, ahead: player.ahead(), seen, reach, is_empty }
    }

    /// The turn of someone who is there. The lowest ones stay, those below the reach.
    pub(super) fn of_who_stays(&self, at: Vec2) -> f32 {
        let away = at.distance(self.eye);
        if self.seen.sees(at) && away < self.reach * SEEN_UNTIL {
            // Before all who are not seen, and the nearest one first.
            return away - self.reach * SEEN_UNTIL;
        }
        self.rank(at) - STAYS_FOR
    }

    /// The turn of someone who may come, or `None` while the player would see them appear.
    pub(super) fn of_who_comes(&self, at: Vec2) -> Option<f32> {
        let is_near = at.distance(self.eye) < self.reach * COMES_FROM;
        (self.is_empty || !is_near || !self.seen.sees(at)).then(|| self.rank(at))
    }

    /// The nearest ones first. Those behind the player go first, because nobody sees them leave.
    fn rank(&self, at: Vec2) -> f32 {
        let to = at - self.eye;
        let away = to.length();
        if to.dot(self.ahead) < -BEHIND { away * COUNTS_BEHIND } else { away }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The player rides along `-z`, and the camera looks along `looks`.
    fn turns(looks: Vec3) -> Turns {
        let seen = InView::from(Vec3::new(0.0, 3.0, 0.0), looks);
        Turns { eye: Vec2::ZERO, ahead: Vec2::NEG_Y, seen, reach: 50.0, is_empty: false }
    }

    #[test]
    fn whoever_is_seen_stays_before_someone_nearer_who_is_not_there() {
        let turns = turns(Vec3::NEG_Z);
        let far = turns.of_who_stays(Vec2::new(0.0, -45.0));
        assert!(far < turns.of_who_comes(Vec2::new(20.0, 0.0)).unwrap());
        assert!(far < turns.of_who_stays(Vec2::new(0.0, 5.0)));
    }

    #[test]
    fn whoever_looks_back_sees_nobody_leave() {
        let behind = Vec2::new(0.0, 25.0);
        assert!(turns(Vec3::NEG_Z).of_who_stays(behind) > 50.0);
        assert!(turns(Vec3::Z).of_who_stays(behind) < 0.0);
    }

    #[test]
    fn nobody_appears_close_to_the_player_in_the_picture() {
        let turns = turns(Vec3::NEG_Z);
        assert_eq!(turns.of_who_comes(Vec2::new(0.0, -20.0)), None);
        assert!(turns.of_who_comes(Vec2::new(0.0, -30.0)).is_some());
        assert!(turns.of_who_comes(Vec2::new(0.0, 4.0)).is_some());
        let first = Turns { is_empty: true, ..turns };
        assert!(first.of_who_comes(Vec2::new(0.0, -20.0)).is_some());
    }
}
