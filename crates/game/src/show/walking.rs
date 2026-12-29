//! Models that walk: animals, the passengers, the driver off his bike, and the man who pushes a handcart. Their feet
//! and their wheels follow the way they really go. `assets/models/SOURCES.txt` says where the models come from.
//! Until a model is loaded, when it is missing, and far away on the lowest tier, a plain shape stands
//! in for it.

use std::sync::PoisonError;

use benskin_sim::chase::Beast;
use bevy::{
    gltf::{Gltf, GltfMeshName},
    mesh::skinning::SkinnedMesh,
    platform::collections::HashMap,
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::{
    chase, chase_view, crossing, crossing_view,
    hazard::{GOAT_SIZE, Goat, stay_on_the_ground},
    mirror::Eye,
    onlookers,
    pedestrians::hand_over,
    quality::{self, QualityChoice},
    runaway, townsfolk, way_home,
};

mod clips;
mod coats;
mod far;
mod files;
mod fingers;
mod idle_limbs;
mod in_water;
mod model;
mod posed;
mod presence;
mod stepping;
mod still;
mod weld;

pub(crate) use clips::{
    ANGER, CARRIED, CATCH_BREATH, DRINK, KNEEL, MEND, PAY, RIDE, SIT, SIT_ORDER, STEER, STOP_ORDER,
    WAIT, WALLOW,
};
use coats::wear_coats;
pub(crate) use far::{Body, is_far};
use far::{Copies, wear_the_right_copy};
pub(crate) use files::Models;
use files::{load_again, tell_what_is_missing};
pub use model::Model;
pub(crate) use model::{Movement, ZEBU};
pub(crate) use posed::Poses;
use presence::{Away, come_and_go};
pub use stepping::Going;
use stepping::{EitherLook, face_ahead, roll, step, turn_wheels};
pub(crate) use stepping::{Rolls, looking};

/// How fast the measured speed follows the real one, per second.
const FOLLOWS: f32 = 12.0;
/// On the light levels, a model is only drawn nearer than this, in metres. Farther away its plain
/// shape does, for the triangles of a whole herd are too many for a slow phone.
const NEAR_WHEN_LIGHT: f32 = 40.0;
/// A model stays until it is this much farther, so it does not flicker, in metres.
const STAYS_FOR: f32 = 5.0;

/// What this one does while they stand, in place of what their model does.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Standing(pub(crate) &'static str);

/// What this one always does, however fast their body goes: someone on a bike.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Keeps {
    pub(crate) clip: &'static str,
    /// The moment of the clip that they hold, in seconds. `None` plays it over and over.
    pub(crate) at: Option<f32>,
}

/// On the lowest tier, the models of this body are only drawn nearer than this, in metres.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct DrawnNear(pub(crate) f32);

/// Which texture and which moment of its steps a [`Model`] has.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    /// The coat, counted round: 0 is that of the file.
    pub coat: u8,
    /// Tells it apart from the others, so that they do not all step together.
    pub number: u8,
}

/// The plain shape that stands in for the models of its parent.
#[derive(Component)]
pub struct StandIn;

/// A model that is there, with what moves in it.
#[derive(Component, Default)]
pub struct Shown {
    pub(crate) player: Option<Entity>,
    wheels: Vec<Entity>,
    skins: Vec<Entity>,
    /// Nobody sees it and no clip moves it: what turns a bone each frame would turn it ever further.
    pub(crate) rests: bool,
    idle: idle_limbs::Idle,
    plays: Option<&'static str>,
}

/// A loaded file, with its movements.
struct Ready {
    file: AssetId<Gltf>,
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    movements: HashMap<&'static str, AnimationNodeIndex>,
}

/// Shows every [`Model`], and the goats.
pub struct WalkingPlugin;

impl Plugin for WalkingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Models>()
            .init_resource::<Copies>()
            .init_resource::<chase_view::Looks>()
            .init_resource::<crossing_view::Looks>()
            .add_systems(
                Update,
                (load, load_again.run_if(resource_exists_and_changed::<QualityChoice>))
                    .chain()
                    .before(prepare),
            )
            .add_systems(
                FixedUpdate,
                measure
                    .after(crossing::cross)
                    .after(chase::hunt)
                    .after(stay_on_the_ground)
                    .after(runaway::run)
                    .after(way_home::go_home)
                    .after(onlookers::watch)
                    .after(townsfolk::live),
            )
            .add_systems(
                Update,
                (
                    tell_what_is_missing,
                    prepare,
                    show_goats,
                    come_and_go.run_if(crate::town_view::takes_turns(3)),
                    show,
                    choose_the_look,
                    wear_the_right_copy,
                    wear_coats,
                    in_water::show,
                    in_water::keep_the_coat,
                    hand_over,
                    face_ahead,
                    (step, idle_limbs::forget, fingers::hold_still).chain(),
                    turn_wheels,
                    roll,
                )
                    .chain(),
            );
    }
}

