use super::*;
use crate::riding::TOP_SPEED;

const STEP: f32 = 1.0 / 64.0;
const CALM_DAY: f32 = DAY;

fn crash(one: Obstacle, other: Obstacle, closing: f32) -> Crash {
    Crash { things: [one, other], closing }
}

/// What this hearer does about one noise from this far.
fn reaction(hearer: Hearer, noise: (Source, f32), distance: f32) -> Option<Reaction> {
    let mut ears = Ears::new(hearer, 1);
    ears.hear(noise, (distance, 0.0), distance, CALM_DAY);
    (0..64).for_each(|_| ears.step(STEP));
    ears.alert().map(|alert| alert.reaction)
}

/// How far away the hearer still does at least this, in metres.
fn reach(hearer: Hearer, noise: (Source, f32), least: Reaction) -> f32 {
    let reacts = |metres: &u16| reaction(hearer, noise, f32::from(*metres)) >= Some(least);
    (1..=FARTHEST as u16).take_while(reacts).last().map_or(0.0, f32::from)
}

#[test]
fn a_crash_is_louder_with_the_speed_of_each_of_the_two() {
    // Another rider who stands, who comes slowly and who comes fast.
    let loud = [0.0, 4.0, TOP_SPEED]
        .map(|other| crash(Obstacle::Bike, Obstacle::Bike, 8.0 + other).loudness());
    assert!(loud.is_sorted_by(|one, other| one + 3.0 < *other), "{loud:?}");
}

#[test]
fn a_crash_is_louder_with_the_weight_of_the_two_and_hollow_steel_rings() {
    let from_soft = [
        Obstacle::Animal,
        Obstacle::Person,
        Obstacle::Cattle,
        Obstacle::Wood,
        Obstacle::Cart,
        Obstacle::Bike,
        Obstacle::Wall,
        Obstacle::Vehicle,
    ];
    let loud = from_soft.map(|other| crash(Obstacle::Bike, other, 10.0).loudness());
    assert!(loud.is_sorted(), "{loud:?}");
    let cars = crash(Obstacle::Vehicle, Obstacle::Vehicle, 10.0);
    assert!(cars.loudness() > loud[7] && cars.pitch() < 1.0);
    assert!(crash(Obstacle::Bike, Obstacle::Animal, 10.0).pitch() > 1.0);
}

#[test]
fn a_faster_crash_is_another_kind_of_noise() {
    let blows =
        [1.0, 4.0, 8.0, 14.0].map(|closing| crash(Obstacle::Bike, Obstacle::Wall, closing).blow());
    assert_eq!(blows, [Blow::Scrape, Blow::Knock, Blow::Crunch, Blow::Smash]);
}

#[test]
fn a_touch_that_nobody_feels_is_silent() {
    assert_eq!(crash(Obstacle::Bike, Obstacle::Wall, 0.2).loudness(), 0.0);
}

#[test]
fn the_harder_the_noise_the_stronger_the_reaction() {
    for hearer in Hearer::ALL {
        let reactions =
            (60..=130_u8).map(|loud| reaction(hearer, (Source::Crash, loud.into()), 1.0));
        let reactions: Vec<_> = reactions.collect();
        assert!(reactions.is_sorted(), "{hearer:?}");
        assert_eq!(reactions.first(), Some(&None));
        let most = match hearer {
            Hearer::Person => Reaction::Comes,
            Hearer::Child | Hearer::Driver => Reaction::Starts,
            _ => Reaction::Flees,
        };
        assert_eq!(reactions.last(), Some(&Some(most)));
    }
}

