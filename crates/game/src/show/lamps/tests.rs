use benskin_sim::{
    parts::{Broken, Part},
    quality::Level,
};

use bevy::ecs::system::RunSystemOnce;

use super::{
    vehicles::{
        HeadlampGlass, PlayerTail, give_the_bike_a_headlamp, light_the_headlamp, mount_the_lamps,
    },
    *,
};
use crate::{
    bike::Bike,
    bike_view::{BikeLook, HasParts},
    daylight::Daylight,
    headlamp::HeadlampSwitch,
    parts::Damage,
    sky::Air,
    street, town,
};

/// How bright each of these lamps is for a camera at `x`, `z`.
fn shares(lamps: &[map::StreetLamp], x: f32, z: f32, at_once: u8) -> Vec<f32> {
    let away = |lamp: &map::StreetLamp| (lamp.at.0 - x).hypot(lamp.at.1 - z);
    let reach = reach_of_lamps(lamps.iter().map(away), at_once);
    lamps.iter().map(|lamp| share_at(away(lamp), reach, LIGHTS_UP_OVER)).collect()
}

#[test]
fn no_level_lights_more_lamps_than_it_can_pay_for() {
    let lamps = street::map().lamps();
    for level in Level::ALL {
        let at_once = level.settings().street_lamps;
        for metre in -300..=300i16 {
            let metre = f32::from(metre);
            for (x, z) in [(0.0, metre), (metre, -150.0), (metre, 90.0), (120.0, metre)] {
                let lit = shares(&lamps, x, z, at_once).into_iter().filter(|share| *share > 0.0);
                assert!(lit.count() <= usize::from(at_once), "{level:?} at {x}, {z}");
            }
        }
    }
}

#[test]
fn a_lamp_lights_up_slowly_as_the_player_comes_closer() {
    let lamps = street::map().lamps();
    for metre in -1_200..=1_200i16 {
        let at = |step: i16| shares(&lamps, 0.5, f32::from(step) / 4.0, 4);
        for (one, next) in at(metre).into_iter().zip(at(metre + 1)) {
            assert!((one - next).abs() < 0.1, "{one} then {next} at {metre}");
        }
    }
}

#[test]
fn the_arm_reaches_over_the_road() {
    let shape = Shape::default();
    for lamp in street::map().lamps() {
        let mut world = World::new();
        let entity = world.spawn(street_lamp(&lamp, &shape)).id();
        let place = world.get::<Transform>(entity).copied().unwrap_or_default();
        let arm = place.right().xz();
        assert!(arm.distance(Vec2::from(lamp.towards)) < 1e-3, "{arm} and {lamp:?}");
    }
}

#[test]
fn no_level_lights_more_bulbs_than_it_can_pay_for() {
    let shape = Shape::default();
    let bulbs: Vec<Vec2> = street::map()
        .buildings()
        .iter()
        .flat_map(|it| {
            let place = town::place_of(&it.area, it.towards, &shape);
            let bulbs = Look::of(it.kind, it.variant).bulbs().iter();
            bulbs.map(move |&bulb| (place * bulb).xz()).collect::<Vec<_>>()
        })
        .collect();
    for level in Level::ALL {
        let at_once = level.settings().bulbs;
        let mut most = 0;
        for metre in (-300..=300i16).map(f32::from) {
            for eye in [Vec2::new(0.0, metre), Vec2::new(metre, 90.0)] {
                let away = |bulb: &Vec2| bulb.distance(eye);
                let reach = reach(bulbs.iter().map(away), at_once, BULB_REACH);
                let share = |bulb| share_at(away(bulb), reach, BULB_LIGHTS_UP_OVER);
                most = most.max(bulbs.iter().filter(|bulb| share(bulb) > 0.0).count());
            }
        }
        assert!((1..=usize::from(at_once)).contains(&most), "{level:?}: {most}");
    }
}

