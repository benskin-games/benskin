//! The former minister of the rivers, a tilapia in a suit, and the people who fish on the banks.

use std::{f32::consts::TAU, time::Duration};

use benskin_sim::quality::Level;
use bevy::{prelude::*, time::common_conditions::on_timer};

use crate::{
    bystanders::Bystander,
    finish::TownPaint,
    minister::{Angler, Minister},
    neighbours::Neighbour,
    noise::Hears,
    on_foot::Player,
    quality::QualityChoice,
    speech::{Speech, Voice},
    walking::{Going, Model, StandIn, Variant},
};
use benskin_sim::noise::Hearer;

mod shapes;
mod sheets;
mod tilapia;

/// He is this much larger than his shape, whose mouth is about 1.9 m above the water.
const LARGE: f32 = 0.75;
/// In the hand of someone, he is only this large: a fish out of the water looks smaller. The hand holds
/// him this far above his hips.
const HELD: f32 = 0.36;
const MIDDLE: f32 = 1.0;
/// How far he goes under, in metres, and how quickly he comes and goes, per second.
const UNDER: f32 = 1.9;
const COMES: f32 = 5.0;
/// How far he rocks up and down, in metres, and to each side, in radians, and how often in a second.
const BOBS: f32 = 0.035;
const ROCKS: f32 = 0.05;
const ROCKS_AT: f32 = 0.45;
/// How much larger his mouth gets while he speaks: to the sides, up and down, and forwards. How often in
/// a second.
const OPENS: Vec3 = Vec3::new(0.35, 0.40, 0.95);
const CLOSED: Vec3 = Vec3::new(1.0, 0.85, 0.50);
const SPEAKS_AT: f32 = 3.4;
/// Someone who holds him feels him struggle: how far, in radians, and how often in a second.
const STRUGGLES: f32 = 0.35;
const STRUGGLES_AT: f32 = 2.6;

/// How often the game looks who fishes near the player.
const LOOKS_EVERY: Duration = Duration::from_millis(400);
/// Someone who is there stays until the player is this much further away, in metres.
const STAYS_FOR: f32 = 8.0;

/// Shows the minister, and those who fish.
pub struct MinisterViewPlugin;

impl Plugin for MinisterViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, (dress, (swim, speak)).chain())
            .add_systems(Update, come_and_go.run_if(on_timer(LOOKS_EVERY)));
    }
}

#[derive(Resource)]
struct Shapes {
    body: Handle<Mesh>,
    mouth: Handle<Mesh>,
    rod: Handle<Mesh>,
    plain: Handle<Mesh>,
}

fn prepare(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(Shapes {
        body: meshes.add(tilapia::body()),
        mouth: meshes.add(tilapia::mouth()),
        rod: meshes.add(shapes::rod()),
        plain: meshes.add(shapes::plain_angler()),
    });
}

/// All that one sees of the minister. How far he came up, from 0 to 1.
#[derive(Component, Default)]
struct Body(f32);

/// His thick lips.
#[derive(Component)]
struct Mouth;

fn dress(
    mut commands: Commands,
    (shapes, paint): (Res<Shapes>, Res<TownPaint>),
    ministers: Query<Entity, Added<Minister>>,
) {
    for minister in &ministers {
        let under = Transform::from_xyz(0.0, -UNDER, 0.0).with_scale(Vec3::splat(LARGE));
        commands.entity(minister).with_child((
            Body::default(),
            Mesh3d(shapes.body.clone()),
            MeshMaterial3d(paint.0.clone()),
            under,
            children![(
                Mouth,
                Mesh3d(shapes.mouth.clone()),
                MeshMaterial3d(paint.0.clone()),
                tilapia::mouth_place(),
            )],
        ));
    }
}

