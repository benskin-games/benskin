use super::*;
use crate::riding::TOP_SPEED;

fn shock(obstacle: Obstacle, closing: f32) -> Shock {
    Shock { obstacle, closing, clients: 0 }
}

#[test]
fn a_wall_sends_the_bike_back_and_never_faster_than_it_came() {
    for closing in [2.5, 5.0, TOP_SPEED] {
        let back = shock(Obstacle::Wall, closing).back();
        assert!(0.0 < back && back < 0.3 * closing, "{back} after {closing}");
    }
}

#[test]
fn a_harder_hit_gives_back_a_smaller_share() {
    assert!(bounce(2.0) > bounce(8.0) && bounce(8.0) > bounce(TOP_SPEED));
}

#[test]
fn a_hit_neither_makes_nor_loses_push() {
    for obstacle in [Obstacle::Animal, Obstacle::Cattle, Obstacle::Vehicle] {
        let shock = Shock { obstacle, closing: 10.0, clients: 1 };
        let (bike, other) = (shock.lost() * shock.bike(), shock.given() * weight(obstacle));
        assert!((bike - other).abs() < 0.1, "{obstacle:?}: {bike} and {other}");
    }
}

#[test]
fn the_heavier_the_obstacle_the_more_the_bike_loses() {
    let from_light = [
        Obstacle::Wood,
        Obstacle::Animal,
        Obstacle::Person,
        Obstacle::Bike,
        Obstacle::Cart,
        Obstacle::Cattle,
        Obstacle::Vehicle,
        Obstacle::Wall,
    ];
    let lost = from_light.map(|obstacle| shock(obstacle, 10.0).lost());
    assert!(lost.is_sorted_by(|one, other| one < other), "{lost:?}");
    let given = from_light.map(|obstacle| shock(obstacle, 10.0).given());
    assert!(given.is_sorted_by(|one, other| one > other), "{given:?}");
}

#[test]
fn a_full_bike_pushes_harder_and_loses_less() {
    let [alone, full] = [0, 2].map(|clients| Shock { clients, ..shock(Obstacle::Cattle, 10.0) });
    assert!(full.given() > alone.given() && full.lost() < alone.lost());
}

#[test]
fn nobody_falls_at_a_goat_and_everybody_at_a_wall_or_a_zebu_at_full_speed() {
    assert!(!shock(Obstacle::Animal, TOP_SPEED).falls());
    assert!(!shock(Obstacle::Wood, TOP_SPEED).falls());
    assert!(shock(Obstacle::Wall, TOP_SPEED).falls());
    assert!(shock(Obstacle::Cattle, TOP_SPEED).falls());
    assert!(!shock(Obstacle::Wall, 3.0).falls());
}

#[test]
fn a_fast_bike_falls_over_someone_on_foot_and_a_slow_one_does_not() {
    assert!(!shock(Obstacle::Person, 6.0).falls());
    for clients in 0..=2 {
        assert!(Shock { clients, ..shock(Obstacle::Person, 9.0) }.falls());
    }
}

#[test]
fn the_front_gives_way_only_in_a_fast_hit() {
    assert_eq!(shock(Obstacle::Wall, 2.5).crush(), 0.0);
    let [slow, fast] = [6.0, 10.0].map(|closing| shock(Obstacle::Wall, closing).crush());
    assert!(0.0 < slow && slow < fast && fast <= MOST_GIVEN, "{slow}, {fast}");
}

#[test]
fn a_hit_in_the_middle_never_turns_the_bike() {
    assert_eq!(shock(Obstacle::Wall, 10.0).spin(0.0), 0.0);
}

#[test]
fn a_hit_aside_turns_the_bike_along_the_wall_and_never_past_it() {
    for aside in [-0.9_f32, -0.5, 0.1, 0.7, 0.99] {
        let spin = shock(Obstacle::Wall, 10.0).spin(aside);
        let turned = spin * TURNING / 2.0;
        assert_eq!(spin.signum(), aside.signum());
        assert!(turned.abs() <= aside.abs().acos() + 1e-4, "{turned} at {aside}");
        assert!(turned.abs() <= MOST_TURNED + 1e-4);
    }
}

#[test]
fn a_turn_ends_by_itself() {
    assert_eq!(spin_after(3.0, 0.0), 3.0);
    assert_eq!(spin_after(3.0, 1.0), 0.0);
}

#[test]
fn a_fallen_bike_lies_still_before_the_driver_gets_up() {
    for speed in [1.0, 6.0, TOP_SPEED] {
        assert!(speed / scrapes(speed) < 1.3, "{speed}");
    }
}

#[test]
fn the_moments_follow_each_other_and_end() {
    let moments = |falls| (0..50_u8).map(move |step| Moment::after(f32::from(step) / 10.0, falls));
    assert_eq!(moments(true).next(), Some(Moment::Gives));
    assert_eq!(moments(true).next_back(), Some(Moment::Rides));
    assert!(moments(false).all(|it| !matches!(it, Moment::Rises | Moment::Lifts)));
}

#[test]
fn a_fall_takes_less_than_four_seconds_and_a_bounce_less_than_half_a_second() {
    assert_eq!(Moment::after(4.0, true), Moment::Rides);
    assert_eq!(Moment::after(0.5, false), Moment::Rides);
}

#[test]
fn the_share_of_a_moment_goes_from_nothing_to_all() {
    assert_eq!(Moment::Rises.share(1.5), 0.0);
    assert_eq!(Moment::Rises.share(5.0), 1.0);
}

#[test]
fn a_chair_flies_further_higher_and_faster_around_than_a_sack() {
    let (chair, sack) = (flies(2.5), flies(50.0));
    assert!(chair.share > sack.share && sack.share > 0.2);
    assert!(chair.up > 2.0 * sack.up && chair.spin > 2.0 * sack.spin);
}