#[test]
fn every_bulb_hangs_above_the_counter_and_on_its_own_ground() {
    for look in Look::all() {
        let half = look.size() / 2.0;
        for bulb in look.bulbs() {
            assert!((1.6..2.6).contains(&bulb.y), "{look:?}: {bulb}");
            // Roofs and parasols reach a little further.
            assert!(bulb.x.abs() < half.x && bulb.z < half.z + 0.6, "{look:?}: {bulb}");
            assert!(bulb.z > 0.0, "{look:?}: {bulb} is behind the counter");
        }
    }
}

/// A bike whose model holds a lamp somewhere, and the place of its light after the model came.
fn mounted(part: &'static str, bend: Quat) -> (Vec3, Vec3) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin)).init_resource::<Assets<Mesh>>();
    app.add_systems(Update, (give_the_bike_a_headlamp, mount_the_lamps).chain());
    let glass = Mesh::from(Cuboid::new(0.02, 0.2, 0.2)).translated_by(Vec3::new(-0.11, 0.0, 0.0));
    let glass = app.world_mut().resource_mut::<Assets<Mesh>>().add(glass);
    let look = app.world_mut().spawn((BikeLook, Transform::default(), Visibility::default())).id();
    app.update();
    // The model looks towards `-x`, and the bike towards `-z`.
    let turned = Transform::from_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
    app.world_mut().spawn((HasParts, ChildOf(look), turned, Visibility::default())).with_child((
        Transform::from_xyz(-0.5, 0.9, 0.0).with_rotation(bend),
        Visibility::default(),
        children![(
            Name::new(part),
            Transform::default(),
            children![(Mesh3d(glass), Transform::default())]
        )],
    ));
    app.update();
    app.update();
    let world = app.world_mut();
    let mut glasses = world.query_filtered::<&GlobalTransform, With<HeadlampGlass>>();
    let place = glasses.single(world).unwrap();
    (place.translation(), *place.forward())
}

#[test]
fn the_headlamp_shines_from_the_glass_of_the_model() {
    let (at, ahead) = mounted("headlamp_glass", Quat::IDENTITY);
    assert!(at.distance(Vec3::new(0.0, 0.9, -0.62)) < 1e-3, "{at}");
    assert!(ahead.distance(Vec3::NEG_Z) < 1e-3, "{ahead}");
    // A turn of the handlebar to the left.
    let (_, ahead) = mounted("headlamp_glass", Quat::from_rotation_y(0.3));
    assert!(ahead.x < -0.25, "{ahead}");
}

#[test]
fn a_model_without_a_headlamp_keeps_the_usual_place() {
    let (at, _) = mounted("something", Quat::IDENTITY);
    assert!(at.distance(HEADLAMP_GLASS) < 1e-3, "{at}");
}

/// How bright the glass of the headlamp and the lamp behind are.
fn lit(is_on: bool, broken: Broken) -> (f32, f32) {
    let mut world = World::new();
    world.insert_resource(StreetLight::of(&Daylight::at(21.0), &Air::dry()));
    world.spawn((Bike, Damage(broken), HeadlampSwitch(is_on)));
    world.spawn(BikeLook);
    world.run_system_once(give_the_bike_a_headlamp).unwrap();
    world.run_system_once(light_the_headlamp).unwrap();
    let glass =
        world.query_filtered::<&Glow, With<HeadlampGlass>>().single(&world).unwrap().strength;
    let tail = world.query_filtered::<&Glow, With<PlayerTail>>().single(&world).unwrap().strength;
    (glass, tail)
}

#[test]
fn the_glass_of_the_headlamp_shines_while_it_is_on() {
    let whole = Broken::default();
    let broken = whole.with(Part::Headlamp);
    assert_eq!(lit(false, whole).0, 0.0);
    assert_eq!(lit(true, whole).0, 1.0);
    assert!((0.0..1.0).contains(&lit(true, broken).0), "a broken lamp is weaker");
}

#[test]
fn a_broken_tail_lamp_stays_dark() {
    let whole = Broken::default();
    assert!(lit(true, whole).1 > 0.0);
    assert_eq!(lit(true, whole.with(Part::TailLamp)).1, 0.0);
}