/// Loads the file of each model that just came, or that someone asked for.
fn load(
    assets: Res<AssetServer>,
    tier: Option<Res<QualityChoice>>,
    (mut models, mut copies): (ResMut<Models>, ResMut<Copies>),
    new: Query<&Model, Added<Model>>,
) {
    let level = tier.as_ref().map(|tier| tier.level());
    let shown = quality::now(tier);
    let models = &mut *models;
    let mut wanted =
        std::mem::take(models.wanted.get_mut().unwrap_or_else(PoisonError::into_inner));
    wanted.extend(&new);
    for model in wanted {
        models.files.entry(model).or_insert_with(|| assets.load(model.file_on(level)));
        copies.expect(model, shown, &assets);
    }
}

/// Makes the graph of the movements of each file, once.
fn prepare(
    mut models: ResMut<Models>,
    files: Res<Assets<Gltf>>,
    (mut graphs, mut clips): (ResMut<Assets<AnimationGraph>>, ResMut<Assets<AnimationClip>>),
) {
    let is_done = models
        .files
        .iter()
        .all(|(model, file)| models.ready.get(model).is_some_and(|it| it.file == file.id()));
    if is_done {
        return;
    }
    let Models { files: handles, ready, .. } = &mut *models;
    for (&model, handle) in handles.iter() {
        if ready.get(&model).is_some_and(|it| it.file == handle.id()) {
            continue;
        }
        let Some(file) = files.get(handle) else { continue };
        let Some(scene) = file.default_scene.clone().or_else(|| file.scenes.first().cloned())
        else {
            continue;
        };
        still::leave_out(&mut clips, file.animations.iter());
        let mut graph = AnimationGraph::new();
        let names = [model.walking(), model.running()].into_iter().flatten().map(|it| it.0);
        let movements = names
            .chain(model.standing())
            .chain(model.others().iter().copied())
            .filter_map(|name| {
                let clip = file.named_animations.get(name)?.clone();
                Some((name, graph.add_clip(clip, 1.0, graph.root)))
            })
            .collect();
        ready
            .insert(model, Ready { file: handle.id(), scene, graph: graphs.add(graph), movements });
    }
}

fn show_goats(
    mut commands: Commands,
    mut plain: ResMut<chase_view::Looks>,
    mut crossers: ResMut<crossing_view::Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    goats: Query<Entity, (With<Goat>, Without<Going>)>,
) {
    for (number, goat) in (0..).zip(&goats) {
        let plain = plain.plain(Beast::Goat, &mut crossers, &mut meshes, &mut materials);
        let stand_in = (StandIn, plain);
        let model = (
            Model::Goat,
            Variant { number, ..default() },
            Transform::from_xyz(0.0, -GOAT_SIZE.y / 2.0, 0.0),
        );
        commands.entity(goat).insert((Going::default(), Visibility::default())).with_children(
            |goat| {
                goat.spawn(stand_in);
                goat.spawn(model);
            },
        );
    }
}

/// So many bodies that nobody sees get their scene in one frame. A new map brings hundreds of them, and
/// all at once they take half a second.
const UNSEEN_IN_A_FRAME: u8 = 4;

/// A model whose scenes all come to life.
#[derive(Component)]
struct Awaited;

type NeedsAScene = (
    Entity,
    &'static Model,
    Option<&'static WorldAssetRoot>,
    Has<Awaited>,
    Option<&'static InheritedVisibility>,
);

/// Gives each model its scene, and another one when the tier changes its file.
///
/// What hangs on a part of the old scene goes first: [`hand_over`] brings it back. Bevy only looks for
/// the parent of a new scene before it takes the old scenes away, so the scene of a thing on a hand
/// that goes in the same frame would stop the game.
fn show(
    mut commands: Commands,
    models: Res<Models>,
    all: Query<NeedsAScene, Without<Away>>,
    children: Query<&Children>,
    scenes: Query<(), With<WorldAssetRoot>>,
) {
    let mut left = UNSEEN_IN_A_FRAME;
    for (entity, model, scene, is_awaited, seen) in &all {
        let Some(ready) = models.ready.get(model) else { continue };
        if scene.is_some_and(|scene| scene.0 == ready.scene) {
            continue;
        }
        if !seen.is_some_and(|it| it.get()) {
            if left == 0 {
                continue;
            }
            left -= 1;
        }
        for held in children.iter_descendants(entity).filter(|&it| scenes.contains(it)) {
            commands.entity(held).try_despawn();
        }
        let mut shown = commands.entity(entity);
        shown.remove::<(Shown, fingers::KeepStill)>().insert(WorldAssetRoot(ready.scene.clone()));
        if !is_awaited {
            shown.insert(Awaited).observe(bring_to_life);
        }
    }
}

