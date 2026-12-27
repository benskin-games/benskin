use super::*;
use crate::map::BuildingKind;

/// A lake of 200 metres on each side with two boardwalks that cross, and one that ends over the water.
fn waters() -> (Waters, Vec<Street>) {
    let shore = vec![(0.0, 0.0), (200.0, 0.0), (200.0, 200.0), (0.0, 200.0)];
    let walk = |from, to| Street::new(from, to, 0.5, Life::Stilts).path();
    let streets = vec![
        walk((-20.0, 100.0), (220.0, 100.0)),
        walk((100.0, 100.0), (100.0, 40.0)),
        walk((100.0, 100.0), (60.0, 160.0)),
    ];
    let waters = Waters::default().with_lake(&[shore]).with_boardwalks(&streets);
    (waters, streets)
}

#[test]
fn a_boardwalk_starts_and_ends_on_level_ground() {
    let (waters, _) = waters();
    let walk = waters.decks()[0].area;
    for (x, z) in walk.corners() {
        assert!(waters.bed(x, z) > -0.01, "{x}, {z}");
        assert!((-12.0..=212.0).contains(&x), "{x}, {z}");
    }
}

#[test]
fn a_landing_stage_is_only_where_no_other_boardwalk_goes_on() {
    let (waters, _) = waters();
    let stages = waters.decks().iter().filter(|it| it.area.size().0 == it.area.size().1);
    let stages: Vec<_> = stages.map(|it| it.area.middle()).collect();
    assert_eq!(stages, [(100.0, 40.0), (60.0, 160.0)]);
}

#[test]
fn a_house_needs_a_boardwalk_to_stand_over_the_water() {
    let (waters, streets) = waters();
    let house = |away: f32| streets[0].building(BuildingKind::BoardHouse, 1.0, 60.0, away, 0);
    let (near, far) = (house(2.0), house(9.0));
    assert!(waters.carries(&near.area) && !waters.carries(&far.area));
    assert!(!waters.leaves(&near.area) && !waters.holds_up(&near.area));
    let with_yards = waters.with_yards(&[near, far]);
    assert!(with_yards.holds_up(&near.area) && !with_yards.holds_up(&far.area));
    // One can walk from the boardwalk to the door.
    let (x, z) = near.area.middle();
    let door = near.area.size().1 / 2.0 + 2.0;
    for along in (0..=20_u16).map(|step| door * f32::from(step) / 20.0) {
        let at = (x + near.towards.0 * along, z + near.towards.1 * along);
        assert!(with_yards.has_a_deck_at(at.0, at.1), "{at:?}");
    }
    // To find the same yards twice changes nothing.
    assert_eq!(with_yards.clone().with_yards(&[near, far]), with_yards);
}

#[test]
fn someone_stands_in_the_middle_of_a_boardwalk_and_not_on_its_edge() {
    let (waters, _) = waters();
    assert!(waters.has_a_stand(50.0, 100.0, 0.3));
    assert!(!waters.has_a_stand(50.0, 100.4, 0.3));
    assert!(waters.has_a_stand(-60.0, 100.0, 0.3));
}
