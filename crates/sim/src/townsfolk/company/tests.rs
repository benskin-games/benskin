use super::*;
use crate::{
    map::{BuildingKind, Map},
    region::Region,
    townsfolk::{Walker, people, share_outside, wanted},
    way_home::Door,
};

const STEP: f32 = 1.0 / 64.0;

struct Town {
    haunts: Haunts,
    ways: Ways,
}

fn town() -> Town {
    use BuildingKind::{Bar, House, Shop, TwoStorey};
    let map = Map::first(21);
    let homes = map.buildings().into_iter();
    let homes = homes.filter(|it| matches!(it.kind, Bar | House | Shop | TwoStorey));
    let doors = homes.filter_map(|it| Door::of(&it, &[(0.0, 1.0)])).collect();
    Town { haunts: Haunts::of(&map), ways: Ways::of(&map, doors, &[]) }
}

impl Town {
    fn near(&self, at: Place, count: usize) -> Vec<Company> {
        let numbers = wanted(&self.haunts, (at, 90.0), count, |_| 1.0, |_| false);
        let mut taken: Vec<Place> = Vec::new();
        let mut out = Vec::new();
        for number in numbers {
            let id = (number as u32, number as u64);
            let haunt = &self.haunts.all()[number];
            if let Some(company) = Company::at(id, haunt, 10.0, &self.ways, &taken) {
                taken.push(company.goal());
                out.push(company);
            }
        }
        out
    }

    /// Lets them live for some seconds, and hands every step to `look`.
    fn live(
        &self,
        people: &mut Vec<Company>,
        seconds: u16,
        vehicles: &[Vehicle],
        mut look: impl FnMut(&[Company]),
    ) {
        for _ in 0..u32::from(seconds) * 64 {
            let others: Vec<_> = people
                .iter()
                .flat_map(|it| it.members.iter().map(|one| (it.number, one.at)))
                .collect();
            let taken: Vec<_> = people.iter().map(Company::goal).collect();
            if let Some(company) = people.iter_mut().find(|it| it.wants_to_go()) {
                company.think(&self.haunts, &self.ways, &taken);
            }
            let seen = Seen { vehicles, others: &others };
            people.iter_mut().for_each(|it| it.step(STEP, 1.0, seen));
            people.retain(|it| it.does() != Does::IsHome);
            look(people);
        }
    }
}

const TRADE: Place = (0.0, 0.0);

#[test]
fn a_busy_street_has_many_people_and_a_road_out_almost_none() {
    let town = town();
    let count = |at| wanted(&town.haunts, (at, 90.0), 500, |_| 1.0, |_| false).len();
    assert!(count(TRADE) >= 20, "{}", count(TRADE));
    let on_the_road_out = count((1100.0, -1006.0));
    assert!(on_the_road_out * 4 <= count(TRADE), "{on_the_road_out}");
}

#[test]
fn most_people_walk_somewhere_and_some_stand() {
    let town = town();
    let mut people = town.near(TRADE, 40);
    assert!(people.len() >= 15, "{}", people.len());
    let start: Vec<_> = people.iter().map(|it| (it.number, it.members[0].at)).collect();
    let (mut walked, mut stood) = (0, 0);
    town.live(&mut people, 40, &[], |people| {
        walked += people.iter().filter(|it| it.does() == Does::Walks).count();
        stood += people.iter().filter(|it| matches!(it.does(), Does::Stands(..))).count();
    });
    assert!(walked > stood / 2 && stood > walked / 8, "{walked} walked, {stood} stood");
    let moved = people.iter().filter(|it| {
        let from = start.iter().find(|one| one.0 == it.number);
        from.is_some_and(|one| length(minus(one.1, it.members[0].at)) > 5.0)
    });
    assert!(moved.count() * 2 > people.len());
}

