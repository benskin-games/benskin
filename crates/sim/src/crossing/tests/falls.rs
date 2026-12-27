//! Someone whom a bike knocks over.

use super::*;
use crate::turbo;

/// Someone in the middle of the road, and a bike at full speed that is about to touch them.
fn knocked(kind: Kind, careful: bool) -> (Party, Bike) {
    let mut party = Party::new(kind, 1);
    if careful {
        party.takes_care();
    }
    party.members[0].across = 0.0;
    (party, bike(0.0, 6.0, -TOP_SPEED))
}

#[test]
fn whoever_is_knocked_over_slides_lies_there_gets_up_and_goes_on() {
    let (mut party, mut bike) = knocked(Kind::Walker, false);
    let (mut lay, mut slid, mut last) = (0.0, 0.0_f32, party.members[0]);
    for _ in 0..(16.0 / STEP) as u32 {
        party.step(&[bike], STEP);
        bike.along -= TOP_SPEED * STEP;
        last = party.members[0];
        slid = slid.max(-last.along);
        lay += if last.down.is_some() { STEP } else { 0.0 };
    }
    assert!((7.0..13.0).contains(&lay), "{lay} s");
    assert!((1.5..5.0).contains(&slid), "{slid} m");
    assert!(last.down.is_none());
}

#[test]
fn a_mother_with_her_baby_always_gets_away() {
    let (mut party, mut bike) = knocked(Kind::Walker, true);
    for _ in 0..64 {
        party.step(&[bike], STEP);
        bike.along -= TOP_SPEED * STEP;
        assert!(!overlaps(&bike, &party.members[0]) && party.members[0].down.is_none());
    }
    assert!(Who::Adult.has_a_baby(3) && !Who::Adult.has_a_baby(4) && !Who::Child.has_a_baby(0));
}

#[test]
fn a_bike_that_comes_back_does_not_ride_over_someone_who_lies_there() {
    let (mut party, mut first) = knocked(Kind::Walker, false);
    while party.members[0].down.is_none() {
        party.step(&[first], STEP);
        first.along -= TOP_SPEED * STEP;
    }
    (0..64).for_each(|_| {
        party.step(&[], STEP);
    });
    let lies = party.members[0];
    let mut second = bike(lies.across, lies.along - 9.0, 9.0);
    for _ in 0..80 {
        party.step(&[second], STEP);
        second.along += 9.0 * STEP;
        assert!(!overlaps(&second, &party.members[0]), "{:?}", party.members[0]);
    }
}

#[test]
fn the_fastest_ride_never_touches_a_child() {
    for (name, ride) in rides(turbo::TOP_SPEED, false) {
        let ok = |who: &Who| who.is_solid() || who.may_fall();
        assert!(ride.touched.iter().all(ok), "{name}: {ride:?}");
    }
}
