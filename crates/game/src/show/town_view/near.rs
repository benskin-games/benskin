//! Which looks the player needs, by how close the nearest thing of each one is. A quarter needs no
//! list of its own: whatever stands on the map says when its files must be there.

use std::{cmp::Ordering, collections::HashMap};

use benskin_sim::{
    breakage::is_loose,
    cars::DRIVES,
    map::{Map, ObjectKind},
    quality::Level,
};
use bevy::prelude::*;

use super::{
    beyond::Beyond,
    built::BuiltThing,
    far::{FAR_WHEN_LIGHT, far_until},
};
use crate::{landmark_look, town::is_scenery, town_look::Look, wares};

/// What shows at most this far from the player is there before they see the map, in metres. The haze
/// hides nearly all of what comes later.
pub(super) const AT_THE_START: f32 = 700.0;
/// What shows after so many metres is there too: a bike that starts there needs 8 seconds for them.
pub(super) const FIRST_RIDE: f32 = 60.0;
/// The files of a look come this long before anybody sees it, in metres: 4 seconds of the fastest
/// ride.
pub(super) const AHEAD: f32 = 180.0;
/// A look goes this much later than it came, in metres, so that nobody loads it twice in a row.
const LATER: f32 = 100.0;
/// How far from its middle a part of the map reaches, in metres.
pub(super) const HALF_A_REGION: f32 = 92.0;

/// Something that stands on the map.
#[derive(Debug, Clone, Copy)]
pub(super) struct Standing {
    pub(super) at: Vec2,
    pub(super) look: Look,
}

/// Everything on this map that has a look. `things` is what `all_things` found there.
pub(super) fn standing_on(map: &Map, things: &[BuiltThing]) -> Vec<Standing> {
    let kept = benskin_sim::clutter::clutter(map).into_iter();
    let kept = kept.map(|it| (it.area.middle(), Look::Beside(it.kind)));
    let kept = kept
        .chain(map.kiosk.map(|at| (at, Look::Kiosk)))
        .chain(map.workshop.map(|at| (at, Look::Workshop)))
        .map(|(at, look)| Standing { at: at.into(), look });
    let things = things.iter().flat_map(|it| {
        let at = it.place.translation.xz();
        let looks = [Some(it.look), landmark_look::crown(it.look)].into_iter().flatten();
        looks.map(move |look| Standing { at, look })
    });
    things.chain(kept).collect()
}

/// How far something with this look shows on this level, in metres. Nothing when the level leaves it
/// out.
fn seen(look: Look, level: Level) -> Option<f32> {
    let is_left_out = level.is_light() && matches!(look, Look::Beside(kind) if is_scenery(kind));
    let seen = look.last_seen(level).unwrap_or(far_until(level) + HALF_A_REGION);
    (!is_left_out).then_some(seen)
}

/// When the player needs a look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Need {
    /// Which look comes first: the one with the smallest number. A house that shows from everywhere
    /// counts from where a phone shows it.
    pub(super) turn: f32,
    /// How far the player still rides until something with this look shows, in metres.
    ahead: f32,
    /// Whether it must be there before the player sees the map.
    pub(super) at_the_start: bool,
}

impl Need {
    /// Something asks for it now, wherever that is on the map.
    pub(super) const NOW: Self = Self { turn: 0.0, ahead: 0.0, at_the_start: false };
    /// A test asks for it.
    pub(super) const FIRST: Self = Self { turn: 0.0, ahead: 0.0, at_the_start: true };
    /// Nobody asks for it any more.
    pub(super) const LAST: Self =
        Self { turn: f32::INFINITY, ahead: f32::INFINITY, at_the_start: false };
    /// Something may ask for it at any time.
    const ANY_TIME: Self = Self { turn: AHEAD, ahead: 0.0, at_the_start: false };

    /// Which of two looks comes first: the one with the smaller answer. What the player may see soon comes
    /// before what a crash may throw.
    pub(super) fn order(&self, other: &Self) -> Ordering {
        if std::env::var("BENSKIN_OLD_ORDER").is_ok() {
            return self.turn.total_cmp(&other.turn);
        }
        let may_wait = |need: &Self| !need.at_the_start && need.turn > 0.0;
        may_wait(self).cmp(&may_wait(other)).then(self.turn.total_cmp(&other.turn))
    }

    pub(super) fn loads(&self) -> bool {
        self.ahead < AHEAD
    }

    /// It may come now, and stays as long as the map does.
    pub(super) fn keep(&mut self) {
        self.ahead = 0.0;
    }

    /// The look is for two things: it comes for the first of them.
    pub(super) fn and(&mut self, other: Self) {
        self.turn = self.turn.min(other.turn);
        self.ahead = self.ahead.min(other.ahead);
        self.at_the_start |= other.at_the_start;
    }

    pub(super) fn stays(&self) -> bool {
        self.ahead < AHEAD + LATER
    }
}

