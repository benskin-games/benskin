//! Speed, and stops for clients, goats and herds.

use super::*;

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
fn a_rider_who_cuts_in_has_the_client_in_half_the_time() {
    let sight = Sight { across: 0.0, speed: 0.0, hazards: &[], bikes: &[], client: Some(1.0) };
    let waits = |cuts_in| {
        let mut rider = Rider::new(Manner::Ordinary, 1);
        rider.cut_in(cuts_in);
        assert!(!rider.bargains());
        let beats = (0..200).take_while(|_| {
            rider.choose(&sight, BEAT);
            assert!(rider.bargains() != rider.took_the_client());
            !rider.took_the_client()
        });
        beats.count() as f32 * BEAT
    };
    let (usual, short) = (waits(false), waits(true));
    assert!((short * 2.0 - usual).abs() < 0.3, "{short} s, {usual} s");
}

#[test]
fn people_wait_beside_the_road_on_both_sides_and_all_along_it() {
    let places: Vec<_> = (0..200).map(|turn| waiting_place(3, turn, 500.0)).collect();
    assert!(places.iter().all(|(across, _)| across.abs() > ROAD_HALF_WIDTH + 0.5));
    assert!(places.iter().any(|place| place.0 > 0.0) && places.iter().any(|place| place.0 < 0.0));
    assert!(places.iter().all(|(_, along)| (0.0..500.0).contains(along)));
    assert!(
        places.iter().any(|place| place.1 < 50.0) && places.iter().any(|place| place.1 > 450.0)
    );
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
fn a_rider_who_hears_a_crash_slows_down_for_a_while() {
    let mut rider = Rider::new(Manner::Ordinary, 1);
    let calm = ride(&mut rider, &Scene::default(), 5.0).last().unwrap().speed;
    rider.hears(4.0);
    let careful = ride(&mut rider, &Scene::default(), 3.5).last().unwrap().speed;
    let after = ride(&mut rider, &Scene::default(), 8.0).last().unwrap().speed;
    assert!(careful < 0.7 * calm && after > 0.9 * calm, "{calm}, {careful}, {after}");
}
