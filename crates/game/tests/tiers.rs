//! What a quality tier changes in the light of the street, with the whole light in place.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    lamps::StreetLamp,
    light::{LightSettings, TimeOfDay},
    quality::{MemoryQualityStore, QualityPlugin},
    view::ViewPlugin,
    weather::Day,
};
use benskin_sim::weather::{Sky, Weather};
use bevy::{
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
    },
    light::CascadeShadowConfig,
    prelude::*,
    time::TimeUpdateStrategy,
};

/// The street with the tiers, at `time` under `weather`, once the air has settled.
fn street(time: f32, weather: Weather) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin, InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins((
            SimulationPlugin,
            ViewPlugin,
            QualityPlugin::new(MemoryQualityStore::default()),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
        .insert_resource(TimeOfDay::new(time))
        .insert_resource(Day::under(Sky::always(weather)));
    app.finish();
    app.cleanup();
    for _ in 0..600 {
        app.update();
    }
    app
}

/// Presses `key` as a keyboard does, and runs one frame: what it changes must show at once.
fn tap(app: &mut App, key: KeyCode) {
    for state in [ButtonState::Released, ButtonState::Pressed] {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
    app.update();
}

fn settings(app: &App) -> LightSettings {
    *app.world().resource::<LightSettings>()
}

fn lit_street_lamps(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut lamps = world.query_filtered::<&SpotLight, With<StreetLamp>>();
    lamps.iter(world).filter(|lamp| lamp.intensity > 0.0).count()
}

/// Whether the sun casts shadows, and how far each of its cascades reaches.
fn shadows(app: &mut App) -> (bool, Vec<f32>) {
    let world = app.world_mut();
    let mut suns = world.query::<(&DirectionalLight, &CascadeShadowConfig)>();
    let Ok((sun, cascades)) = suns.single(world) else { unreachable!("not one sun") };
    (sun.shadow_maps_enabled, cascades.bounds.clone())
}

const LOW: KeyCode = KeyCode::Digit1;
const MEDIUM: KeyCode = KeyCode::Digit2;
const HIGH: KeyCode = KeyCode::Digit3;

/// Written out, not read from the tier table: a wrong table must fail here.
#[test]
fn each_tier_fills_the_settings_of_the_light() {
    let mut app = street(8.0, Weather::Dry);
    for (key, expected) in
        [(LOW, (false, 1024, 1, 1)), (MEDIUM, (true, 2048, 2, 3)), (HIGH, (true, 4096, 4, 3))]
    {
        tap(&mut app, key);
        let now = settings(&app);
        let filled = (now.shadows, now.shadow_map_size, now.cascades, now.street_lamps);
        assert_eq!(filled, expected, "{key:?}");
        assert_eq!(now.shadow_distance, 25.0, "{key:?}");
    }
}

/// Looks down the road from `z`. The camera of the player stops drawing, and with two cameras none
/// follows the bike.
fn look_from(app: &mut App, z: f32) {
    let world = app.world_mut();
    let mut cameras = world.query_filtered::<&mut Camera, With<Camera3d>>();
    let Ok(mut camera) = cameras.single_mut(world) else { unreachable!("not one camera") };
    camera.is_active = false;
    world.spawn((Camera3d::default(), Transform::from_xyz(0.0, 4.5, z)));
}

#[test]
fn a_key_changes_how_many_street_lamps_light_at_once() {
    let mut app = street(21.0, Weather::Dry);
    // Beside one lamp post, with another within reach of the eye on each side.
    look_from(&mut app, -115.0);
    for (key, allowed, lit) in [(LOW, 1, 1), (MEDIUM, 3, 3), (LOW, 1, 1), (HIGH, 3, 3)] {
        tap(&mut app, key);
        assert_eq!(settings(&app).street_lamps, allowed, "{key:?}");
        assert_eq!(lit_street_lamps(&mut app), lit, "{key:?}");
    }
}

#[test]
fn the_low_tier_casts_no_shadow_even_under_a_strong_sun() {
    let mut app = street(13.0, Weather::StrongSun);
    for (key, casts) in [(MEDIUM, true), (LOW, false), (HIGH, true), (LOW, false)] {
        tap(&mut app, key);
        assert_eq!(shadows(&mut app).0, casts, "{key:?}");
    }
}

#[test]
fn the_cascades_follow_the_tier_and_grow_outwards_at_any_distance() {
    let mut app = street(13.0, Weather::StrongSun);
    for (key, count) in [(LOW, 1), (MEDIUM, 2), (HIGH, 4)] {
        tap(&mut app, key);
        assert_eq!(shadows(&mut app).1.len(), count, "{key:?}");
    }
    // Bevy draws no more than four, and one at least.
    for (asked, count) in [(0, 1), (9, 4)] {
        app.world_mut().resource_mut::<LightSettings>().cascades = asked;
        app.update();
        assert_eq!(shadows(&mut app).1.len(), count, "{asked} cascades");
    }
    for distance in [0.0, 5.0, 25.0] {
        app.world_mut().resource_mut::<LightSettings>().shadow_distance = distance;
        app.update();
        let bounds = shadows(&mut app).1;
        assert_eq!(bounds.len(), 4, "{distance} m");
        assert!(bounds[0] > 0.0 && bounds.is_sorted_by(|one, next| one < next), "{bounds:?}");
    }
}