/// He comes up, rocks with the water and goes down again, or struggles in the hand of the one who
/// caught him.
fn swim(
    time: Res<Time>,
    ministers: Query<&Minister>,
    mut bodies: Query<(&ChildOf, &mut Body, &mut Transform)>,
) {
    for (parent, mut body, mut place) in &mut bodies {
        let Ok(minister) = ministers.get(parent.parent()) else { continue };
        let goal = if minister.dives() { 0.0 } else { 1.0 };
        body.0 += (goal - body.0) * (1.0 - (-COMES * time.delta_secs()).exp());
        let wave = |often: f32| (time.elapsed_secs() * often * TAU).sin();
        if minister.is_caught() {
            place.scale =
                place.scale.lerp(Vec3::splat(HELD), 1.0 - (-COMES * time.delta_secs()).exp());
            place.translation.y = -HELD * MIDDLE;
            place.rotation = Quat::from_rotation_z(STRUGGLES * wave(STRUGGLES_AT));
        } else {
            let up = -UNDER * (1.0 - body.0) + BOBS * wave(ROCKS_AT);
            place.translation.y = up - crate::minister::ABOVE;
            place.rotation = Quat::from_rotation_z(ROCKS * wave(ROCKS_AT * 0.7));
        }
    }
}

/// His mouth moves with his words.
fn speak(
    time: Res<Time>,
    speech: Option<Res<Speech>>,
    bodies: Query<&ChildOf, With<Body>>,
    mut mouths: Query<(&ChildOf, &mut Transform), With<Mouth>>,
) {
    let voice = speech.as_ref().and_then(|speech| speech.now()).map(|said| said.voice);
    for (body, mut place) in &mut mouths {
        let Ok(minister) = bodies.get(body.parent()) else { continue };
        let speaks = voice == Some(Voice::Person(minister.parent()));
        // Two waves together look less like a machine.
        let turns = time.elapsed_secs() * SPEAKS_AT * TAU;
        let open = 0.5 + 0.3 * turns.sin() + 0.2 * (turns * 0.43).sin();
        let open = if speaks { open } else { 0.4 };
        place.scale = CLOSED + OPENS * open;
    }
}

/// Someone who fishes, as a body on the bank.
#[derive(Component)]
struct Fishes(Entity);

/// How many of them are there at once on this level, and how near they are, in metres.
fn limits(level: Level) -> (usize, f32) {
    match level {
        Level::Least | Level::Light => (1, 60.0),
        Level::Medium => (1, 90.0),
        Level::Strong | Level::Full => (2, 130.0),
    }
}

fn come_and_go(
    mut commands: Commands,
    (shapes, paint): (Res<Shapes>, Res<TownPaint>),
    tier: Option<Res<QualityChoice>>,
    player: Player<(Without<Angler>, Without<Fishes>)>,
    anglers: Query<(Entity, &Transform), With<Angler>>,
    there: Query<(Entity, &Fishes)>,
) {
    let (most, seen) = limits(tier.map_or(Level::Medium, |tier| tier.level()));
    let eye = player.place().translation;
    let body_of = |angler: Entity| there.iter().find(|(_, it)| it.0 == angler).map(|it| it.0);
    let mut near: Vec<_> = anglers
        .iter()
        .filter_map(|(angler, place)| {
            let bonus = if body_of(angler).is_some() { STAYS_FOR } else { 0.0 };
            let away = place.translation.distance(eye) - bonus;
            (away < seen).then_some((away, angler, place))
        })
        .collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0));
    near.truncate(most);
    for (body, fishes) in &there {
        if !near.iter().any(|it| it.1 == fishes.0) {
            commands.entity(body).despawn();
        }
    }
    for (_, angler, &place) in near.into_iter().filter(|it| body_of(it.1).is_none()) {
        let number = angler.index_u32() as u8;
        let model = Model::Neighbour(Neighbour::Fisherman);
        commands
            .spawn((
                Name::new("Someone who fishes"),
                Fishes(angler),
                place,
                Visibility::default(),
                Going::default(),
                Hears::new(Hearer::Person, number.into()),
                Bystander { can_fall: true, has_own_way: false },
            ))
            .with_child((
                StandIn,
                Mesh3d(shapes.plain.clone()),
                MeshMaterial3d(paint.0.clone()),
                Transform::from_rotation(model.ahead()),
            ))
            .with_child((
                model,
                Variant { coat: 0, number },
                Transform::from_rotation(model.ahead()),
            ))
            .with_child((
                Name::new("Rod"),
                Mesh3d(shapes.rod.clone()),
                MeshMaterial3d(paint.0.clone()),
                Transform::default(),
            ));
    }
}