#[test]
fn a_harder_noise_reaches_further_and_lasts_longer() {
    let smash = |closing| {
        let noise = (Source::Crash, crash(Obstacle::Bike, Obstacle::Wall, closing).loudness());
        [(Hearer::Person, Reaction::Comes), (Hearer::Goat, Reaction::Flees)]
            .map(|(hearer, least)| reach(hearer, noise, least))
    };
    let ([touch, _], [slow, run_slow], [fast, run_fast]) =
        (smash(1.0), smash(5.0), smash(TOP_SPEED));
    assert!(touch < 3.0 && slow > 8.0 && fast > 2.0 * slow, "{touch}, {slow}, {fast}");
    assert!(run_fast > 2.0 * run_slow, "{run_slow}, {run_fast}");
    let lasts = |loudness| {
        let mut ears = Ears::new(Hearer::Person, 1);
        ears.hear((Source::Crash, loudness), (5.0, 0.0), 5.0, CALM_DAY);
        (0..).take_while(|_| (ears.alert.is_some(), ears.step(STEP)).0).count()
    };
    assert!(lasts(112.0) > lasts(100.0));
}

#[test]
fn a_horn_frightens_a_goat_and_only_annoys_a_grown_up() {
    let (short, long) = HORN;
    assert!(reach(Hearer::Goat, (Source::Horn, long), Reaction::Flees) >= 4.0);
    assert!(reach(Hearer::Dog, (Source::Horn, long), Reaction::Flees) >= 1.0);
    assert_eq!(reaction(Hearer::Person, (Source::Horn, long), 1.0), Some(Reaction::Grumbles));
    assert!(reach(Hearer::Person, (Source::Horn, short), Reaction::Grumbles) >= 8.0);
    assert!(reach(Hearer::Person, (Source::Horn, short), Reaction::Looks) > 12.0);
    assert_eq!(reach(Hearer::Driver, (Source::Horn, long), Reaction::Looks), 0.0);
}

#[test]
fn at_night_a_noise_is_heard_from_further_and_in_the_rain_from_nearer() {
    let far = |background: f32| {
        let looks = |metres: &u16| {
            let mut ears = Ears::new(Hearer::Person, 1);
            ears.hear((Source::Horn, HORN.0), (0.0, 0.0), f32::from(*metres), background);
            ears.alert.is_some()
        };
        (1..=90).take_while(looks).count()
    };
    let [night, day, rain] = [(true, false), (false, false), (false, true)]
        .map(|(is_night, rains)| far(background(is_night, rains)));
    assert!(night > day && day > rain && rain > 3, "{night}, {day}, {rain}");
}

#[test]
fn everyone_gets_used_to_the_horn_and_forgets_it_but_never_to_a_crash() {
    let mut ears = Ears::new(Hearer::Goat, 1);
    let mut starts = |source| {
        ears.hear((source, 106.0), (3.0, 0.0), 3.0, CALM_DAY);
        let reaction = ears.alert.map(|alert| alert.reaction);
        (0..64 * 8).for_each(|_| ears.step(STEP));
        reaction
    };
    let first = starts(Source::Horn);
    let last = (0..12).map(|_| starts(Source::Horn)).last().flatten();
    assert!(first == Some(Reaction::Flees) || first == Some(Reaction::Starts));
    assert_eq!(last, first, "a horn every 8 seconds is not a habit");
    let mut ears = Ears::new(Hearer::Goat, 1);
    (0..5).for_each(|_| ears.hear((Source::Horn, 106.0), (3.0, 0.0), 3.0, CALM_DAY));
    ears.alert = None;
    ears.hear((Source::Horn, 106.0), (3.0, 0.0), 3.0, CALM_DAY);
    assert!(ears.alert.map(|alert| alert.reaction) < first);
    ears.alert = None;
    ears.hear((Source::Crash, 106.0), (3.0, 0.0), 3.0, CALM_DAY);
    assert_eq!(ears.alert.map(|alert| alert.reaction), Some(Reaction::Flees));
}

#[test]
fn a_weak_noise_never_ends_a_strong_reaction() {
    let mut ears = Ears::new(Hearer::Child, 1);
    ears.hear((Source::Crash, 120.0), (4.0, 0.0), 4.0, CALM_DAY);
    ears.hear((Source::Horn, HORN.0), (9.0, 0.0), 9.0, CALM_DAY);
    assert_eq!(ears.alert.map(|alert| alert.source), Some(Source::Crash));
}

