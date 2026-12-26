//! Lets the player and another rider want the same client, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::Bike,
    client::Client,
    ground::Shape,
    police::Check,
    police_view::PoliceViewPlugin,
    ports::TextStore,
    riders::{OtherRider, RidersPlugin, RidersRoad, Traffic, Waving, from_the_front},
    rivals::{KeepRespectPlugin, Respected, RivalsPlugin},
    second_client::Seat,
    settings::Spoken,
    speech::{Speech, SpeechPlugin},
};
use benskin_sim::{
    checkpoint::Officer,
    colleagues::{Deed, Opinion, Respect},
    relief::Relief,
    story::Moment,
};
use bevy::{
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode},
    prelude::*,
    time::TimeUpdateStrategy,
};

const STEPS_PER_SECOND: u32 = 64;

fn known_for(deed: Deed) -> Respect {
    [deed; 10].into_iter().fold(Respect::default(), Respect::after)
}

/// One client who waves, the clients behind the player, and a rider who comes for the client.
struct Street {
    app: App,
    client: Entity,
    at: Vec3,
    rider: Entity,
}

/// The player rides alone.
fn street(store: &MemoryStore) -> Street {
    street_with(0, store)
}

fn street_with(on_board: usize, store: &MemoryStore) -> Street {
    let mut app = App::new();
    app.add_plugins((
        (MinimalPlugins, TransformPlugin, SimulationPlugin),
        (RidersPlugin, RivalsPlugin, SpeechPlugin),
        KeepRespectPlugin::new(store.clone()),
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
    .insert_resource(Shape(Relief::flat()))
    .insert_resource(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY })
    .insert_resource(RidersRoad::STREET)
    .init_resource::<Spoken>();
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let seated: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    seated.into_iter().for_each(|client| world.entity_mut(client).despawn());
    let bikes: Vec<_> = world.query_filtered::<Entity, With<Bike>>().iter(world).collect();
    for bike in bikes {
        (0..on_board).for_each(|_| {
            world.spawn((Client::default(), Seat::default(), Transform::default(), ChildOf(bike)));
        });
    }
    let mut waving = world.query_filtered::<(Entity, &Transform), With<Waving>>();
    let (client, at) = waving
        .single(world)
        .map_or((Entity::PLACEHOLDER, Vec3::NAN), |(client, place)| (client, place.translation));
    let shape = Shape(Relief::flat());
    let rider = world.spawn(from_the_front(&shape, 1, 0, at.z - 45.0)).id();
    Street { app, client, at, rider }
}

impl Street {
    fn put_the_player(&mut self, place: Vec3) {
        let world = self.app.world_mut();
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        for (mut bike, mut velocity) in bikes.iter_mut(world) {
            bike.translation = place.with_y(0.6);
            velocity.0 = Vec3::ZERO;
        }
    }

    /// Lets time pass until this is true, and returns the moments that someone talked about.
    fn until(&mut self, done: impl Fn(&World, &Self) -> bool) -> Vec<Moment> {
        let mut said = Vec::new();
        for _ in 0..20 * STEPS_PER_SECOND {
            self.app.update();
            let now = self.app.world().resource::<Speech>().now().map(|said| said.moment);
            if let Some(now) = now
                && said.last() != Some(&now)
            {
                said.push(now);
            }
            if done(self.app.world(), self) {
                break;
            }
        }
        assert!(done(self.app.world(), self), "it never happens, but {said:?}");
        said
    }

    fn on_board(&mut self) -> usize {
        let world = self.app.world_mut();
        world.query::<&Client>().iter(world).count()
    }

    fn opinion(&self) -> Opinion {
        self.app.world().resource::<Respected>().opinion()
    }
}

fn bargains(world: &World, street: &Street) -> bool {
    world.get::<OtherRider>(street.rider).is_some_and(OtherRider::bargains)
}

fn client_is_gone(world: &World, street: &Street) -> bool {
    world.get::<Waving>(street.client).is_some_and(|client| !client.waits())
}

/// Beside the client, away from the road, so that nobody rides around the player.
fn next_to(at: Vec3) -> Vec3 {
    at + Vec3::X * 2.5 * at.x.signum()
}

fn away_from(at: Vec3) -> Vec3 {
    at + Vec3::X * 12.0 * at.x.signum()
}

fn saved(store: &MemoryStore) -> Option<Respect> {
    store.load().map(|text| Respect::from_text(&text))
}

#[test]
fn a_player_who_takes_a_client_from_a_rider_who_bargains_is_a_thief() {
    let store = MemoryStore::default();
    let mut street = street(&store);
    street.put_the_player(away_from(street.at));
    street.until(bargains);
    street.put_the_player(next_to(street.at));
    let said = street.until(client_is_gone);
    street.app.update();
    street.app.update();
    assert_eq!(saved(&store), Some(Respect::default().after(Deed::Stole)), "{said:?}");
    assert_eq!(street.on_board(), 1);
}

#[test]
fn a_player_who_leaves_the_client_to_the_rider_is_fair() {
    let store = MemoryStore::default();
    let mut street = street(&store);
    street.put_the_player(away_from(street.at));
    let mut said = street.until(client_is_gone);
    said.extend(street.until(|world, _| {
        let now = world.resource::<Speech>().now();
        now.is_some_and(|said| said.moment == Moment::TakesTheClient)
    }));
    assert!(said.contains(&Moment::Undercuts), "{said:?}");
    assert_eq!(saved(&store), Some(Respect::default().after(Deed::GaveWay)));
}

#[test]
fn one_client_on_board_leaves_a_seat_that_a_rider_can_be_robbed_for() {
    let store = MemoryStore::default();
    let mut street = street_with(1, &store);
    street.put_the_player(away_from(street.at));
    street.until(bargains);
    street.put_the_player(next_to(street.at));
    street.until(client_is_gone);
    street.app.update();
    street.app.update();
    assert_eq!(saved(&store), Some(Respect::default().after(Deed::Stole)));
    assert_eq!(street.on_board(), 2);
}

#[test]
fn a_player_with_two_clients_neither_steals_nor_gives_way() {
    let store = MemoryStore::default();
    let mut street = street_with(2, &store);
    street.put_the_player(next_to(street.at));
    let said = street.until(client_is_gone);
    street.app.update();
    assert_eq!((saved(&store), street.on_board()), (None, 2));
    assert!(!said.contains(&Moment::Undercuts), "{said:?}");
}

#[test]
fn a_client_whom_nobody_else_wants_changes_nothing() {
    let store = MemoryStore::default();
    let mut street = street(&store);
    street.put_the_player(next_to(street.at));
    street.until(client_is_gone);
    street.app.update();
    assert_eq!(saved(&store), None);
}

#[test]
fn a_player_too_far_away_gives_nothing_up() {
    let store = MemoryStore::default();
    let mut street = street(&store);
    street.put_the_player(street.at + Vec3::X * 35.0 * street.at.x.signum());
    street.until(client_is_gone);
    street.app.update();
    assert_eq!(saved(&store), None);
}

#[test]
fn a_rival_is_insulted_and_a_colleague_greeted_after_a_new_start() {
    for (deed, opinion, moment) in [
        (Deed::Stole, Opinion::Rival, Moment::InsultsRival),
        (Deed::GaveWay, Opinion::Colleague, Moment::GreetsColleague),
    ] {
        let store = MemoryStore::default();
        store.save(&known_for(deed).to_text()).unwrap();
        let mut street = street(&store);
        assert_eq!(street.opinion(), opinion);
        // Nobody bargains here: the rider only passes.
        street.app.world_mut().entity_mut(street.client).despawn();
        // The silence before small talk comes first.
        for second in 0..9 {
            street.put_the_player(street.at + Vec3::Z * (60.0 + second as f32));
            (0..STEPS_PER_SECOND).for_each(|_| street.app.update());
        }
        let rider = street.app.world().get::<Transform>(street.rider).unwrap().translation;
        street.put_the_player(rider + Vec3::X * 5.0);
        let said = street.until(|world, _| world.resource::<Speech>().now().is_some());
        assert_eq!(said, [moment]);
    }
}

/// Whether someone stands beside the road and flashes before this check.
fn has_a_colleague(check: Check) -> bool {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, AssetPlugin::default(), PoliceViewPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        // What lies around a check comes from files.
        .init_asset::<Image>()
        .init_asset::<Gltf>()
        .init_asset::<GltfNode>()
        .init_asset::<GltfMesh>()
        .init_asset::<GltfMaterial>()
        .insert_resource(Shape(Relief::flat()));
    app.world_mut().spawn((Bike, Transform::from_xyz(0.0, 0.6, 200.0)));
    app.world_mut().spawn((check, Transform::default(), Visibility::default()));
    app.update();
    let world = app.world_mut();
    world.query::<&Name>().iter(world).any(|name| name.as_str() == "Colleague")
}

#[test]
fn nobody_stands_before_a_check_that_a_rival_rides_up_to() {
    let check = || Check::new(Officer::Honest, 1.0);
    assert!(has_a_colleague(check()));
    assert!(!has_a_colleague(check().warned(false)));
}