/// Which looks a player at this place needs, and when.
pub(super) fn needs(standing: &[Standing], player: Vec2, level: Level) -> HashMap<Look, Need> {
    // What flies apart in a crash, and the cars that drive, can be anywhere.
    // The light levels have no pitch that sells what wears the picture of the market.
    let is_there = |ware: &Look| !(level.is_light() && ware.is_spread_goods());
    let flies_off = ObjectKind::ALL.into_iter().filter(|&kind| is_loose(kind));
    let anywhere = wares::PARTS
        .map(Look::Ware)
        .into_iter()
        .filter(is_there)
        .chain(flies_off.map(|kind| Look::ObjectInDetail(kind).on(level)))
        .chain(DRIVES.map(Look::Vehicle))
        .chain(Look::off_a_terrace().filter(|_| level == Level::Full));
    let mut needs: HashMap<Look, Need> = anywhere.map(|look| (look, Need::ANY_TIME)).collect();
    for thing in standing {
        let look = thing.look.on(level);
        let Some(seen) = seen(look, level) else { continue };
        let away = thing.at.distance(player);
        let need = Need {
            turn: away - seen.min(FAR_WHEN_LIGHT + HALF_A_REGION),
            ahead: away - seen,
            at_the_start: away <= seen.min(AT_THE_START + HALF_A_REGION) + FIRST_RIDE,
        };
        needs.entry(look).or_insert(need).and(need);
    }
    needs
}

/// Which looks a player at this place needs for what shows first behind a gate close by. The things on
/// this map come before them.
pub(super) fn needs_beyond(beyond: &[Beyond], player: Vec2, level: Level) -> Vec<(Look, Need)> {
    let close = beyond.iter().filter_map(|next| Some((next, next.away(player)?)));
    close
        .flat_map(|(next, away)| {
            let first = needs(&next.standing, next.comes_in, level).into_iter();
            first.filter(|(_, need)| need.at_the_start).map(move |(look, need)| {
                (look, Need { turn: away + need.turn.max(0.0), ahead: 0.0, at_the_start: false })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use benskin_sim::{clutter::Clutter, map::BuildingKind};

    use super::*;
    use crate::{ground::Shape, town_view::built::all_things};

    const HOUSE: Look = Look::Building(BuildingKind::House, 0);
    const LAMP: Look = Look::Lamp;

    fn need(look: Look, away: f32, level: Level) -> Option<Need> {
        let standing = [Standing { at: Vec2::new(away, 0.0), look }];
        needs(&standing, Vec2::ZERO, level).get(&look).copied()
    }

    #[test]
    fn a_phone_loads_a_house_before_it_shows_and_lets_it_go_later() {
        let at = |away| need(HOUSE, away, Level::Light).unwrap();
        assert!(at(100.0).at_the_start && at(100.0).loads());
        assert!(!at(400.0).at_the_start && at(400.0).loads());
        assert!(!at(500.0).loads() && at(500.0).stays());
        assert!(!at(600.0).stays());
    }

    #[test]
    fn a_computer_loads_every_house_of_the_map_but_the_near_ones_first() {
        let at = |away| need(HOUSE, away, Level::Strong).unwrap();
        assert!(at(1_500.0).loads() && !at(1_500.0).at_the_start);
        assert!(at(200.0).turn < at(1_500.0).turn);
        // The haze hides it on the lowest level of a computer.
        assert!(!need(HOUSE, 1_500.0, Level::Medium).unwrap().loads());
    }

    #[test]
    fn a_thing_that_only_shows_close_by_loads_late() {
        assert!(!need(LAMP, 600.0, Level::Strong).unwrap().loads());
        assert!(need(LAMP, 100.0, Level::Strong).unwrap().at_the_start);
        let kept = Look::Beside(Clutter::ALL[0]);
        assert_eq!(need(kept, 10.0, Level::Light), None);
    }

    #[test]
    fn a_light_level_asks_for_the_plain_tree() {
        let map = Map::first(21);
        let trees = |level| {
            needs(&standing_on(&map, &all_things(&map, &Shape::default())), Vec2::ZERO, level)
                .into_keys()
                .filter(|look| matches!(look, Look::Tree(_)))
                .count()
        };
        assert_eq!(trees(Level::Light), 0);
        assert!(trees(Level::Strong) > 0);
        assert!(need(Look::Object(ObjectKind::LargeTree), 50.0, Level::Light).is_some());
    }

    #[test]
    fn what_the_player_soon_sees_comes_before_what_a_crash_throws() {
        let far = need(HOUSE, 800.0, Level::Strong).unwrap();
        let farther = need(HOUSE, 1_500.0, Level::Strong).unwrap();
        let mut all = [Need::LAST, farther, Need::ANY_TIME, far, Need::NOW];
        all.sort_by(Need::order);
        assert_eq!(all, [Need::NOW, far, Need::ANY_TIME, farther, Need::LAST]);
    }

    #[test]
    fn what_a_crash_throws_is_always_there() {
        let needs = needs(&[], Vec2::ZERO, Level::Light);
        assert!(needs[&Look::Ware(wares::CONE)].loads());
    }
}