#[test]
fn nobody_walks_through_a_wall_or_another_person() {
    let town = town();
    let mut people = town.near(TRADE, 40);
    let (mut steps, mut touches, mut inside) = (0, 0, 0);
    town.live(&mut people, 40, &[], |people| {
        steps += people.len();
        for company in people {
            let way = company.way.as_ref().filter(|_| company.does() == Does::Walks);
            let is_outside = way.is_some_and(|way| way.from_a_door(company.gone) > 2.0);
            let at = company.members[0].at;
            inside += usize::from(is_outside && way.is_some_and(|way| !way.is_free(at)));
            touches += people
                .iter()
                .filter(|it| it.number < company.number)
                .flat_map(|it| &it.members)
                .filter(|it| length(minus(it.at, at)) < 0.35)
                .count();
        }
    });
    assert!(inside * 200 < steps, "{inside} of {steps} in a wall");
    assert!(touches * 200 < steps, "{touches} of {steps} in another person");
}

#[test]
fn everyone_goes_home_when_asked() {
    let town = town();
    let mut people = town.near(TRADE, 12);
    people.iter_mut().for_each(Company::go_home);
    let before = people.len();
    town.live(&mut people, 130, &[], |_| {});
    assert!(people.len() * 4 <= before, "{} of {before} are still out", people.len());
}

/// Someone alone who stands beside the street.
fn alone(town: &Town, who: Walker) -> Company {
    let mut company = town.near(TRADE, 40).into_iter().find(|it| it.members.len() == 1).unwrap();
    company.does = Does::Stands(HauntKind::Roadside, 60.0);
    (company.members[0].who, company.members[0].number) = (who, 0);
    company
}

/// How near a vehicle of this speed comes to the middle of someone who stands in its way.
fn nearest(town: &Town, who: Walker, speed: f32, knocks: bool) -> f32 {
    let mut company = alone(town, who);
    let at = company.members[0].at;
    let start = (at.0 + 0.1, at.1 + 4.0 * speed);
    let mut comes = Vehicle { at: start, velocity: (0.0, -speed), half_width: 0.4, knocks };
    let mut nearest = f32::MAX;
    for _ in 0..(8 * 64) {
        company.step(STEP, 1.0, Seen { vehicles: &[comes], others: &[] });
        comes.at.1 += comes.velocity.1 * STEP;
        nearest = nearest.min(length(minus(comes.at, company.members[0].at)));
    }
    assert!(length(minus(company.members[0].at, at)) < 0.1, "they go back to their place");
    nearest
}

#[test]
fn people_jump_out_of_the_way_of_a_car() {
    let town = town();
    for (who, speed) in [(Walker::Man, 7.0), (Walker::Child, 5.0)] {
        let nearest = nearest(&town, who, speed, false);
        assert!(nearest > 0.8, "{who:?}: {nearest} m at {speed} m/s");
    }
}

#[test]
fn nobody_gets_away_from_a_bike_that_rides() {
    let town = town();
    for who in Walker::ALL {
        for speed in [3.0, 7.0, 14.0] {
            let nearest = nearest(&town, who, speed, true);
            assert!(nearest < 0.4, "{who:?}: {nearest} m at {speed} m/s");
        }
    }
}

#[test]
fn the_others_wait_for_someone_who_fell() {
    let town = town();
    let mut company = town.near(TRADE, 40).into_iter().find(|it| it.members.len() == 2).unwrap();
    while company.does() != Does::Walks || company.gone < 2.0 {
        if company.wants_to_go() {
            company.think(&town.haunts, &town.ways, &[]);
        }
        company.step(STEP, 1.0, Seen::default());
    }
    let (gone, home) = (company.gone, company.members[1].at);
    let lies = (home.0 + 0.5, home.1);
    for _ in 0..(10 * 64) {
        company.strays(1, Some(lies));
        company.step(STEP, 1.0, Seen::default());
    }
    assert!(company.misses_someone() && company.members[1].at == lies);
    assert!((company.gone - gone).abs() < 1e-3, "the other one walks on");
    company.strays(1, None);
    (0..64).for_each(|_| company.step(STEP, 1.0, Seen::default()));
    assert!(company.gone > gone + 0.5, "they do not go on");
}

