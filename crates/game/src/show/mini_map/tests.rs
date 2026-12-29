use self::paper::Look;

use bevy::{ecs::system::RunSystemOnce, window::PrimaryWindow};

use super::*;
use super::{
    drawing::{SMALL_ICON, View, draw, inside, name_place, upright},
    window::small_map,
};
use crate::{
    bike_motion::OnStand,
    dashboard::{Dashboard, MapPlace, Size},
    on_foot::OnFoot,
    parts::WORKSHOP,
    settings_page::Page,
};

/// From the smallest phone to the largest one, held sideways, one held upright, a computer.
const SCREENS: [Vec2; 5] = [
    Vec2::new(568.0, 320.0),
    Vec2::new(844.0, 390.0),
    Vec2::new(956.0, 440.0),
    Vec2::new(360.0, 740.0),
    Vec2::new(1920.0, 1080.0),
];

fn view(at: Vec2, ahead: Vec2) -> View {
    View { at, ahead, scale: 0.3, half: Vec2::splat(48.0), round: true }
}

#[test]
fn what_is_ahead_is_at_the_top_whichever_way_he_goes() {
    for ahead in [Vec2::NEG_Y, Vec2::Y, Vec2::X, Vec2::new(0.6, 0.8)] {
        let view = view(Vec2::new(10.0, 20.0), ahead);
        let place = view.place(view.at + ahead * 100.0);
        assert!((place - Vec2::new(0.0, -30.0)).length() < 1e-3, "{place}");
    }
}

/// `x` goes to the right of a rider who leaves towards `-z`.
#[test]
fn what_is_on_his_right_is_on_the_right() {
    let place = view(Vec2::ZERO, Vec2::NEG_Y).place(Vec2::new(100.0, 0.0));
    assert!((place - Vec2::new(30.0, 0.0)).length() < 1e-3, "{place}");
}

/// What `paper.wesl` does with the numbers it gets.
#[test]
fn the_drawing_and_the_signs_agree_on_every_place() {
    for turn in 0_u8..36 {
        let ahead = Vec2::from_angle(f32::from(turn) * 10_f32.to_radians());
        let view = view(Vec2::new(-60.0, -100.0), ahead);
        let look = view.look(Look::default());
        for share in [Vec2::ZERO, Vec2::new(0.4, -0.2), Vec2::new(-0.5, 0.5)] {
            let place = look.at + look.across * share.x + look.down * share.y;
            let sign = view.place(place);
            assert!(sign.distance(share * 2.0 * view.half) < 1e-2, "{sign} {share}");
        }
    }
}

#[test]
fn a_street_that_is_far_away_does_not_show() {
    assert_eq!(inside([Vec2::new(60.0, -9.0), Vec2::new(60.0, 9.0)], Vec2::splat(48.0)), None);
    assert_eq!(inside([Vec2::new(60.0, 0.0), Vec2::new(90.0, 5.0)], Vec2::splat(48.0)), None);
}

#[test]
fn the_name_of_a_street_stays_clear_of_its_crossings() {
    let street = (Vec2::new(0.0, 300.0), Vec2::new(0.0, -300.0));
    let clear = name_place(street, 150.0, &[]);
    assert_eq!(clear, Some(Vec2::new(0.0, 150.0)));
    let moved = name_place(street, 150.0, &[Vec2::new(0.0, 140.0)]);
    assert!(moved.is_some_and(|at| at.y < 0.0), "{moved:?}");
    assert_eq!(name_place((Vec2::ZERO, Vec2::X * 180.0), 150.0, &[]), None);
}

#[test]
fn a_name_follows_its_road_and_is_never_upside_down() {
    for turn in 0_u8..36 {
        let road = Vec2::from_angle(f32::from(turn) * 10_f32.to_radians());
        let words = Vec2::from_angle(upright(road));
        assert!(words.perp_dot(road).abs() < 1e-3, "{road} {words}");
        assert!(words.x > -1e-3, "{road} {words}");
    }
    for road in [Vec2::Y, Vec2::NEG_Y] {
        assert_eq!(upright(road), -std::f32::consts::FRAC_PI_2);
    }
}

#[test]
fn the_repair_shop_waits_at_the_edge_when_it_is_far() {
    let view = view(Vec2::new(0.0, 250.0), Vec2::NEG_Y);
    let place = view.held(WORKSHOP, SMALL_ICON);
    assert!((place.length() - (48.0 - SMALL_ICON / 2.0)).abs() < 1e-3, "{place}");
    assert!(place.y < 0.0, "ahead of him");
}

