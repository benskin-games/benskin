//! People who come out to see what happened: a hard crash, or someone who calls for help against a
//! thief. They look for a while, one of them comes right up to help, and they all go home again.
//!
//! Places are in metres, as `(x, z)` on the ground.

use crate::{noise::Blow, way_home::Ways};

type Place = (f32, f32);

/// How far away people still come from, in metres.
const COME_FROM: f32 = 34.0;
/// How far from it those stand who help, and those who look, in metres.
const HELPS: [f32; 2] = [1.3, 1.7];
const LOOKS: [f32; 5] = [2.8, 3.8, 4.8, 5.8, 6.8];
/// The same for those who stand around someone and want something.
const AROUND: [f32; 4] = [2.4, 3.4, 4.4, 5.4];
/// They run there: this many times faster than they walk.
const HURRIES: f32 = 2.5;
/// They go out of the door after this long, at least and at most, in seconds.
const COMES_AFTER: (f32, f32) = (0.3, 1.8);
/// How long they stay, at least and at most, in seconds.
const STAYS: (f32, f32) = (9.0, 17.0);
/// How long they still look after someone who is gone, in seconds.
const LOOKS_AFTER: f32 = 2.5;

/// How many come for a crash like this, when there is room for `most`.
#[must_use]
pub fn come_for(blow: Blow, most: usize) -> usize {
    match blow {
        Blow::Scrape | Blow::Knock => 0,
        Blow::Crunch => most.div_ceil(2),
        Blow::Smash => most,
    }
}

/// How many come when someone calls for help against a thief.
#[must_use]
pub fn comes_for_help(most: usize) -> usize {
    most.div_ceil(2)
}

/// What one of them does now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Does {
    /// Still inside, for this much longer.
    Waits(f32),
    /// On the way.
    Comes,
    /// Stands there, for this much longer.
    Looks(f32),
    /// On the way home.
    Leaves,
    /// Behind the door.
    IsHome,
}

/// Those who are about to come out, from the nearest doors. The first one comes to help.
#[derive(Debug, Clone)]
pub struct Crowd {
    /// What they want to see.
    at: Place,
    /// How many still come.
    left: usize,
    needs_help: bool,
    stands_around: bool,
    doors: std::vec::IntoIter<usize>,
    taken: Vec<Place>,
    dice: fastrand::Rng,
}

impl Crowd {
    /// This many people come to see what happened `at` this place.
    #[must_use]
    pub fn new(ways: &Ways, at: Place, many: usize, needs_help: bool, seed: u64) -> Self {
        let doors = ways.doors_near(at, COME_FROM).into_iter();
        let dice = fastrand::Rng::with_seed(seed);
        Self { at, left: many, needs_help, stands_around: false, doors, taken: Vec::new(), dice }
    }

    /// They want something from the one who stands there, so they stand all around, also on the road. Up to
    /// this many people come through each door.
    #[must_use]
    pub fn around(mut self, people: usize) -> Self {
        self.stands_around = true;
        self.doors = self.doors.as_slice().repeat(people).into_iter();
        self
    }

    /// The next one of them. To find a way takes time, so ask for one in each step.
    pub fn next(&mut self, ways: &Ways) -> Option<Onlooker> {
        self.left = self.left.checked_sub(1)?;
        let rings: &[f32] = match (self.needs_help, self.stands_around) {
            (true, _) => &HELPS,
            (false, true) => &AROUND,
            (false, false) => &LOOKS,
        };
        let on_the_road = self.needs_help || self.stands_around;
        let (at, helps, taken) = (self.at, self.needs_help, &self.taken);
        let way = self.doors.by_ref().find_map(|door| {
            let place = ways.view(door, at, rings, on_the_road, taken)?;
            ways.visit(door, place)
        })?;
        self.taken.extend(way.last());
        self.needs_help = false;
        let mut between = |(least, most): (f32, f32)| least + (most - least) * self.dice.f32();
        let does = Does::Waits(between(COMES_AFTER));
        Some(Onlooker { way, gone: 0.0, does, stays: between(STAYS), helps })
    }
}

/// Someone who came out to see.
#[derive(Debug, Clone, PartialEq)]
pub struct Onlooker {
    /// The corners of the way from the door to where they stand.
    way: Vec<Place>,
    /// How far along it they are, in metres.
    gone: f32,
    does: Does,
    stays: f32,
    helps: bool,
}

