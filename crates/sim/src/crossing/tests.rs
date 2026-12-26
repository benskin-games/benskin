use super::bike::WEAK_BRAKES;
use super::*;
use crate::{
    comfort::{Comfort, Mood},
    noise::Reaction,
    riding::TOP_SPEED,
    slip::DRY,
};

mod falls;

const STEP: f32 = 1.0 / 64.0;
const SEEDS: u64 = 40;
const LINES: [f32; 5] = [-3.0, -1.5, 0.0, 1.5, 3.0];
const CAREFUL: f32 = 4.2;

fn bike(across: f32, along: f32, speed: f32) -> Bike {
    Bike {
        across,
        along,
        speed_across: 0.0,
        speed_along: speed,
        half_width: 0.3,
        half_length: 0.95,
        grip: DRY,
    }
}

fn overlaps(bike: &Bike, member: &Member) -> bool {
    (bike.across - member.across).abs() < bike.half_width + member.who.half_length()
        && (bike.along - member.along).abs() < bike.half_length + member.who.half_width()
}

/// What happened while one bike rode past one party.
#[derive(Debug, Default)]
struct Ride {
    /// Who the bike went through.
    touched: Vec<Who>,
    scares: u8,
    /// Whether someone was on the road when the bike was less than 25 m away.
    met: bool,
}

/// Rides past a party from a place across and along the road. A careful rider brakes with the
/// weakest brakes, half a second after someone steps on the road.
fn ride(kind: Kind, seed: u64, start: (f32, f32), speed: f32, careful: bool) -> Ride {
    let mut party = Party::new(kind, seed);
    let mut bike = bike(start.0, start.1, -speed);
    let (mut seen, mut result) = (0.0, Ride::default());
    for _ in 0..(20.0 / STEP) as u32 {
        result.scares += u8::from(party.step(&[bike], STEP).is_some());
        let on_the_road = party.members().iter().any(Member::is_on_the_road);
        result.met |= on_the_road && (0.0..25.0).contains(&bike.along);
        if on_the_road && bike.along > 0.0 {
            seen += STEP;
        }
        if careful && seen > 0.5 {
            bike.speed_along = (bike.speed_along + WEAK_BRAKES * STEP).min(0.0);
        }
        bike.along += bike.speed_along * STEP;
        let through = party.members().iter().filter(|member| overlaps(&bike, member));
        result.touched.extend(through.map(|member| member.who));
        if bike.along < -10.0 {
            break;
        }
    }
    result
}

fn rides(speed: f32, careful: bool) -> impl Iterator<Item = (String, Ride)> {
    Kind::ALL.into_iter().flat_map(move |kind| {
        (0..SEEDS).flat_map(move |seed| {
            LINES.into_iter().map(move |line| {
                let name = format!("{kind:?}, seed {seed}, line {line}, speed {speed}");
                // Some arrive just when a party wants to start.
                let from = 26.0 + 1.5 * seed as f32;
                (name, ride(kind, seed, (line, from), speed, careful))
            })
        })
    })
}

#[test]
fn people_who_flee_cross_faster_and_calm_down_on_the_other_side() {
    let crossing_time = |flees: bool| {
        let mut party = Party::new(Kind::Walker, 3);
        if flees {
            party.flee();
        }
        let from = party.side;
        let steps = (0..64 * 60).take_while(|_| {
            party.step(&[], STEP);
            party.side == from
        });
        (steps.count() as f32 * STEP, party.members[0].hurry)
    };
    let ((calm, _), (fled, hurry)) = (crossing_time(false), crossing_time(true));
    assert!(fled < 0.6 * calm, "{fled} s against {calm} s");
    assert_eq!(hurry, 1.0);
}

#[test]
fn a_player_who_brakes_in_time_never_reaches_anyone() {
    for speed in [CAREFUL, 9.0, TOP_SPEED] {
        for (name, ride) in rides(speed, true) {
            assert!(ride.touched.is_empty() && ride.scares == 0, "{name}: {ride:?}");
        }
    }
}

