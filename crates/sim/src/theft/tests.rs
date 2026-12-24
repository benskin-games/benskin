use super::*;

const STEP: f32 = 0.1;
/// A thief comes at once.
const UNLUCKY: f32 = 0.0;
const DARK_CORNER: Spot = Spot { lit: false, company: Company::Nobody };
const LIT_CORNER: Spot = Spot { lit: true, company: Company::Nobody };
const SHOP: Spot = Spot { lit: true, company: Company::Trader };
const STAND: Spot = Spot { lit: false, company: Company::Colleagues };
const SPOTS: [Spot; 6] = [
    DARK_CORNER,
    LIT_CORNER,
    SHOP,
    Spot { lit: false, ..SHOP },
    STAND,
    Spot { lit: true, ..STAND },
];

/// Leaves the bike for so many seconds, and says what happened when.
fn leave(parked: &mut Parked, spot: Spot, seconds: f32) -> Vec<(Event, f32)> {
    let steps = (seconds / STEP) as u32;
    (0..steps)
        .filter_map(|step| Some((parked.wait(spot, false, STEP)?, step as f32 * STEP)))
        .collect()
}

fn events(parked: &mut Parked, spot: Spot, seconds: f32) -> Vec<Event> {
    leave(parked, spot, seconds).into_iter().map(|(event, _)| event).collect()
}

/// Out of 1,000 bikes left for so long, how many are gone.
fn stolen(padlock: bool, spot: Spot, seconds: f32) -> usize {
    let is_gone = |bike: &u16| {
        let mut parked = Parked::new(padlock, f32::from(*bike) / 1_000.0);
        leave(&mut parked, spot, seconds);
        parked.thief() == Thief::RodeOff
    };
    (0..1_000).filter(is_gone).count()
}

#[test]
fn no_bike_goes_without_a_clue_and_a_noise_before() {
    for spot in SPOTS {
        for padlock in [false, true] {
            for chance in [0.0, 0.1, 0.5, 0.9, 1.0] {
                let seen = leave(&mut Parked::new(padlock, chance), spot, 1_000.0);
                let Some(&(_, gone)) = seen.iter().find(|(event, _)| *event == Event::RodeOff)
                else {
                    continue;
                };
                let [(Event::SomeoneCame, came), (Event::Noise, noise), _] = seen[..] else {
                    panic!("{seen:?} at {spot:?}");
                };
                assert!(noise - came >= CLUE - STEP, "{seen:?}");
                assert!(gone - noise >= NOISE - STEP, "{seen:?}");
            }
        }
    }
}

#[test]
fn a_driver_who_comes_back_in_time_keeps_his_bike() {
    for seconds in [3.0, CLUE + 3.0] {
        let mut parked = Parked::new(false, UNLUCKY);
        leave(&mut parked, DARK_CORNER, seconds);
        assert_eq!(parked.wait(DARK_CORNER, true, STEP), Some(Event::GaveUp));
        assert_eq!(events(&mut parked, DARK_CORNER, 1_000.0), []);
    }
}

#[test]
fn nobody_comes_while_the_driver_keeps_an_eye_on_the_bike() {
    let mut parked = Parked::new(false, 0.01);
    assert!((0..10_000).all(|_| parked.wait(DARK_CORNER, true, STEP).is_none()));
}

#[test]
fn a_dark_corner_and_a_long_time_are_riskier() {
    let quick = stolen(false, LIT_CORNER, 30.0);
    assert!(quick < stolen(false, LIT_CORNER, 90.0));
    assert!(quick < stolen(false, DARK_CORNER, 30.0));
    assert!(stolen(false, SHOP, 90.0) < stolen(false, LIT_CORNER, 90.0));
}

#[test]
fn colleagues_look_after_the_bike_for_free() {
    let mut parked = Parked::new(false, UNLUCKY);
    let seen = events(&mut parked, STAND, 1_000.0);
    assert_eq!(seen, [Event::SomeoneCame, Event::GaveUp]);
}

#[test]
fn a_padlock_holds_in_the_light_and_only_gives_time_in_the_dark() {
    assert_eq!(stolen(true, LIT_CORNER, 1_000.0), 0);
    let mut parked = Parked::new(true, UNLUCKY);
    let seen = leave(&mut parked, DARK_CORNER, 1_000.0);
    assert_eq!(parked.thief(), Thief::RodeOff);
    assert!(seen[2].1 - seen[1].1 >= NOISE_ON_A_PADLOCK - STEP, "{seen:?}");
    assert!(stolen(true, DARK_CORNER, 60.0) < stolen(false, DARK_CORNER, 60.0));
}

#[test]
fn someone_who_is_paid_guards_the_bike_for_a_while_only() {
    let mut parked = Parked::new(false, UNLUCKY);
    parked.guard();
    assert!(!parked.can_be_guarded(SHOP));
    assert_eq!(events(&mut parked, SHOP, GUARDED - 1.0), []);
    assert_eq!(events(&mut parked, SHOP, 60.0).last(), Some(&Event::RodeOff));
}

#[test]
fn the_thief_leaves_when_someone_is_paid_in_front_of_him() {
    let mut parked = Parked::new(false, UNLUCKY);
    leave(&mut parked, SHOP, 2.0);
    parked.guard();
    assert_eq!(parked.wait(SHOP, false, STEP), Some(Event::GaveUp));
}

#[test]
fn only_a_trader_guards_a_bike_for_money() {
    let parked = Parked::new(false, 0.5);
    let guards = SPOTS.map(|spot| parked.can_be_guarded(spot));
    assert_eq!(guards, SPOTS.map(|spot| spot.company == Company::Trader));
}
