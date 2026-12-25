//! How the owners of the yards look, with their pots, their ropes and their dogs.

use benskin_sim::crossing::Who;
use bevy::prelude::*;

use crate::{
    client::Passenger,
    crossing_view::{Block, EARTH, Looks, RED, built},
    lamps::fire,
    pedestrians::Pedestrian,
    view::{CREAM, RIPE_PLANTAIN},
    walking::{DrawnNear, Going, Model, StandIn, Variant},
    yards::{Owner, Pot, ROPE, Rope, TALL, WatchDog},
};

/// On the light levels, an owner and a dog are models from this far, in metres.
const DRAWN: f32 = 16.0;
/// A rag hangs on the rope this often, in metres, so that a rider sees it from the road.
const RAG_EVERY: f32 = 0.55;
/// The colours of the rags, one after the other.
const RAGS: [Color; 3] = [RED, CREAM, RIPE_PLANTAIN];
/// The pot stands on the stones of its fire, this high, in metres.
const ON_THE_STONES: f32 = 0.17;
/// The flames are this high above the ground, in metres.
const FLAMES: f32 = 0.12;

/// Shows who and what is in the yards.
pub struct YardsViewPlugin;

impl Plugin for YardsViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(Update, (dress, tie, cook, leave_the_fire));
    }
}

/// Who owns the yard with this number, and the plain shape that stands in for them.
fn who_owns(yard: usize) -> (Model, u8) {
    match yard % 3 {
        0 => (Model::Passenger(Passenger::Grandfather), 2),
        1 => (Model::Pedestrian(Pedestrian::OldWoman), 2),
        _ => (Model::Pedestrian(Pedestrian::Mother), 0),
    }
}

type Newcomer = Or<(Added<Owner>, Added<WatchDog>)>;

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bodies: Query<(Entity, Option<&Owner>), Newcomer>,
) {
    for (body, owner) in &bodies {
        let mut body = commands.entity(body);
        body.insert((Going::default(), DrawnNear(DRAWN)));
        let Some(owner) = owner else {
            body.with_child((
                Model::Dog,
                Variant::default(),
                Transform::from_rotation(Model::Dog.ahead()),
            ));
            continue;
        };
        let (model, look) = who_owns(owner.yard);
        let plain = looks.plain((Who::Adult, look), &mut meshes, &mut materials);
        let on_the_ground = Transform::from_xyz(0.0, -TALL / 2.0, 0.0).with_rotation(model.ahead());
        let number = owner.yard as u8;
        body.with_child((StandIn, plain)).with_child((
            model,
            Variant { number, ..default() },
            on_the_ground,
        ));
    }
}

/// Two posts, the rope between them and its rags, for a rope of this length.
fn rope(length: f32) -> Vec<Block> {
    let post =
        |side: f32| ([0.09, ROPE + 0.15, 0.09], EARTH, [side * length / 2.0, ROPE / 2.0, 0.0]);
    let mut blocks =
        vec![post(-0.96), post(0.96), ([length * 0.96, 0.03, 0.03], CREAM, [0.0, ROPE, 0.0])];
    let count = (length / RAG_EVERY) as u8;
    let rags = (1..count).zip(RAGS.into_iter().cycle());
    blocks.extend(rags.map(|(number, color)| {
        let x = f32::from(number) * length / f32::from(count) - length / 2.0;
        ([0.16, 0.34, 0.02], color, [x, ROPE - 0.17, 0.0])
    }));
    blocks
}

fn tie(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    ropes: Query<(Entity, &Rope), Added<Rope>>,
) {
    for (entity, &Rope { length }) in &ropes {
        let shape = (Mesh3d(meshes.add(built(rope(length), 0.0))), looks.paint(&mut materials));
        commands.entity(entity).insert(shape);
    }
}

/// The fire under a pot. It stays when the pot rolls away.
#[derive(Component)]
struct Fire(Entity);

fn cook(
    mut commands: Commands,
    assets: Res<AssetServer>,
    pots: Query<(Entity, &Transform), Added<Pot>>,
) {
    let model = |name: &str| {
        let file = format!("models/{name}.glb");
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(file)))
    };
    for (pot, place) in &pots {
        commands.entity(pot).with_child((
            Name::new("Cooking pot"),
            model("prop-cooking-pot"),
            Transform::from_xyz(0.0, ON_THE_STONES, 0.0),
        ));
        commands
            .spawn((Name::new("Cooking fire"), Fire(pot), model("prop-cooking-fire"), *place))
            .with_child(fire(Vec3::Y * FLAMES, true));
    }
}

fn leave_the_fire(
    mut commands: Commands,
    mut gone: RemovedComponents<Pot>,
    fires: Query<(Entity, &Fire)>,
) {
    for pot in gone.read() {
        for (fire, _) in fires.iter().filter(|(_, fire)| fire.0 == pot) {
            commands.entity(fire).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rope_reaches_both_walls_and_shows_a_rag_wherever_a_rider_looks() {
        for length in [3.2, 4.0, 7.2_f32] {
            let blocks = rope(length);
            let ends = blocks.iter().map(|(size, _, at)| at[0].abs() + size[0] / 2.0);
            assert!((ends.fold(0.0, f32::max) - length / 2.0).abs() < 0.1);
            assert!(blocks.len() * 12 < 260, "{} boxes", blocks.len());
            assert!(blocks.len() > 6);
        }
    }
}