#[test]
fn everyone_gets_away_from_a_bike_that_never_brakes_below_40_km_h() {
    for speed in [CAREFUL, 9.0, 10.5] {
        for (name, ride) in rides(speed, false) {
            assert!(ride.touched.iter().all(|who| who.is_solid()), "{name}: {ride:?}");
        }
    }
}

#[test]
fn at_full_speed_some_grown_ups_fall_and_never_a_child() {
    let mut fell = 0;
    for (name, ride) in rides(TOP_SPEED, false) {
        let ok = |who: &Who| who.is_solid() || who.may_fall();
        assert!(ride.touched.iter().all(ok), "{name}: {ride:?}");
        fell += u32::from(ride.touched.contains(&Who::Adult));
    }
    println!("{fell} adults fell");
    assert!(fell > 0);
}

#[test]
fn a_player_often_has_to_care_about_each_kind() {
    for kind in Kind::ALL {
        let met =
            (0..SEEDS).filter(|&seed| ride(kind, seed, (0.0, 85.0), TOP_SPEED, false).met).count();
        assert!(met as u64 * 3 > SEEDS, "{kind:?} was on the road in {met} of {SEEDS} rides");
    }
}

#[test]
fn a_bike_that_never_brakes_scares_some_people_but_only_once_each_time() {
    let scares: Vec<_> = rides(TOP_SPEED, false).map(|(_, ride)| ride.scares).collect();
    assert!(scares.contains(&1));
    assert!(scares.iter().all(|&scares| scares <= 1));
}

#[test]
fn everyone_shows_it_before_they_step_on_the_road() {
    for kind in Kind::ALL {
        for seed in 0..SEEDS {
            let mut party = Party::new(kind, seed);
            let mut shown = 0.0;
            while !party.members().iter().any(Member::is_on_the_road) {
                party.step(&[], STEP);
                shown += if party.faces().is_some() { STEP } else { 0.0 };
            }
            assert!(shown > NOTICE, "{kind:?}, seed {seed}: only {shown} s");
        }
    }
}

#[test]
fn everyone_gets_across_an_empty_road_and_comes_back() {
    for kind in Kind::ALL {
        let mut party = Party::new(kind, 7);
        let start: Vec<_> = party.members().iter().map(|member| member.across).collect();
        let mut sides = vec![start[0].signum()];
        for _ in 0..(120.0 / STEP) as u32 {
            party.step(&[], STEP);
            let across = party.members()[0].across;
            let all_off = party.members().iter().all(|member| !member.is_on_the_road());
            if all_off && sides.last() != Some(&across.signum()) {
                sides.push(across.signum());
            }
        }
        assert!(sides.len() > 2, "{kind:?} was only on the sides {sides:?}");
    }
}

#[test]
fn a_walker_stops_on_the_road_to_let_a_bike_pass() {
    let stopped = (0..SEEDS).any(|seed| {
        let mut party = Party::new(Kind::Walker, seed);
        let mut bike = bike(0.0, 85.0, -TOP_SPEED);
        (0..400).any(|_| {
            let scared = party.step(&[bike], STEP);
            assert_eq!(scared, None, "seed {seed}");
            bike.along -= TOP_SPEED * STEP;
            let walker = party.members()[0];
            walker.is_on_the_road() && walker.across.abs() < 3.5 && !walker.moves
        })
    });
    assert!(stopped);
}

#[test]
fn a_herd_waits_behind_a_bike_that_stands_in_its_way() {
    let mut party = Party::new(Kind::Herd, 3);
    let bike = bike(0.0, 0.0, 0.0);
    for _ in 0..(60.0 / STEP) as u32 {
        assert_eq!(party.step(&[bike], STEP), None);
        assert!(!party.members().iter().any(|member| overlaps(&bike, member)));
    }
    assert!(party.members().iter().any(Member::is_on_the_road));
}

