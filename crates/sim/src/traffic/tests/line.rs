//! The line on the road, around hazards and beside other bikes.

use super::*;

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
        let sight =
            Sight { across: rider.home(), speed: 4.9, hazards: &hazards, bikes: &[], client: None };
        for choice in choices(&mut rider, &sight, 3.0) {
            let edge = choice.line.abs() + Manner::WithMattress.half_width();
            assert!(edge <= ROAD_HALF_WIDTH, "seed {seed} reaches {edge}");
        }
    }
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
fn steering_turns_towards_the_line_forwards_and_in_reverse() {
    assert!(steer_towards(1.0, 0.0, 0.0, 8.0) < 0.0, "the line is on the right");
    assert!(steer_towards(-1.0, 0.0, 0.0, 8.0) > 0.0, "the line is on the left");
    assert!(
        steer_towards(1.0, 0.0, 0.0, -3.0) < 0.0,
        "in reverse, the back of the bike goes right"
    );
}
