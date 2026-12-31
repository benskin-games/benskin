//! The sharp shadows of ordinary days, and where the soft shade of the sun map takes over.

use super::*;

fn sun_after(key: KeyCode, weather: Weather) -> App {
    let mut app = street_with_tiers(weather, Platform::Computer);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    for _ in 0..2 {
        app.world_mut().run_schedule(Update);
    }
    app
}

fn reach(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut suns = world.query_filtered::<&CascadeShadowConfig, Without<Scattered>>();
    *suns.single(world).unwrap().bounds.last().unwrap()
}

#[test]
fn the_sun_of_every_dry_day_casts_shadows_from_medium_up() {
    let keys = [(KeyCode::Digit1, false), (KeyCode::Digit2, true), (KeyCode::Digit3, true)];
    for (key, expected) in keys {
        let mut app = sun_after(key, Weather::Dry);
        assert_eq!(casts_shadows(&mut app), expected, "{key:?}");
    }
}

#[test]
fn shadows_reach_less_far_without_a_strong_sun() {
    for (weather, expected) in [(Weather::Dry, 60.0), (Weather::StrongSun, 150.0)] {
        let found = reach(&mut sun_after(KeyCode::Digit3, weather));
        assert!((found - expected).abs() < 0.01, "{weather:?} reaches {found} m");
    }
}

/// Each step draws the town again, and on medium the shadows reach equally far on both kinds of day.
#[test]
fn an_ordinary_day_draws_the_town_fewer_times_than_a_strong_sun() {
    for key in [KeyCode::Digit2, KeyCode::Digit3] {
        for (weather, expected) in [(Weather::Dry, EVERYDAY_CASCADES), (Weather::StrongSun, 4)] {
            let mut app = sun_after(key, weather);
            let world = app.world_mut();
            let mut suns = world.query_filtered::<&CascadeShadowConfig, Without<Scattered>>();
            assert_eq!(suns.single(world).unwrap().bounds.len(), expected, "{key:?}, {weather:?}");
        }
    }
}

/// The shader knows these levels only by how far its shadows reach.
#[test]
fn the_soft_shade_steps_back_where_sharp_shadows_fall_every_day() {
    let shader = include_str!("../../sun_map.wesl");
    let far = shader.split("const FAR_REACHING: f32 = ").nth(1).unwrap().split(';').next().unwrap();
    let far: u16 = far.trim_end_matches(".0").parse().unwrap();
    let on = |platform| Quality::ALL.map(|tier| QualityChoice { tier, platform }.settings());
    for settings in Platform::ALL.map(on).concat() {
        match settings.everyday_shadow_distance {
            Some(everyday) => {
                assert!(everyday > far && settings.shadow_distance > far, "{settings:?}")
            }
            None => assert!(settings.shadow_distance <= far, "{settings:?}"),
        }
    }
}
