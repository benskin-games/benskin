//! Lets people speak on the street, without a window.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Motorbike},
    bike_motion::OnStand,
    chase::Bitten,
    client::{Bumped, Client, Passenger},
    crossing::Crosser,
    ground::Shape,
    police::{BESIDE, Check, PolicePlugin},
    rides::Travels,
    runaway::{Flees, Runner},
    settings::Spoken,
    speech::{Speech, SpeechPlugin, Voice},
};
use benskin_sim::{
    chase::Beast, checkpoint::Officer, comfort::Mood, crossing::Who, relief::Relief, story::Moment,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const GENTLE: Controls = Controls { throttle: 0.4, steer: 0.0 };
const STAY: Controls = Controls { throttle: 0.0, steer: 0.0 };
/// Long enough for every line, in frames of 16 ms.
const A_LINE: u32 = 400;

/// On flat ground, with the first client on the bike and nobody else.
fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        SimulationPlugin,
        PolicePlugin,
        SpeechPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
    .insert_resource(Shape(Relief::flat()))
    .init_resource::<Spoken>();
    app.finish();
    app.cleanup();
    app
}

/// Every moment that someone talks about during these frames, in order.
fn moments(app: &mut App, controls: Controls, frames: u32) -> Vec<Moment> {
    app.insert_resource(controls);
    let mut said = Vec::new();
    for _ in 0..frames {
        app.update();
        let now = app.world().resource::<Speech>().now().map(|said| said.moment);
        if let Some(now) = now
            && said.last() != Some(&now)
        {
            said.push(now);
        }
    }
    said
}

/// Puts the bike at rest here.
fn put_the_bike(app: &mut App, x: f32, z: f32) {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(x, 0.55, z);
        velocity.0 = Vec3::ZERO;
    }
}

/// Brakes, then waits: a bike that stops at once would throw the client off.
fn stop(app: &mut App) -> Controls {
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
    let rides = bikes.iter(world).any(|velocity| velocity.length() > 0.1);
    Controls { throttle: if rides { -1.0 } else { 0.0 }, steer: 0.0 }
}

#[test]
fn a_client_speaks_as_they_get_on_and_again_after_a_bump() {
    let mut app = new_app();
    app.update();
    let world = app.world_mut();
    world.query::<&mut Passenger>().iter_mut(world).for_each(|mut who| *who = Passenger::Groom);
    assert_eq!(moments(&mut app, STAY, A_LINE), [Moment::Boarding]);
    app.world_mut().write_message(Bumped);
    assert_eq!(moments(&mut app, STAY, A_LINE), []);
    app.world_mut().write_message(Bumped);
    assert_eq!(moments(&mut app, STAY, 1), [Moment::Bump]);
}

#[test]
fn a_client_complains_about_a_jam_and_not_about_a_parked_bike() {
    for (parked, expected) in [(false, &[Moment::Traffic][..]), (true, &[])] {
        let mut app = new_app();
        app.update();
        let world = app.world_mut();
        world.query::<&mut Passenger>().iter_mut(world).for_each(|mut who| *who = Passenger::Groom);
        moments(&mut app, STAY, A_LINE);
        let world = app.world_mut();
        let bikes: Vec<_> = world.query_filtered::<Entity, With<Bike>>().iter(world).collect();
        for bike in bikes {
            let place = *world.entity(bike).get::<Transform>().unwrap();
            world.spawn((Crosser { who: Who::Adult, number: 0, moves: false }, place));
            if parked {
                world.entity_mut(bike).insert(OnStand);
            }
        }
        assert_eq!(moments(&mut app, STAY, 2 * A_LINE), expected, "parked: {parked}");
    }
}

#[test]
fn a_client_who_flees_gives_a_clue_then_shouts() {
    let mut app = new_app();
    app.update();
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    for client in clients {
        world.entity_mut(client).remove::<Travels>().insert(Flees::default());
    }
    let mut said = Vec::new();
    for _ in 0..100 {
        said.extend(moments(&mut app, GENTLE, 30));
        if said.contains(&Moment::LooksAround) {
            break;
        }
    }
    assert!(said.contains(&Moment::LooksAround) && !said.contains(&Moment::Jumps), "{said:?}");
    // The client jumps off a bike at rest, once the clue has lasted three seconds.
    let mut after = Vec::new();
    for _ in 0..500 {
        let controls = stop(&mut app);
        after.extend(moments(&mut app, controls, 1));
        if after.contains(&Moment::Jumps) {
            break;
        }
    }
    after.dedup();
    assert_eq!(after, [Moment::LooksAround, Moment::Jumps]);
    let world = app.world_mut();
    assert_eq!(world.query::<&Runner>().iter(world).count(), 1);
}

