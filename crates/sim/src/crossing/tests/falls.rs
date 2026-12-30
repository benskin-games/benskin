//! Someone whom a bike knocks over.

use super::*;
use crate::turbo;

/// Someone in the middle of the road, and a bike at full speed that is about to touch them.
fn knocked(kind: Kind) -> (Party, Bike) {
    let mut party = Party::new(kind, 1);
    party.members[0].across = 0.0;
    (party, bike(0.0, 6.0, -TOP_SPEED))
}

#[test]
fn whoever_is_knocked_over_slides_lies_there_gets_up_and_goes_on() {
    let (mut party, mut bike) = knocked(Kind::Walker);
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
fn a_child_who_is_hit_lies_there_and_gets_up_like_everyone_else() {
    let (mut party, mut bike) = knocked(Kind::Pupils);
    let mut lay = 0.0;
    for _ in 0..(16.0 / STEP) as u32 {
        party.step(&[bike], STEP);
        bike.along -= TOP_SPEED * STEP;
        lay += if party.members[0].down.is_some() { STEP } else { 0.0 };
    }
    assert!((7.0..13.0).contains(&lay), "{lay} s");
    assert!(party.members.iter().all(|it| it.down.is_none()));
}

#[test]
fn nobody_on_the_road_gets_away_from_a_bike_that_does_not_brake() {
    for who in [Kind::Walker, Kind::Pupils] {
        for speed in [3.0, 6.0, 9.0, TOP_SPEED, turbo::TOP_SPEED] {
            let (mut party, _) = knocked(who);
            // Half a second away: whoever just goes on walking is still in its way then.
            let mut bike = bike(0.0, 0.5 * speed + 1.2, -speed);
            let fell = (0..(4.0 / STEP) as u32).any(|_| {
                party.step(&[bike], STEP);
                bike.along -= speed * STEP;
                party.members[0].down.is_some()
            });
            assert!(fell, "{who:?} at {speed} m/s");
        }
    }
}

#[test]
fn a_bike_that_comes_back_does_not_ride_over_someone_who_lies_there() {
    let (mut party, mut first) = knocked(Kind::Walker);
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