type Part = (
    Has<AnimationPlayer>,
    Option<&'static Name>,
    Option<&'static Mesh3d>,
    Has<SkinnedMesh>,
    Option<&'static GltfMeshName>,
);

/// Once a model is there: finds what moves in it.
fn bring_to_life(
    there: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Res<Models>,
    models_there: Query<(&Model, Option<&ChildOf>)>,
    bodies: Query<(), With<Going>>,
    children: Query<&Children>,
    parts: Query<Part>,
) {
    let Ok((model, body)) = models_there.get(there.entity) else { return };
    let mut what_moves = Shown::default();
    for part in children.iter_descendants(there.entity) {
        let Ok((plays, name, mesh, has_bones, shape)) = parts.get(part) else { continue };
        if plays && let Some(ready) = models.ready.get(model) {
            let graph = AnimationGraphHandle(ready.graph.clone());
            commands.entity(part).insert((graph, AnimationTransitions::new()));
            what_moves.player = Some(part);
        }
        if name.is_some_and(|name| name.starts_with("wheel_")) {
            what_moves.wheels.push(part);
        }
        if has_bones {
            what_moves.skins.push(part);
        }
        let shape = shape.filter(|_| !has_bones).map(|it| it.0.clone());
        if let Some(mesh) = mesh.filter(|_| has_bones || shape.is_some()) {
            let body = Body::new(*model, shape, mesh.0.clone());
            commands.entity(part).insert(body);
        }
    }
    if what_moves.player.is_some() && body.is_some_and(|body| bodies.contains(body.parent())) {
        // Nobody sees them before their first movement: `choose_the_look` shows them again.
        commands.entity(there.entity).insert(Visibility::Hidden);
    }
    commands.entity(there.entity).insert(what_moves);
}

/// Draws either the models of a body, or its plain shapes.
fn choose_the_look(
    tier: Option<Res<QualityChoice>>,
    eyes: Query<&GlobalTransform, Eye>,
    bodies: Query<(&GlobalTransform, &Children, Option<&DrawnNear>), With<Going>>,
    models: Query<(Has<Shown>, Has<Away>), With<Model>>,
    mut looks: Query<(&mut Visibility, Has<Model>), EitherLook>,
) {
    let everywhere = tier.is_none_or(|tier| !tier.level().is_light());
    for (place, children, near) in &bodies {
        let mine = || children.iter().filter_map(|child| models.get(child).ok());
        let is_away = mine().any(|(_, is_away)| is_away);
        // The plain shape of a cart stands in for the man too, so it waits for both.
        if mine().next().is_none() || !is_away && !mine().all(|(is_there, _)| is_there) {
            continue;
        }
        let is_drawn = children.iter().any(|child| {
            looks.get(child).is_ok_and(|(look, is_model)| is_model && *look != Visibility::Hidden)
        });
        let near = near.map_or(NEAR_WHEN_LIGHT, |near| near.0);
        let until = if is_drawn { near + STAYS_FOR } else { near };
        let is_near = !is_away
            && (everywhere
                || eyes.iter().any(|eye| eye.translation().distance(place.translation()) < until));
        for child in children {
            let Ok((mut look, is_model)) = looks.get_mut(*child) else { continue };
            look.set_if_neq(if is_model == is_near {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

/// Measures how fast everyone really goes, whatever moves them.
fn measure(time: Res<Time>, mut bodies: Query<(&Transform, &mut Going)>) {
    let seconds = time.delta_secs();
    if seconds <= 0.0 {
        return;
    }
    let blend = 1.0 - (-FOLLOWS * seconds).exp();
    for (place, mut going) in &mut bodies {
        let step = going.last.map_or(Vec2::ZERO, |last| place.translation.xz() - last.xz());
        if step != Vec2::ZERO {
            going.towards = step;
        }
        let step = step.length();
        going.way += step;
        going.speed += (step / seconds - going.speed) * blend;
        going.last = Some(place.translation);
    }
}

#[cfg(test)]
mod tests;