#[test]
fn people_make_room_for_a_bike_that_creeps_and_stand_still_beside_it() {
    let town = town();
    let mut company = town.near(TRADE, 40).into_iter().find(|it| it.members.len() == 1).unwrap();
    company.does = Does::Stands(HauntKind::Roadside, 60.0);
    let at = company.members[0].at;
    let mut bike = Vehicle {
        at: (at.0 + 0.1, at.1 + 3.0),
        velocity: (0.0, -1.0),
        half_width: 0.3,
        knocks: true,
    };
    for step in 0..(6 * 64) {
        let before = company.members[0].at;
        company.step(STEP, 1.0, Seen { vehicles: &[bike], others: &[] });
        let now = company.members[0].at;
        assert!(length(minus(bike.at, now)) > 1.0);
        if step < 3 * 64 {
            bike.at.1 += bike.velocity.1 * STEP;
        } else {
            bike.velocity = (0.0, 0.0);
            assert!(step < 4 * 64 || length(minus(before, now)) < 1e-3, "they tremble");
        }
    }
}

#[test]
fn nobody_steps_on_a_road_in_front_of_a_car() {
    let town = town();
    let car = Vehicle { at: (2.0, 60.0), velocity: (0.0, -10.0), half_width: 0.9, knocks: false };
    let ways = &town.ways;
    let way = ways.stroll(End::At((6.0, 20.0)), End::At((-6.0, 20.0)));
    let way = way.unwrap();
    let (from, _) = way.next_road(0.0).unwrap();
    let may = |vehicles: &[Vehicle]| may_cross(&way, from - 0.4, 1.3, vehicles);
    assert!(may(&[]) && !may(&[car]));
    let gone = Vehicle { at: (2.0, -10.0), ..car };
    let parked = Vehicle { velocity: (0.0, 0.0), ..car };
    assert!(may(&[gone, parked]));
}

#[test]
fn people_come_out_of_a_door() {
    let town = town();
    let near = wanted(&town.haunts, (TRADE, 90.0), 60, |_| 1.0, |_| false);
    let mut company = near
        .into_iter()
        .find_map(|it| Company::from_a_door((1, 1), &town.haunts.all()[it], 10.0, &town.ways, &[]))
        .unwrap();
    let start = company.members[0].at;
    assert!(!town.ways.has_room(start, 0.0), "they start inside");
    for _ in 0..(60 * 64) {
        company.step(STEP, 1.0, Seen::default());
        if company.does() != Does::Walks {
            break;
        }
    }
    assert!(matches!(company.does(), Does::Stands(..)));
}

#[test]
fn few_people_are_out_at_night_and_in_the_rain() {
    let [noon, night, rain] = [(12.5, false), (22.0, false), (12.5, true)]
        .map(|(hour, rains)| share_outside(hour, rains, false));
    assert!(night < noon / 4.0 && rain < noon / 2.0);
    assert!(share_outside(22.0, false, true) > night, "where bars are open");
}

#[test]
fn children_sleep_at_night() {
    let mut dice = fastrand::Rng::with_seed(4);
    let mut young = |hour| {
        (0..300)
            .flat_map(|_| people::together(&mut dice, hour, false))
            .filter(|it| it.is_young())
            .count()
    };
    assert_eq!(young(21.0), 0);
    assert!(young(7.0) > 50);
}

#[test]
fn whoever_is_out_stays_when_the_player_moves_a_little() {
    let town = town();
    let out = wanted(&town.haunts, (TRADE, 90.0), 20, |_| 1.0, |_| false);
    let next = wanted(&town.haunts, ((0.0, -8.0), 99.0), 20, |_| 1.0, |it| out.contains(&it));
    let stays = next.iter().filter(|it| out.contains(it)).count();
    assert!(stays >= 17, "{stays} of 20");
}

/// People at the tables around a place.
fn guests_near(town: &Town, at: Place) -> Vec<(Haunt, Company)> {
    let tables =
        town.haunts.around(at, 0.0, 400.0).map(|number| (number, town.haunts.all()[number]));
    let tables = tables.filter(|it| it.1.kind == HauntKind::Table);
    let sit = |(number, haunt): (usize, Haunt)| {
        let id = (number as u32, number as u64);
        Company::at(id, &haunt, 20.0, &town.ways, &[]).map(|it| (haunt, it))
    };
    tables.filter_map(sit).collect()
}

