//! Models that walk: animals, and the man who pushes a handcart. Their feet and their wheels follow
//! the way they really go. `assets/models/SOURCES.txt` says where the models come from.
//!
//! Until a model is loaded, when it is missing, and far away on the lowest tier, a plain shape stands
//! in for it.

use std::{f32::consts::FRAC_PI_2, time::Duration};

use avian3d::prelude::LinearVelocity;
use benskin_sim::quality::Quality;
use bevy::{
    animation::RepeatAnimation, asset::AssetLoadFailedEvent, gltf::Gltf,
    platform::collections::HashMap, prelude::*, world_serialization::WorldInstanceReady,
};

use crate::{
    crossing,
    hazard::{GOAT_SIZE, Goat, stay_on_the_ground},
    quality::QualityChoice,
    view::CREAM,
};

/// How long one movement melts into the next.
const MELTS: Duration = Duration::from_millis(250);
/// Slower than this is standing, in metres per second.
const STANDS: f32 = 0.05;
/// Someone who goes this many times faster than their walk runs instead.
const RUNS_FROM: f32 = 2.5;
/// How fast the measured speed follows the real one, per second.
const FOLLOWS: f32 = 12.0;
/// How fast a goat turns around, per second.
const TURNING: f32 = 6.0;
/// Radius of a wheel of the handcart, in metres.
const WHEEL_RADIUS: f32 = 0.33;
/// On the lowest tier, a model is only drawn nearer than this, in metres. Farther away its plain
/// shape does, for the triangles of a whole herd are too many for a slow phone.
const NEAR_ON_LOW: f32 = 40.0;
/// A model stays until it is this much farther, so it does not flicker, in metres.
const STAYS_FOR: f32 = 5.0;
/// How much later in their steps each one is than the one before, in seconds.
const OUT_OF_STEP: f32 = 0.37;

/// A model that moves.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// A humped cow with long horns.
    Zebu,
    /// A goat.
    Goat,
    /// A hen. Her chicks are the same model, smaller.
    Hen,
    /// The cart alone, with its load. Its wheels turn.
    Handcart,
    /// The man who pushes the cart.
    Pusher,
}

/// A movement, by its name in the file, and the speed at which its feet do not slide, in metres per
/// second.
type Movement = (&'static str, f32);

impl Model {
    /// Every model.
    pub const ALL: [Self; 5] = [Self::Zebu, Self::Goat, Self::Hen, Self::Handcart, Self::Pusher];

    /// Its file, among the assets of the game.
    #[must_use]
    pub fn file(self) -> &'static str {
        match self {
            Self::Zebu => "models/zebu.glb",
            Self::Goat => "models/goat.glb",
            Self::Hen => "models/hen.glb",
            Self::Handcart => "models/handcart.glb",
            Self::Pusher => "models/handcart-pusher.glb",
        }
    }

    /// The textures of its other coats. Coat 0 is the one in the file.
    fn coats(self) -> &'static [&'static str] {
        match self {
            Self::Zebu => &["models/zebu-brown-small.png", "models/zebu-black-small.png"],
            _ => &[],
        }
    }

    /// What it does while it stands. Without one, it stops in the middle of a step.
    fn standing(self) -> Option<&'static str> {
        match self {
            Self::Zebu | Self::Goat => Some("idle"),
            Self::Hen => Some("peck"),
            Self::Handcart | Self::Pusher => None,
        }
    }

    fn walking(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("walk", 1.25)),
            Self::Goat => Some(("walk", 0.5)),
            Self::Hen => Some(("walk", 0.2)),
            Self::Pusher => Some(("push", 1.42)),
            Self::Handcart => None,
        }
    }

    fn running(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("run", 6.8)),
            Self::Goat => Some(("run", 2.8)),
            Self::Hen => Some(("run", 0.89)),
            Self::Handcart | Self::Pusher => None,
        }
    }

    /// The movement for this speed, and how fast to play it.
    fn movement(self, speed: f32) -> Option<(&'static str, f32)> {
        if speed < STANDS
            && let Some(name) = self.standing()
        {
            return Some((name, 1.0));
        }
        let walk = self.walking()?;
        let run = self.running().filter(|_| speed > RUNS_FROM * walk.1);
        let (name, natural) = run.unwrap_or(walk);
        Some((name, speed / natural))
    }

    /// Turns it to look towards `-z`, as everything in the game does. The files of the animals and
    /// the people look towards `z`, and that of the cart towards `-x`, as the bike.
    #[must_use]
    pub fn ahead(self) -> Quat {
        match self {
            Self::Handcart => Quat::from_rotation_y(-FRAC_PI_2),
            _ => Quat::from_rotation_y(std::f32::consts::PI),
        }
    }
}