#[test]
fn a_reaction_begins_once_after_a_moment_and_ends() {
    let mut ears = Ears::new(Hearer::Person, 7);
    ears.hear((Source::Crash, 118.0), (20.0, 0.0), 20.0, CALM_DAY);
    assert_eq!(ears.alert(), None);
    let steps = (0..64 * 12).map(|_| {
        ears.step(STEP);
        (ears.begins(STEP).is_some(), ears.alert().is_some())
    });
    let steps: Vec<_> = steps.collect();
    assert_eq!(steps.iter().filter(|it| it.0).count(), 1);
    let first = steps.iter().position(|it| it.0).unwrap_or_default();
    assert!((8..40).contains(&first), "after {first} steps");
    assert_eq!(steps.last(), Some(&(false, false)));
}

#[test]
fn two_people_do_not_react_at_the_same_moment() {
    assert_ne!(Ears::new(Hearer::Person, 1).slow, Ears::new(Hearer::Person, 2).slow);
}

#[test]
fn someone_who_walks_stops_first_and_lingers() {
    let paces = |loudness| {
        let mut ears = Ears::new(Hearer::Person, 1);
        ears.hear((Source::Crash, loudness), (2.0, 0.0), 2.0, CALM_DAY);
        let steps = (0..64 * 12).map(|_| (ears.step(STEP), ears.pace()).1);
        let mut paces: Vec<f32> = steps.collect();
        paces.dedup();
        paces
    };
    assert_eq!(paces(80.0), [1.0]);
    assert_eq!(paces(100.0), [1.0, 0.0, 0.3, 1.0], "they stop, linger and go on");
}

#[test]
fn each_kind_of_noise_means_something_else_to_people() {
    let near = |hearer, source, loudness| reaction(hearer, (source, loudness), 4.0);
    let person = |source, loudness| near(Hearer::Person, source, loudness);
    assert_eq!(person(Source::Crash, 118.0), Some(Reaction::Comes));
    assert_eq!(person(Source::Robbery, ROBBERY), Some(Reaction::Comes));
    assert_eq!(person(Source::Bark, BARK), Some(Reaction::Flees));
    assert_eq!(person(Source::Engine, ENGINE), Some(Reaction::Looks));
    assert_eq!(person(Source::Call, CALL), Some(Reaction::Looks));
    assert_eq!(person(Source::Horn, HORN.0), Some(Reaction::Grumbles));
    assert_eq!(person(Source::Splash, splash(TOP_SPEED)), Some(Reaction::Grumbles));
    assert_eq!(person(Source::Skid, skid(TOP_SPEED)), Some(Reaction::Starts));
    assert_eq!(near(Hearer::Child, Source::Crash, 118.0), Some(Reaction::Starts));
}

#[test]
fn a_child_runs_from_a_dog_that_is_further_away() {
    let bark = (Source::Bark, BARK);
    let [person, child] =
        [Hearer::Person, Hearer::Child].map(|it| reach(it, bark, Reaction::Flees));
    assert!(person >= 5.0 && child > 1.5 * person, "{person}, {child}");
}

#[test]
fn someone_runs_from_a_dog_even_while_they_look_at_a_crash() {
    let mut ears = Ears::new(Hearer::Person, 1);
    ears.hear((Source::Crash, 118.0), (4.0, 0.0), 4.0, CALM_DAY);
    ears.hear((Source::Bark, BARK), (3.0, 0.0), 3.0, CALM_DAY);
    (0..64).for_each(|_| ears.step(STEP));
    assert!(ears.pace() > 1.5);
}

#[test]
fn a_dog_does_not_start_at_its_own_bark() {
    let hears = |distance| {
        let mut ears = Ears::new(Hearer::Dog, 1);
        ears.hear((Source::Bark, BARK), (0.0, 0.0), distance, CALM_DAY);
        ears.alert.is_some()
    };
    assert!(!hears(0.0) && hears(2.0));
}