#[test]
fn a_herd_and_a_handcart_go_on_past_a_bike_that_waits_right_beside_them() {
    for (kind, widest) in [(Kind::Herd, 1.35), (Kind::Handcart, 0.6)] {
        let mut party = Party::new(kind, 3);
        let from = party.members()[0].across.signum();
        let bike = bike(0.0, widest + 0.95, 0.0);
        let across = (0..(60.0 / STEP) as u32).any(|_| {
            party.step(&[bike], STEP);
            party.members().iter().all(|it| it.across.signum() != from && !it.is_on_the_road())
        });
        assert!(across, "{kind:?} never went past the bike");
    }
}

#[test]
fn people_walk_around_a_bike_that_stands_in_their_way() {
    for kind in [Kind::Walker, Kind::Pupils, Kind::ChildrenAtPlay, Kind::Hens] {
        let mut party = Party::new(kind, 3);
        let from = party.members()[0].across.signum();
        let bike = bike(0.0, 0.0, 0.0);
        let across = (0..(60.0 / STEP) as u32).any(|_| {
            party.step(&[bike], STEP);
            party.members().iter().all(|it| it.across.signum() != from && !it.is_on_the_road())
        });
        assert!(across, "{kind:?} never got around the bike");
    }
}

#[test]
fn zebus_never_walk_through_each_other() {
    let mut party = Party::new(Kind::Herd, 5);
    for _ in 0..(90.0 / STEP) as u32 {
        party.step(&[], STEP);
        let zebus: Vec<_> = party.members().iter().filter(|it| it.who == Who::Zebu).collect();
        for (at, one) in zebus.iter().enumerate() {
            for other in &zebus[at + 1..] {
                let apart = (one.across - other.across).abs() >= one.who.size()[0] - 0.01
                    || (one.along - other.along).abs() >= one.who.size()[2];
                assert!(apart, "{one:?} is in {other:?}");
            }
        }
    }
}

#[test]
fn a_ball_rolls_out_before_the_child() {
    let mut party = Party::new(Kind::ChildrenAtPlay, 1);
    let mut warned = 0.0;
    while !party.members()[1].is_on_the_road() {
        party.step(&[], STEP);
        warned += if party.members()[0].is_on_the_road() { STEP } else { 0.0 };
    }
    assert!(warned > 0.7, "only {warned} s between the ball and the child");
}

#[test]
fn the_same_seed_always_gives_the_same_steps() {
    let steps = || {
        let mut party = Party::new(Kind::Hens, 9);
        (0..2_000).for_each(|_| {
            party.step(&[], STEP);
        });
        party.members().to_vec()
    };
    assert_eq!(steps(), steps());
}

#[test]
fn a_scare_at_full_speed_worries_the_client_and_a_careful_one_does_not() {
    let after = |speed| {
        let mut client = Comfort::default();
        client.jolt(scare(speed));
        client.mood()
    };
    assert_eq!(after(TOP_SPEED), Mood::Worried);
    assert_eq!(after(CAREFUL), Mood::Calm);
}

#[test]
fn each_half_of_the_street_has_every_kind_far_from_the_start() {
    let map = Map::first(21);
    for seed in 0..SEEDS {
        let places = places(&map, seed, 12, 280.0, 30.0);
        for half in [-1.0, 1.0] {
            let mine: Vec<_> = places.iter().filter(|(_, z)| z * half > 0.0).collect();
            // Where the street has many corners, some find no room.
            let kinds = Kind::ALL.iter().filter(|kind| mine.iter().any(|(it, _)| it == *kind));
            let least = Kind::ALL.len() - 2;
            assert!(kinds.count() >= least, "seed {seed}: {mine:?}");
            assert!(mine.iter().all(|(_, z)| (30.0..280.0).contains(&z.abs())));
        }
    }
}