/// Which texture and which moment of its steps a [`Model`] has.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    /// The coat, counted round: 0 is that of the file.
    pub coat: u8,
    /// Tells it apart from the others, so that they do not all step together.
    pub number: u8,
}

/// How someone really goes. It sits on the body, and its models are its children.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Going {
    /// In metres per second.
    speed: f32,
    /// In metres, since the start.
    way: f32,
    last: Option<Vec3>,
}

/// The plain shape that stands in for the models of its parent.
#[derive(Component)]
pub struct StandIn;

/// A model that is there, with what moves in it.
#[derive(Component, Default)]
pub struct Shown {
    player: Option<Entity>,
    wheels: Vec<Entity>,
    plays: Option<&'static str>,
}

/// A loaded file, with its movements.
struct Ready {
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    movements: HashMap<&'static str, AnimationNodeIndex>,
}

/// The files, and what is made of them once.
#[derive(Resource, Default)]
struct Models {
    files: HashMap<Model, Handle<Gltf>>,
    ready: HashMap<Model, Ready>,
    coats: HashMap<(Model, usize), Handle<StandardMaterial>>,
}

/// Shows every [`Model`], and the goats.
pub struct WalkingPlugin;

impl Plugin for WalkingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Models>()
            .add_systems(Startup, load)
            .add_systems(FixedUpdate, measure.after(crossing::cross).after(stay_on_the_ground))
            .add_systems(
                Update,
                (
                    tell_what_is_missing,
                    prepare,
                    show_goats,
                    show,
                    choose_the_look,
                    wear_coats,
                    face_ahead,
                    step,
                    roll,
                )
                    .chain(),
            );
    }
}

fn load(assets: Res<AssetServer>, mut models: ResMut<Models>) {
    models.files = Model::ALL.map(|model| (model, assets.load(model.file()))).into();
}

fn tell_what_is_missing(mut failures: MessageReader<AssetLoadFailedEvent<Gltf>>) {
    for failure in failures.read() {
        error!(
            "cannot load {}: a plain shape stands in for it. Install the game again, or restore the file from git.",
            failure.path
        );
    }
}

/// Makes the graph of the movements of each file, once.
fn prepare(
    mut models: ResMut<Models>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    if models.ready.len() == models.files.len() {
        return;
    }
    let Models { files: handles, ready, .. } = &mut *models;
    for (&model, handle) in handles.iter() {
        if ready.contains_key(&model) {
            continue;
        }
        let Some(file) = files.get(handle) else { continue };
        let Some(scene) = file.default_scene.clone().or_else(|| file.scenes.first().cloned())
        else {
            continue;
        };
        let mut graph = AnimationGraph::new();
        let names = [model.walking(), model.running()].into_iter().flatten().map(|it| it.0);
        let movements = names
            .chain(model.standing())
            .filter_map(|name| {
                let clip = file.named_animations.get(name)?.clone();
                Some((name, graph.add_clip(clip, 1.0, graph.root)))
            })
            .collect();
        ready.insert(model, Ready { scene, graph: graphs.add(graph), movements });
    }
}

