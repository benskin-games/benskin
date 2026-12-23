//! Watches the sign above the head of each client, without a window.

use std::{collections::HashSet, time::Duration};

use benskin::{
    SimulationPlugin,
    bike::Controls,
    client::Client,
    ground::Shape,
    sign::{MoodSign, SignPlugin},
};
use benskin_sim::{comfort::Mood, relief::Relief};
use bevy::{prelude::*, time::TimeUpdateStrategy};

fn new_app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, SignPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// The mood of each client on the street, with how many signs the player sees above that client.
fn signs(app: &mut App) -> Vec<(Mood, usize)> {
    let world = app.world_mut();
    let mut clients = world.query::<(&Client, &Children)>();
    let mut signs = world.query_filtered::<&Visibility, With<MoodSign>>();
    clients
        .iter(world)
        .map(|(client, children)| {
            let own = signs.iter_many(world, children);
            (client.mood(), own.flatten().filter(|shown| **shown != Visibility::Hidden).count())
        })
        .collect()
}

#[test]
fn a_calm_client_shows_nothing() {
    let mut app = new_app();
    app.update();
    assert_eq!(signs(&mut app), [(Mood::Calm, 0)]);
}

#[test]
fn a_worried_client_shows_one_sign() {
    let mut app = new_app();
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let mut seen = HashSet::new();
    for _ in 0..800 {
        app.update();
        seen.extend(signs(&mut app).into_iter().map(|(mood, signs)| (format!("{mood:?}"), signs)));
    }
    let expected = [("Calm".to_owned(), 0), ("Worried".to_owned(), 1)];
    assert_eq!(seen, HashSet::from(expected));
}

/// Both clients feel the same bumps, but the second one gets on after the first bump.
#[test]
fn two_clients_have_two_signs() {
    let mut app = new_app();
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    let worried = |app: &mut App| signs(app).iter().any(|(mood, _)| *mood == Mood::Worried);
    for _ in 0..800 {
        app.update();
        if worried(&mut app) {
            break;
        }
    }
    app.world_mut().spawn((Client::default(), Transform::default()));
    app.update();
    app.update();
    let mut signs = signs(&mut app);
    signs.sort_by_key(|(_, signs)| *signs);
    assert_eq!(signs, [(Mood::Calm, 0), (Mood::Worried, 1)]);
}