/// The rule of the places must hold for where the members really go.
#[test]
fn nobody_ever_walks_into_a_house_or_a_lamp() {
    let map = Map::first(21);
    let taken = taken(&map);
    for (number, (kind, z)) in (0..).zip(places(&map, 118, 12, 280.0, 30.0)) {
        let mut party = Party::new(kind, number);
        for _ in 0..(60.0 / STEP) as u32 {
            party.step(&[], STEP);
            for member in party.members() {
                let half = (member.who.half_length(), member.who.half_width());
                let body = Area::around((member.across, z + member.along), half);
                let free = taken.iter().all(|area| !area.overlaps(body));
                assert!(free, "{member:?} at {z} is in something");
            }
        }
    }
}

/// A party in the middle of the road, with nobody near.
fn on_the_road(kind: Kind) -> Party {
    let mut party = Party::new(kind, 3);
    let is_there = |party: &Party| party.members().iter().any(|it| it.across.abs() < 1.0);
    let steps = (0..64 * 120).take_while(|_| {
        party.step(&[], STEP);
        !is_there(&party)
    });
    assert!(steps.count() < 64 * 120, "{kind:?} never crosses");
    party
}

/// How far the first of them goes in this time.
fn goes(party: &mut Party, seconds: f32) -> f32 {
    let before = party.members()[0].across;
    (0..(seconds / STEP) as u32).for_each(|_| _ = party.step(&[], STEP));
    (party.members()[0].across - before).abs()
}

#[test]
fn a_noise_stops_those_on_the_road_for_a_moment_and_a_louder_one_makes_them_run() {
    let kind = Kind::Walker;
    let calm = goes(&mut on_the_road(kind), 0.6);
    let mut starts = on_the_road(kind);
    starts.hears(Reaction::Starts, 0.0, 2.6);
    assert!(goes(&mut starts, 0.6) < 0.05);
    assert!(goes(&mut starts, 0.6) > 0.5 * calm, "they go on after it");
    let mut flees = on_the_road(kind);
    flees.hears(Reaction::Flees, 0.0, 5.0);
    let fled = goes(&mut flees, 0.6);
    assert!(fled > 1.5 * calm, "{fled} and not {calm}");
}

#[test]
fn nobody_steps_on_the_road_while_a_noise_keeps_them() {
    for kind in Kind::ALL {
        let mut party = Party::new(kind, 5);
        let keeps = |party: &mut Party| {
            party.hears(Reaction::Starts, 0.0, 3.0);
            party.step(&[], STEP);
            party.members().iter().all(|it| !it.is_on_the_road())
        };
        assert!((0..64 * 60).all(|_| keeps(&mut party)), "{kind:?}");
    }
}

#[test]
fn people_who_wait_run_from_a_dog_on_their_side_and_let_one_on_the_other_side_be() {
    let crosses = |here: f32| {
        let mut party = Party::new(Kind::Walker, 5);
        party.step(&[], STEP);
        let side = party.members()[0].across.signum();
        party.hears(Reaction::Flees, here * side * 6.0, 5.0);
        goes(&mut party, 4.0)
    };
    assert!(crosses(1.0) > 3.0, "{}", crosses(1.0));
    assert!(crosses(-1.0) < 0.1);
}

#[test]
fn people_on_the_road_turn_around_when_a_dog_barks_ahead_of_them() {
    for (kind, turns) in [(Kind::Walker, true), (Kind::Pupils, true), (Kind::Handcart, false)] {
        let mut party = Party::new(kind, 5);
        while !party.members()[0].is_on_the_road() {
            party.step(&[], STEP);
        }
        let side = party.members()[0].across.signum();
        party.hears(Reaction::Flees, -side * 6.0, 5.0);
        (0..64 * 3).for_each(|_| _ = party.step(&[], STEP));
        let is_back =
            party.members().iter().all(|it| it.across * side > crate::traffic::ROAD_HALF_WIDTH);
        assert_eq!(is_back, turns, "{kind:?}: {:?}", party.members());
    }
}