fn show_goats(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    goats: Query<Entity, (With<Goat>, Without<Going>)>,
) {
    for (number, goat) in (0..).zip(&goats) {
        let stand_in = (
            StandIn,
            Mesh3d(meshes.add(Cuboid::from_size(GOAT_SIZE))),
            MeshMaterial3d(materials.add(CREAM)),
        );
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

type NotShown = (Without<WorldAssetRoot>, With<Model>);

fn show(mut commands: Commands, models: Res<Models>, waiting: Query<(Entity, &Model), NotShown>) {
    for (entity, model) in &waiting {
        let Some(ready) = models.ready.get(model) else { continue };
        commands.entity(entity).insert(WorldAssetRoot(ready.scene.clone())).observe(bring_to_life);
    }
}

/// Once a model is there: finds what moves in it.
fn bring_to_life(
    there: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Res<Models>,
    models_there: Query<&Model>,
    children: Query<&Children>,
    parts: Query<(Has<AnimationPlayer>, Option<&Name>)>,
) {
    let Ok(model) = models_there.get(there.entity) else { return };
    let mut what_moves = Shown::default();
    for part in children.iter_descendants(there.entity) {
        let Ok((plays, name)) = parts.get(part) else { continue };
        if plays && let Some(ready) = models.ready.get(model) {
            let graph = AnimationGraphHandle(ready.graph.clone());
            commands.entity(part).insert((graph, AnimationTransitions::new()));
            what_moves.player = Some(part);
        }
        if name.is_some_and(|name| name.starts_with("wheel_")) {
            what_moves.wheels.push(part);
        }
    }
    commands.entity(there.entity).insert(what_moves);
}

type EitherLook = Or<(With<Model>, With<StandIn>)>;

/// Draws either the models of a body, or its plain shapes.
fn choose_the_look(
    tier: Option<Res<QualityChoice>>,
    eyes: Query<&GlobalTransform, With<Camera3d>>,
    bodies: Query<(&GlobalTransform, &Children), With<Going>>,
    models: Query<Has<Shown>, With<Model>>,
    mut looks: Query<(&mut Visibility, Has<Model>), EitherLook>,
) {
    let everywhere = tier.is_none_or(|tier| tier.0 != Quality::Low);
    for (place, children) in &bodies {
        let mut mine = children.iter().filter_map(|child| models.get(child).ok()).peekable();
        // The plain shape of a cart stands in for the man too, so it waits for both.
        if mine.peek().is_none() || !mine.all(|is_there| is_there) {
            continue;
        }
        let is_drawn = children.iter().any(|child| {
            looks.get(child).is_ok_and(|(look, is_model)| is_model && *look != Visibility::Hidden)
        });
        let until = if is_drawn { NEAR_ON_LOW + STAYS_FOR } else { NEAR_ON_LOW };
        let is_near = everywhere
            || eyes.iter().any(|eye| eye.translation().distance(place.translation()) < until);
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

/// Gives its coat to each model that is new.
fn wear_coats(
    mut commands: Commands,
    mut models: ResMut<Models>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shown: Query<(Entity, &Model, &Variant), Added<Shown>>,
    children: Query<&Children>,
    painted: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    for (entity, &model, variant) in &shown {
        let coats = model.coats();
        let coat = usize::from(variant.coat) % (coats.len() + 1);
        let Some(texture) = coat.checked_sub(1).and_then(|at| coats.get(at)) else { continue };
        for part in children.iter_descendants(entity) {
            let Ok(paint) = painted.get(part) else { continue };
            // All zebus of one coat share one material.
            let made = models.coats.entry((model, coat)).or_insert_with(|| {
                let mut material = materials.get(&paint.0).cloned().unwrap_or_default();
                material.base_color_texture = Some(assets.load(*texture));
                materials.add(material)
            });
            commands.entity(part).insert(MeshMaterial3d(made.clone()));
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
        let step = going.last.map_or(0.0, |last| last.xz().distance(place.translation.xz()));
        going.way += step;
        going.speed += (step / seconds - going.speed) * blend;
        going.last = Some(place.translation);
    }
}

/// The goats have no front for the physics: they only look where they go.
fn face_ahead(
    time: Res<Time>,
    goats: Query<&LinearVelocity, With<Goat>>,
    mut models: Query<(&Model, &ChildOf, &mut Transform)>,
) {
    let blend = 1.0 - (-TURNING * time.delta_secs()).exp();
    for (model, body, mut place) in &mut models {
        if *model != Model::Goat {
            continue;
        }
        let Ok(velocity) = goats.get(body.parent()) else { continue };
        let across = Quat::from_rotation_y(-FRAC_PI_2.copysign(velocity.x)) * model.ahead();
        place.rotation = place.rotation.slerp(across, blend);
    }
}

/// Plays the movement that fits the speed. Those whom nobody sees stand still.
fn step(
    models: Res<Models>,
    bodies: Query<&Going>,
    mut shown: Query<(&Model, Option<&Variant>, &ChildOf, &InheritedVisibility, &mut Shown)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (model, variant, body, visible, mut shown) in &mut shown {
        let Some((mut player, mut transitions)) =
            shown.player.and_then(|player| players.get_mut(player).ok())
        else {
            continue;
        };
        let Ok(going) = bodies.get(body.parent()) else { continue };
        if !visible.get() {
            if !player.all_paused() {
                player.pause_all();
            }
            continue;
        }
        let Some((name, pace)) = model.movement(going.speed) else { continue };
        let Some(&movement) = models.ready.get(model).and_then(|it| it.movements.get(name)) else {
            continue;
        };
        if player.all_paused() {
            player.resume_all();
        }
        if shown.plays != Some(name) {
            let first = shown.plays.is_none();
            shown.plays = Some(name);
            let melts = if first { Duration::ZERO } else { MELTS };
            let active = transitions.play(&mut player, movement, melts);
            active.set_repeat(RepeatAnimation::Forever);
            if first {
                let number = variant.map_or(0, |variant| variant.number);
                active.seek_to(f32::from(number) * OUT_OF_STEP % 1.0);
            }
        }
        if let Some(active) = player.animation_mut(movement) {
            active.set_speed(pace);
        }
    }
}

/// Turns the wheels as far as the cart went. The cart looks towards `-x` in its file.
fn roll(
    bodies: Query<&Going>,
    shown: Query<(&ChildOf, &Shown)>,
    mut wheels: Query<&mut Transform, Without<Shown>>,
) {
    for (body, shown) in shown.iter().filter(|(_, shown)| !shown.wheels.is_empty()) {
        let Ok(going) = bodies.get(body.parent()) else { continue };
        for &wheel in &shown.wheels {
            if let Ok(mut wheel) = wheels.get_mut(wheel) {
                wheel.rotation = Quat::from_rotation_z(going.way / WHEEL_RADIUS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_goat_walks_across_the_street_and_runs_when_bumped() {
        assert_eq!(Model::Goat.movement(1.2).map(|it| it.0), Some("walk"));
        assert_eq!(Model::Goat.movement(6.0).map(|it| it.0), Some("run"));
    }

    #[test]
    fn those_who_stand_look_around_or_peck_and_the_pusher_stops_in_his_step() {
        assert_eq!(Model::Zebu.movement(0.0), Some(("idle", 1.0)));
        assert_eq!(Model::Hen.movement(0.0), Some(("peck", 1.0)));
        assert_eq!(Model::Pusher.movement(0.0), Some(("push", 0.0)));
    }

    #[test]
    fn a_movement_plays_faster_for_someone_who_goes_faster() {
        let pace = |speed| Model::Zebu.movement(speed).map_or(0.0, |it| it.1);
        assert!((pace(1.25) - 1.0).abs() < 1e-6 && pace(1.5) > pace(1.0));
    }
}