impl Onlooker {
    /// Where they are.
    #[must_use]
    pub fn place(&self) -> Place {
        let mut left = self.gone;
        for leg in self.way.windows(2) {
            let (from, to) = (leg[0], leg[1]);
            let metres = length(from, to);
            if left < metres {
                let share = left / metres;
                return (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
            }
            left -= metres;
        }
        self.way.last().copied().unwrap_or_default()
    }

    /// What they do.
    #[must_use]
    pub fn does(&self) -> Does {
        self.does
    }

    /// Whether they come right up to it.
    #[must_use]
    pub fn helps(&self) -> bool {
        self.helps
    }

    /// There is nothing more to see.
    pub fn loses_interest(&mut self) {
        if let Does::Looks(left) = self.does {
            self.does = Does::Looks(left.min(LOOKS_AFTER));
        }
        self.stays = self.stays.min(LOOKS_AFTER);
    }

    /// They wait for something, and stay.
    pub fn stays_on(&mut self) {
        if let Does::Looks(left) = self.does {
            self.does = Does::Looks(left.max(LOOKS_AFTER));
        }
        self.stays = self.stays.max(LOOKS_AFTER);
    }

    /// Something frightens them: they go home at once.
    pub fn flees(&mut self) {
        self.does = match self.does {
            Does::Waits(_) => Does::IsHome,
            Does::Comes | Does::Looks(_) => Does::Leaves,
            other => other,
        };
    }

    /// Lets them act for some `seconds`. They walk this fast, in metres per second.
    pub fn step(&mut self, walks: f32, seconds: f32) {
        let whole: f32 = self.way.windows(2).map(|leg| length(leg[0], leg[1])).sum();
        match self.does {
            Does::Comes => self.gone = (self.gone + HURRIES * walks * seconds).min(whole),
            Does::Leaves => self.gone = (self.gone - walks * seconds).max(0.0),
            _ => {}
        }
        self.does = match self.does {
            Does::Waits(left) if left > seconds => Does::Waits(left - seconds),
            Does::Waits(_) => Does::Comes,
            Does::Comes if self.gone >= whole => Does::Looks(self.stays),
            Does::Looks(left) if left > seconds => Does::Looks(left - seconds),
            Does::Looks(_) => Does::Leaves,
            Does::Leaves if self.gone <= 0.0 => Does::IsHome,
            other => other,
        };
    }
}

fn length(one: Place, other: Place) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        map::{BuildingKind, HALF_WIDTH, Map},
        way_home::Door,
    };

    const STEP: f32 = 1.0 / 64.0;
    const WALKS: f32 = 1.4;

    fn town() -> (Map, Ways) {
        let map = Map::first(1);
        let homes = map.buildings().into_iter().filter(|it| {
            matches!(it.kind, BuildingKind::House | BuildingKind::Shop | BuildingKind::Bar)
        });
        let doors = homes.filter_map(|it| Door::of(&it, &[(0.0, 2.5)])).collect();
        let ways = Ways::of(&map, doors, &[]);
        (map, ways)
    }

    /// Those who come for a crash on the road, in a part of the town with houses.
    fn crowd() -> ((f32, f32), Vec<Onlooker>) {
        let (map, ways) = town();
        let street = map.streets[0];
        let places = (1..20_u8).map(|number| street.point(15.0 * f32::from(number), 1.0));
        let all = places.map(|at| {
            (at, {
                let mut crowd = Crowd::new(&ways, at, 5, true, 3);
                std::iter::from_fn(|| crowd.next(&ways)).collect::<Vec<_>>()
            })
        });
        all.max_by_key(|(_, all)| all.len()).unwrap()
    }

    #[test]
    fn a_harder_crash_brings_more_people_and_a_scrape_nobody() {
        let blows = [Blow::Scrape, Blow::Knock, Blow::Crunch, Blow::Smash];
        assert_eq!(blows.map(|blow| come_for(blow, 5)), [0, 0, 3, 5]);
    }

    #[test]
    fn one_helps_and_the_others_look_from_beside_the_road_with_room_between_them() {
        let (map, _) = town();
        let (at, mut all) = crowd();
        assert_eq!(all.len(), 5);
        for _ in 0..64 * 14 {
            all.iter_mut().for_each(|it| it.step(WALKS, STEP));
        }
        let there: Vec<_> = all.iter().filter(|it| matches!(it.does(), Does::Looks(_))).collect();
        assert!(there.len() >= 3, "{all:?}");
        for one in &there {
            let away = length(one.place(), at);
            assert!(if one.helps() { away < 2.0 } else { (2.5..7.5).contains(&away) }, "{away}");
            let (x, z) = one.place();
            let on_the_road = map.streets.iter().any(|it| it.area(HALF_WIDTH).contains(x, z));
            assert!(one.helps() || !on_the_road);
            let alone = |other: &&Onlooker| length(one.place(), other.place()) > 0.9;
            assert!(there.iter().filter(|it| **it != *one).all(alone));
        }
        assert_eq!(all.iter().filter(|it| it.helps()).count(), 1);
    }

    #[test]
    fn a_crowd_stands_all_around_with_room_between_them() {
        let (map, ways) = town();
        let at = map.streets[0].point(60.0, 0.0);
        let mut crowd = Crowd::new(&ways, at, 8, true, 1).around(4);
        let all: Vec<_> = std::iter::from_fn(|| crowd.next(&ways)).collect();
        assert_eq!(all.len(), 8);
        let ends: Vec<_> = all.iter().filter_map(|it| it.way.last().copied()).collect();
        for (number, end) in ends.iter().enumerate() {
            assert!(ends[..number].iter().all(|other| length(*other, *end) > 0.9), "{ends:?}");
            assert!(length(*end, at) < 6.0, "{ends:?}");
        }
    }

    #[test]
    fn they_all_go_home_through_the_door_they_came_from() {
        let (_, mut all) = crowd();
        let doors: Vec<_> = all.iter().map(Onlooker::place).collect();
        for _ in 0..64 * 90 {
            all.iter_mut().for_each(|it| it.step(WALKS, STEP));
        }
        assert!(all.iter().all(|it| it.does() == Does::IsHome));
        assert_eq!(all.iter().map(Onlooker::place).collect::<Vec<_>>(), doors);
    }

    #[test]
    fn they_leave_early_when_there_is_nothing_to_see_and_at_once_when_afraid() {
        let (_, all) = crowd();
        let mut one = all[0].clone();
        while !matches!(one.does(), Does::Looks(_)) {
            one.step(WALKS, STEP);
        }
        let mut other = one.clone();
        one.loses_interest();
        (0..64 * 3).for_each(|_| one.step(WALKS, STEP));
        assert_eq!(one.does(), Does::Leaves);
        other.flees();
        assert_eq!(other.does(), Does::Leaves);
    }
}