#[test]
fn no_sign_reaches_over_the_edge_of_the_round_map() {
    let view = view(Vec2::ZERO, Vec2::NEG_Y);
    let corner = Vec2::new(130.0, 130.0);
    assert!(view.place(corner).max_element() < 48.0, "a square map would show it");
    assert!(!view.shows(corner, SMALL_ICON));
    assert!(view.shows(corner / 2.0, SMALL_ICON));
    assert!(view.held(corner, SMALL_ICON).length() <= 48.0 - SMALL_ICON / 2.0 + 1e-3);
}

/// The ticket allows 8% for the marks of the thumbs and the map together.
#[test]
fn the_small_map_and_the_marks_cover_less_than_eight_percent() {
    for screen in SCREENS {
        let map = small_map(screen, None, Size::default()).size();
        let marks = 2.0 * std::f32::consts::PI * 32.0_f32.powi(2);
        let share = (std::f32::consts::FRAC_PI_4 * map.x * map.y + marks) / (screen.x * screen.y);
        assert!(share < 0.08, "{share} of {screen}");
    }
}

#[test]
fn the_small_map_is_on_the_screen_at_every_place() {
    for screen in SCREENS {
        use MapPlace::{BottomLeft, BottomRight, TopLeft};
        for place in [None, Some(BottomLeft), Some(BottomRight), Some(TopLeft)] {
            let map = small_map(screen, place, Size::LARGEST);
            let whole = Rect::from_corners(Vec2::ZERO, screen).inflate(-10.0);
            assert!(whole.contains(map.min) && whole.contains(map.max), "{place:?} {screen}");
        }
    }
}

/// Where the sign of the bike is on the small map, if it shows.
fn sign_of_the_bike(world: &mut World, sign: Entity) -> Option<Vec2> {
    world.run_system_once(draw).unwrap();
    let place = world.get::<UiTransform>(sign).unwrap().translation;
    let (Val::Px(x), Val::Px(y)) = (place.x, place.y) else { return None };
    let shows = *world.get::<Visibility>(sign).unwrap() != Visibility::Hidden;
    shows.then_some(Vec2::new(x, y))
}

#[test]
fn the_bike_shows_only_while_it_waits_for_a_driver_on_foot() {
    let mut world = World::new();
    world.init_resource::<Page>();
    world.init_resource::<Town>();
    world.init_resource::<Found>();
    world.init_resource::<Large>();
    world.init_resource::<usual::Shown>();
    world.init_resource::<Assets<Paper>>();
    world.insert_resource(Dashboard::default());
    world.spawn((Window::default(), PrimaryWindow));
    world.spawn(MaterialNode::<Paper>(Handle::default()));
    let sign = world.spawn((Sign::Bike, UiTransform::default(), Visibility::Hidden)).id();
    let bike = world.spawn((Bike, Transform::default())).id();
    assert_eq!(sign_of_the_bike(&mut world, sign), None, "he rides it");

    world.entity_mut(bike).insert(OnStand);
    let walker = world.spawn((OnFoot { view: 0.0 }, Transform::from_xyz(0.0, 0.0, 20.0))).id();
    let near = sign_of_the_bike(&mut world, sign).unwrap();
    assert!(near.x.abs() < 1e-3 && near.y < 0.0, "ahead of him: {near}");

    world.entity_mut(walker).insert(Transform::from_xyz(0.0, 0.0, 900.0));
    let far = sign_of_the_bike(&mut world, sign).unwrap();
    assert!(far.y < near.y, "at the edge: {far}");

    // What a thief who rides off leaves: the driver sits on another bike, and nothing is parked.
    world.despawn(walker);
    world.entity_mut(bike).remove::<OnStand>();
    assert_eq!(sign_of_the_bike(&mut world, sign), None, "a stolen bike");
}

#[test]
fn a_phone_or_an_older_chip_limits_the_drawing_and_a_computer_does_not() {
    assert_eq!(most(Platform::Phone, Some(16_384)), 2048);
    assert_eq!(most(Platform::Phone, None), 2048);
    assert_eq!(most(Platform::Computer, Some(2048)), 2048);
    assert_eq!(most(Platform::Computer, Some(16_384)), 16_384);
}

/// The small map and the large one change the same paper.
#[test]
fn the_large_map_leaves_the_bush_out_also_after_the_small_one_showed() {
    let small = view(Vec2::ZERO, Vec2::NEG_Y);
    let large = View { round: false, ..small };
    let drawn = Look { layer: Look::LAND, ..default() };
    assert_eq!(large.look(small.look(drawn)).layer, Look::LAND);
}