#[test]
fn guests_sit_on_the_chairs_of_a_bar_and_look_at_the_table() {
    let (town, map) = (town(), Map::first(21));
    let guests = guests_near(&town, TRADE);
    assert!(guests.len() >= 6, "{}", guests.len());
    let terraces = map.buildings().into_iter().filter(|it| it.kind == BuildingKind::Terrace);
    let terraces: Vec<_> = terraces.map(|it| it.area).collect();
    for (table, mut company) in guests {
        assert_eq!(company.does(), Does::Sits);
        assert!(company.members.iter().all(|it| !it.who.is_young()));
        for _ in 0..640 {
            company.step(STEP, 1.0, Seen::default());
        }
        for member in &company.members {
            let to = minus(table.at, member.at);
            assert!(terraces.iter().any(|it| it.contains(member.at.0, member.at.1)));
            assert!((0.6..0.8).contains(&length(to)));
            assert!(to.0 * member.towards.0 + to.1 * member.towards.1 > 0.6, "{member:?}");
        }
    }
}

#[test]
fn guests_get_up_for_a_bike_that_creeps_up_to_them_and_then_walk_away() {
    let town = town();
    let (table, mut company) = guests_near(&town, TRADE).remove(0);
    let front = (-table.towards.1, table.towards.0);
    let at = (table.at.0 + front.0 * 3.0, table.at.1 + front.1 * 3.0);
    // A faster bike knocks them off their chairs.
    let velocity = (front.0 * -1.8, front.1 * -1.8);
    let bike = Vehicle { at, velocity, half_width: 0.4, knocks: true };
    company.step(STEP, 1.0, Seen { vehicles: &[bike], others: &[] });
    assert!(matches!(company.does(), Does::Stands(HauntKind::Roadside, _)), "{:?}", company.does());
    let mut people = vec![company];
    town.live(&mut people, 60, &[], |_| {});
    let gone = people.iter().all(|it| length(minus(it.members[0].at, table.at)) > 3.0);
    assert!(gone, "{people:?}");
}

#[test]
fn guests_get_up_when_a_bike_knocks_one_of_them_over() {
    let town = town();
    let guests = guests_near(&town, TRADE);
    let (_, mut company) = guests.into_iter().find(|it| it.1.members.len() == 2).unwrap();
    let chair = company.members[0].at;
    for _ in 0..(8 * 64) {
        company.strays(0, Some((chair.0 + 2.0, chair.1)));
        company.step(STEP, 1.0, Seen::default());
        assert_ne!(company.does(), Does::Sits, "they stay on their chairs");
    }
    assert_ne!(company.does(), Does::Walks, "the other one leaves");
    company.strays(0, None);
    let mut people = vec![company];
    town.live(&mut people, 60, &[], |_| {});
    let gone = people.iter().all(|it| length(minus(it.members[0].at, chair)) > 3.0);
    assert!(gone, "{people:?}");
}

#[test]
fn nobody_else_stands_where_guests_get_up() {
    let town = town();
    let of = |is_a_table: bool| {
        let all = town.haunts.all().iter();
        all.filter(move |it| (it.kind == HauntKind::Table) == is_a_table)
    };
    for table in of(true) {
        let (front, _) = before_the_table(table.at, table.towards);
        let near = of(false).find(|it| length(minus(it.at, front)) < 1.6);
        assert_eq!(near, None, "in front of the table at {:?}", table.at);
    }
}

#[test]
fn the_street_of_the_lycee_is_full_of_pupils_when_school_is_out() {
    let map = Map::of(Region::LargeTown, 1);
    let haunts = Haunts::of(&map);
    let gate = map.buildings().into_iter().find(|it| it.kind == BuildingKind::LyceeGate).unwrap();
    let gate = gate.area.middle();
    let mut dice = fastrand::Rng::with_seed(4);
    let mut pupils = |hour| {
        let share = |it: &Haunt| it.share(hour, false);
        let numbers = wanted(&haunts, (gate, 40.0), 24, share, |_| false);
        let companies = numbers.into_iter().map(|it| {
            let by_a_school = haunts.all()[it].is_by_a_school;
            people::together(&mut dice, hour, by_a_school)
        });
        companies.flatten().filter(|it| *it == Walker::Pupil).count()
    };
    let (noon, morning) = (pupils(12.5), pupils(10.0));
    assert!(noon >= 30, "{noon} at noon");
    assert_eq!(morning, 0, "they are in class");
}