#[test]
fn an_officer_hails_the_driver_then_speaks_about_what_the_driver_did() {
    for (officer, aside, answer) in [
        (Officer::Honest, 0.0, Moment::Papers),
        (Officer::Corrupt, 5.0, Moment::Bargain),
        (Officer::Impostor, 0.0, Moment::Papers),
    ] {
        let mut app = new_app();
        app.update();
        app.world_mut().spawn((Check::new(officer, 1.0), Transform::default()));
        put_the_bike(&mut app, aside, 30.0);
        assert_eq!(moments(&mut app, STAY, 5), [Moment::Hail], "{officer:?}");
        put_the_bike(&mut app, aside, 8.0);
        assert_eq!(moments(&mut app, STAY, 120), [Moment::Hail, answer], "{officer:?}");
    }
}

#[test]
fn the_voice_comes_from_the_officer_at_a_check_across_the_map() {
    let mut app = new_app();
    app.update();
    // The check looks along +X, so its right side is at -Z.
    let turned = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2));
    app.world_mut().spawn((Check::new(Officer::Honest, 1.0), turned));
    put_the_bike(&mut app, 0.0, 30.0);
    assert_eq!(moments(&mut app, STAY, 5), [Moment::Hail]);
    let Some(Voice::Place(mouth)) = app.world().resource::<Speech>().now().map(|said| said.voice)
    else {
        panic!("the officer speaks from a place");
    };
    assert!(mouth.xz().distance(Vec2::new(0.0, -BESIDE)) < 0.01, "{mouth}");
}

#[test]
fn a_client_minds_a_bite_of_their_driver_and_not_of_another_rider() {
    let mut app = new_app();
    moments(&mut app, STAY, A_LINE);
    let world = app.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    let another = world.spawn(Motorbike).id();
    for (who, mood, said) in
        [(another, Mood::Calm, vec![]), (bike, Mood::Worried, vec![Moment::Bitten])]
    {
        app.world_mut().write_message(Bitten { by: Beast::Dog, who, at: Vec3::ZERO });
        assert_eq!(moments(&mut app, STAY, 10), said);
        let world = app.world_mut();
        let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
        assert_eq!(moods, [mood]);
    }
}

/// How everyone on the bike feels after a bite, and how many of them shout.
fn bitten_with(passengers: &[Passenger]) -> (Vec<Mood>, usize) {
    let mut app = new_app();
    app.update();
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<Entity, With<Bike>>();
    let Ok(bike) = bikes.single(world) else { return default() };
    let seated: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    seated.into_iter().for_each(|client| world.entity_mut(client).despawn());
    for &who in passengers {
        world.spawn((Client::default(), who, Transform::default(), ChildOf(bike)));
    }
    moments(&mut app, STAY, A_LINE);
    app.world_mut().write_message(Bitten { by: Beast::Dog, who: bike, at: Vec3::ZERO });
    let mut shouts = Vec::new();
    for _ in 0..2 * A_LINE {
        app.update();
        let now = app.world().resource::<Speech>().now();
        if let Some(said) = now.filter(|said| said.moment == Moment::Bitten)
            && !shouts.contains(&said.line.fr)
        {
            shouts.push(said.line.fr);
        }
    }
    let world = app.world_mut();
    (world.query::<&Client>().iter(world).map(Client::mood).collect(), shouts.len())
}

#[test]
fn a_bite_angers_two_clients_and_one_of_them_shouts() {
    let two = [Passenger::Groom, Passenger::MarketTrader];
    assert_eq!(bitten_with(&two), (vec![Mood::Worried; 2], 1));
}

#[test]
fn a_bite_angers_a_stranger_who_says_nothing() {
    for who in [Passenger::ManInCap, Passenger::ManInOpenShirt] {
        assert_eq!(bitten_with(&[who]), (vec![Mood::Worried], 0), "{who:?}");
    }
}
