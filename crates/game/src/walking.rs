//! Models that walk: animals, the passengers, the driver off his bike, and the man who pushes a handcart. Their feet and their wheels follow
//! the way they really go. `assets/models/SOURCES.txt` says where the models come from.
//!
//! Until a model is loaded, when it is missing, and far away on the lowest tier, a plain shape stands
//! in for it.

use std::{
    f32::consts::FRAC_PI_2,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use avian3d::prelude::LinearVelocity;
use benskin_sim::{chase::Beast, checkpoint::Officer, quality::Level};
use bevy::{
    animation::RepeatAnimation,
    asset::AssetLoadFailedEvent,
    gltf::Gltf,
    platform::collections::{HashMap, HashSet},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::{
    chase, chase_view,
    client::Passenger,
    crossing, crossing_view,
    hazard::{GOAT_SIZE, Goat, stay_on_the_ground},
    mirror::Eye,
    pedestrians::{Pedestrian, hand_over},
    quality::QualityChoice,
    rider_models::RiderKind,
    runaway, way_home,
};

/// How large a zebu is, as a share of its file. The file is 1.18 m high at the shoulder, and the
/// zebus of Cameroon are 1.3 to 1.5 m.
pub(crate) const ZEBU: f32 = 1.15;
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
/// On the light levels, a model is only drawn nearer than this, in metres. Farther away its plain
/// shape does, for the triangles of a whole herd are too many for a slow phone.
const NEAR_WHEN_LIGHT: f32 = 40.0;
/// A model stays until it is this much farther, so it does not flicker, in metres.
const STAYS_FOR: f32 = 5.0;
/// A passenger calls a moto-taxi.
const WAVE: &str = "wave";
/// A passenger sits behind the driver. The time of this clip is how far the brakes throw them.
pub(crate) const RIDE: &str = "ride";
/// A passenger who ran bends down and breathes. Then they stay so.
pub(crate) const CATCH_BREATH: &str = "catch_breath";
/// An animal has its muzzle in the water.
pub(crate) const DRINK: &str = "drink";
/// The pig rolls in the mud. The clip starts and ends on its feet.
pub(crate) const WALLOW: &str = "wallow";
/// How long a head takes to go down to the water, or up again.
const HEAD_GOES_DOWN: Duration = Duration::from_millis(800);
/// An officer stands, or sits, and holds a hand up for some seconds.
pub(crate) const STOP_ORDER: &str = "stop_order";
pub(crate) const SIT_ORDER: &str = "sit_order";
/// Someone else holds the handlebar of a moto-taxi. The time of this clip is how far it turns.
pub(crate) const STEER: &str = "steer";
/// A goat lies on a lap.
pub(crate) const CARRIED: &str = "carried";
/// The driver counts the money and hands it over.
pub(crate) const PAY: &str = "pay";
/// The driver goes down on one knee.
pub(crate) const KNEEL: &str = "repair_kneel";
/// The driver mends the bike, on one knee.
pub(crate) const MEND: &str = "repair";
/// These end, and then stay as they are.
const ONCE: [&str; 5] = [CATCH_BREATH, STOP_ORDER, SIT_ORDER, PAY, KNEEL];
/// How much later in their steps each one is than the one before, in seconds.
const OUT_OF_STEP: f32 = 0.37;

/// A model that moves.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    /// A humped cow with long horns.
    Zebu,
    /// A goat.
    Goat,
    /// A stray dog.
    Dog,
    /// A black pig.
    Pig,
    /// A hen. Her chicks are the same model, smaller.
    Hen,
    /// The cart alone, with its load. Its wheels turn.
    Handcart,
    /// The man who pushes the cart.
    Pusher,
    /// The driver, off his bike.
    Driver,
    /// Someone who waits at the side of the street, rides or runs away.
    Passenger(Passenger),
    /// Someone who crosses the street.
    Pedestrian(Pedestrian),
    /// Someone in uniform at a police check.
    Officer(Officer),
    /// The accomplice of a thief in uniform, who looks like anyone.
    Accomplice,
    /// The same man with his face covered.
    Bandit,
    /// The service car of an honest officer.
    PoliceCar,
    /// Someone else on a moto-taxi.
    Rider(RiderKind),
    /// The football of the children.
    Football,
    /// The old tyre that a boy rolls in front of him.
    Tyre,
}

/// A movement, by its name in the file, and the speed at which its feet do not slide, in metres per
/// second.
pub(crate) type Movement = (&'static str, f32);

impl Model {
    /// Every model.
    pub fn all() -> impl Iterator<Item = Self> {
        let others = [
            Self::Zebu,
            Self::Goat,
            Self::Dog,
            Self::Pig,
            Self::Hen,
            Self::Handcart,
            Self::Pusher,
            Self::Officer(Officer::Honest),
            Self::Officer(Officer::Corrupt),
            Self::Officer(Officer::Impostor),
            Self::Accomplice,
            Self::Bandit,
            Self::PoliceCar,
            Self::Driver,
            Self::Football,
            Self::Tyre,
        ];
        others
            .into_iter()
            .chain(Passenger::ALL.map(Self::Passenger))
            .chain(Pedestrian::ALL.map(Self::Pedestrian))
            .chain(RiderKind::ALL.map(Self::Rider))
    }

    /// The name of its file.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Zebu => "zebu",
            Self::Goat => "goat",
            Self::Dog => "crossing-dog",
            Self::Pig => "crossing-pig",
            Self::Hen => "hen",
            Self::Handcart => "handcart",
            Self::Pusher => "handcart-pusher",
            Self::Driver => "driver",
            Self::Passenger(who) => match who {
                Passenger::LateStudent => "passenger-late-student",
                Passenger::MarketTrader => "passenger-market-trader",
                Passenger::Grandfather => "passenger-grandfather",
                Passenger::Businesswoman => "passenger-businesswoman",
                Passenger::Groom => "passenger-groom",
                Passenger::GoatOwner => "passenger-goat-owner",
            },
            Self::Pedestrian(who) => who.name(),
            Self::Officer(who) => match who {
                Officer::Honest => "uniform-honest",
                Officer::Corrupt => "uniform-corrupt",
                Officer::Impostor => "uniform-impostor",
            },
            Self::Accomplice => "bandit-cap-disguised",
            Self::Bandit => "bandit-cap-revealed",
            Self::PoliceCar => "prop-police-car",
            Self::Rider(who) => who.name(),
            Self::Football => "prop-football",
            Self::Tyre => "prop-hoop-tyre",
        }
    }

    /// Whether it has a light copy, with fewer triangles. The cart and the small things have
    /// none.
    fn has_a_light_copy(self) -> bool {
        !matches!(self, Self::Handcart | Self::Driver | Self::Football | Self::Tyre)
    }

    /// Its file on this level, among the assets of the game. The light levels show the light copies.
    #[must_use]
    pub fn file_on(self, level: Option<Level>) -> String {
        let is_light = level.is_some_and(Level::is_light) && self.has_a_light_copy();
        format!("models/{}{}.glb", self.name(), if is_light { "-light" } else { "" })
    }

    /// The textures of its other coats. Coat 0 is the one in the file.
    fn coats(self) -> &'static [&'static str] {
        match self {
            Self::Zebu => &["models/zebu-brown-small.png", "models/zebu-black-small.png"],
            // Its light copy has no texture of its own.
            Self::PoliceCar => &["models/prop-police-car.glb#Texture0"],
            Self::Officer(who) => match who {
                Officer::Honest => &[
                    "models/uniform-honest-gendarme-small.png",
                    "models/uniform-honest-intervention-small.png",
                    "models/uniform-honest-municipal-small.png",
                ],
                Officer::Corrupt => &[
                    "models/uniform-corrupt-gendarme-small.png",
                    "models/uniform-corrupt-intervention-small.png",
                    "models/uniform-corrupt-municipal-small.png",
                ],
                Officer::Impostor => &[
                    "models/uniform-impostor-gendarme-small.png",
                    "models/uniform-impostor-intervention-small.png",
                    "models/uniform-impostor-municipal-small.png",
                ],
            },
            _ => &[],
        }
    }

    /// What it does while it stands. Without one, it stops in the middle of a step.
    fn standing(self) -> Option<&'static str> {
        match self {
            Self::Zebu | Self::Goat | Self::Dog | Self::Pig => Some("idle"),
            Self::Hen => Some("peck"),
            Self::Driver => Some("wait"),
            Self::Passenger(_) => Some(WAVE),
            Self::Pedestrian(who) => Some(who.standing()),
            Self::Officer(Officer::Corrupt) => Some("sit"),
            Self::Officer(_) | Self::Accomplice | Self::Bandit => Some("stand"),
            Self::Handcart | Self::Pusher | Self::PoliceCar | Self::Football | Self::Tyre => None,
            Self::Rider(_) => Some("stand"),
        }
    }

    pub(crate) fn walking(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("walk", 1.25 * ZEBU)),
            Self::Goat => Some(("walk", 0.5)),
            Self::Dog => Some(("walk", 0.32)),
            Self::Pig => Some(("walk", 0.37)),
            Self::Hen => Some(("walk", 0.2)),
            Self::Pusher => Some(("push", 1.42)),
            Self::Driver => Some(("walk", 1.44)),
            Self::Passenger(who) => Some(("walk", steps(who).0)),
            Self::Pedestrian(who) => Some(who.walking()),
            Self::Rider(_)
            | Self::Handcart
            | Self::Officer(_)
            | Self::Accomplice
            | Self::Bandit
            | Self::PoliceCar
            | Self::Football
            | Self::Tyre => None,
        }
    }

    fn running(self) -> Option<Movement> {
        match self {
            Self::Zebu => Some(("run", 6.8 * ZEBU)),
            Self::Goat => Some(("run", 2.8)),
            Self::Dog => Some(("run", 3.3)),
            Self::Pig => Some(("run", 2.7)),
            Self::Hen => Some(("run", 0.89)),
            Self::Driver => Some(("run", 5.09)),
            Self::Passenger(who) => Some(("run", steps(who).1)),
            Self::Pedestrian(who) => who.running(),
            Self::Rider(_)
            | Self::Handcart
            | Self::Pusher
            | Self::Officer(_)
            | Self::Accomplice
            | Self::Bandit
            | Self::PoliceCar
            | Self::Football
            | Self::Tyre => None,
        }
    }

    /// What only some of them do: see [`Standing`], [`Keeps`] and `passenger_view`.
    fn others(self) -> &'static [&'static str] {
        match self {
            Self::Passenger(_) => &[RIDE, CATCH_BREATH],
            Self::Zebu | Self::Dog => &[DRINK],
            Self::Goat => &[DRINK, CARRIED],
            Self::Pig => &[DRINK, WALLOW],
            Self::Officer(Officer::Corrupt) => &[SIT_ORDER],
            Self::Officer(_) => &[STOP_ORDER],
            Self::Rider(_) => &[STEER],
            Self::Driver => &[PAY, KNEEL, MEND],
            _ => &[],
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
    /// the people look towards `z`, and those of the cart, the car, the ball and the tyre towards `-x`, as the bike.
    #[must_use]
    pub fn ahead(self) -> Quat {
        match self {
            Self::Handcart | Self::PoliceCar | Self::Football | Self::Tyre => {
                Quat::from_rotation_y(-FRAC_PI_2)
            }
            _ => Quat::from_rotation_y(std::f32::consts::PI),
        }
    }
}

/// How fast a passenger walks and runs without sliding, in metres per second. The strides are the
/// same, and the legs are not.
fn steps(who: Passenger) -> (f32, f32) {
    match who {
        Passenger::LateStudent => (1.44, 5.02),
        Passenger::MarketTrader => (1.42, 5.02),
        Passenger::Grandfather => (1.23, 4.27),
        Passenger::Businesswoman => (1.29, 4.55),
        Passenger::Groom => (1.51, 5.29),
        Passenger::GoatOwner => (1.37, 4.85),
    }
}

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

/// How someone really goes. It sits on the body, and its models are its children.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Going {
    /// In metres per second.
    speed: f32,
    /// In metres, since the start.
    pub(crate) way: f32,
    last: Option<Vec3>,
    /// Where they went last, seen from above.
    towards: Vec2,
}

impl Going {
    /// Turns something that looks towards `-z` to where this body goes.
    pub(crate) fn heading(&self) -> Option<Quat> {
        (self.towards != Vec2::ZERO).then(|| looking(self.towards))
    }
}

/// Turns something that looks towards `-z` to this direction, seen from above.
pub(crate) fn looking(towards: Vec2) -> Quat {
    Quat::from_rotation_y((-towards.x).atan2(-towards.y))
}

/// A model that rolls as a whole, as far as its body goes. In its file it stands on the ground.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Rolls {
    /// Its middle, from the middle of the body, in metres.
    pub(crate) middle: Vec3,
    /// In metres.
    pub(crate) radius: f32,
}

/// The plain shape that stands in for the models of its parent.
#[derive(Component)]
pub struct StandIn;

/// A model that is there, with what moves in it.
#[derive(Component, Default)]
pub struct Shown {
    pub(crate) player: Option<Entity>,
    wheels: Vec<Entity>,
    plays: Option<&'static str>,
}

/// A loaded file, with its movements.
struct Ready {
    file: AssetId<Gltf>,
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    movements: HashMap<&'static str, AnimationNodeIndex>,
}

/// The files, and what is made of them once.
#[derive(Resource, Default)]
pub(crate) struct Models {
    files: HashMap<Model, Handle<Gltf>>,
    /// Asked for, and not loading yet.
    wanted: Mutex<HashSet<Model>>,
    ready: HashMap<Model, Ready>,
    coats: HashMap<(Model, usize), Handle<StandardMaterial>>,
}

impl Models {
    /// Whether the file of this model is loaded. The first ask starts to load it: a browser must not
    /// download, or keep in memory, someone whom the player never meets.
    pub(crate) fn ask_for(&self, model: Model) -> bool {
        let is_ready = self.ready.contains_key(&model);
        if !is_ready && !self.files.contains_key(&model) {
            self.wanted.lock().unwrap_or_else(PoisonError::into_inner).insert(model);
        }
        is_ready
    }

    /// The place of a movement in the graph of a model.
    pub(crate) fn movement(&self, model: Model, name: &str) -> Option<AnimationNodeIndex> {
        self.ready.get(&model)?.movements.get(name).copied()
    }
}

/// Shows every [`Model`], and the goats.
pub struct WalkingPlugin;

impl Plugin for WalkingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Models>()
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
                    .after(way_home::go_home),
            )
            .add_systems(
                Update,
                (
                    tell_what_is_missing,
                    prepare,
                    show_goats,
                    show,
                    choose_the_look,
                    wear_coats,
                    hand_over,
                    face_ahead,
                    step,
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
    mut models: ResMut<Models>,
    new: Query<&Model, Added<Model>>,
) {
    let level = tier.map(|tier| tier.level());
    let models = &mut *models;
    let mut wanted =
        std::mem::take(models.wanted.get_mut().unwrap_or_else(PoisonError::into_inner));
    wanted.extend(&new);
    for model in wanted {
        models.files.entry(model).or_insert_with(|| assets.load(model.file_on(level)));
    }
}

/// Loads the files of the new tier. A model keeps the file of the last tier until its own is there.
fn load_again(assets: Res<AssetServer>, tier: Res<QualityChoice>, mut models: ResMut<Models>) {
    for (model, file) in &mut models.files {
        *file = assets.load(model.file_on(Some(tier.level())));
    }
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

/// Gives each model its scene, and another one when the tier changes its file.
///
/// What hangs on a part of the old scene goes first: [`hand_over`] brings it back. Bevy only looks for
/// the parent of a new scene before it takes the old scenes away, so the scene of a thing on a hand
/// that goes in the same frame would stop the game.
fn show(
    mut commands: Commands,
    models: Res<Models>,
    all: Query<(Entity, &Model, Option<&WorldAssetRoot>)>,
    children: Query<&Children>,
    scenes: Query<(), With<WorldAssetRoot>>,
) {
    for (entity, model, scene) in &all {
        let Some(ready) = models.ready.get(model) else { continue };
        if scene.is_some_and(|scene| scene.0 == ready.scene) {
            continue;
        }
        for held in children.iter_descendants(entity).filter(|&it| scenes.contains(it)) {
            commands.entity(held).try_despawn();
        }
        let mut shown = commands.entity(entity);
        shown.remove::<Shown>().insert(WorldAssetRoot(ready.scene.clone()));
        if scene.is_none() {
            shown.observe(bring_to_life);
        }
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
    eyes: Query<&GlobalTransform, Eye>,
    bodies: Query<(&GlobalTransform, &Children, Option<&DrawnNear>), With<Going>>,
    models: Query<Has<Shown>, With<Model>>,
    mut looks: Query<(&mut Visibility, Has<Model>), EitherLook>,
) {
    let everywhere = tier.is_none_or(|tier| !tier.level().is_light());
    for (place, children, near) in &bodies {
        let mut mine = children.iter().filter_map(|child| models.get(child).ok()).peekable();
        // The plain shape of a cart stands in for the man too, so it waits for both.
        if mine.peek().is_none() || !mine.all(|is_there| is_there) {
            continue;
        }
        let is_drawn = children.iter().any(|child| {
            looks.get(child).is_ok_and(|(look, is_model)| is_model && *look != Visibility::Hidden)
        });
        let near = near.map_or(NEAR_WHEN_LIGHT, |near| near.0);
        let until = if is_drawn { near + STAYS_FOR } else { near };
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
                material.base_color = Color::WHITE;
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

/// The goats have no front for the physics: they only look where they go.
fn face_ahead(
    time: Res<Time>,
    goats: Query<&LinearVelocity, With<Goat>>,
    mut models: Query<(Option<&Model>, &ChildOf, &mut Transform), EitherLook>,
) {
    let blend = 1.0 - (-TURNING * time.delta_secs()).exp();
    for (model, body, mut place) in &mut models {
        let Ok(velocity) = goats.get(body.parent()) else { continue };
        // The plain shape already looks ahead.
        let ahead = model.map_or(Quat::IDENTITY, |model| model.ahead());
        let across = Quat::from_rotation_y(-FRAC_PI_2.copysign(velocity.x)) * ahead;
        place.rotation = place.rotation.slerp(across, blend);
    }
}

type WhoSteps = (
    &'static Model,
    Option<&'static Variant>,
    Option<&'static Standing>,
    Option<&'static Keeps>,
    &'static ChildOf,
    &'static InheritedVisibility,
    &'static mut Shown,
);

/// Plays the movement that fits the speed. Those whom nobody sees stand still.
fn step(
    models: Res<Models>,
    bodies: Query<&Going>,
    mut shown: Query<WhoSteps>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (model, variant, standing, keeps, body, visible, mut shown) in &mut shown {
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
        let stands = standing.filter(|_| going.speed < STANDS).map(|it| (it.0, 1.0));
        let kept = keeps.map(|it| (it.clip, if it.at.is_some() { 0.0 } else { 1.0 }));
        let Some((name, pace)) = kept.or(stands).or_else(|| model.movement(going.speed)) else {
            continue;
        };
        let Some(&movement) = models.ready.get(model).and_then(|it| it.movements.get(name)) else {
            continue;
        };
        if player.all_paused() {
            player.resume_all();
        }
        if shown.plays != Some(name) {
            let first = shown.plays.is_none();
            let drinks = name == DRINK || shown.plays == Some(DRINK);
            shown.plays = Some(name);
            let melts = match (first, drinks) {
                (true, _) => Duration::ZERO,
                (_, true) => HEAD_GOES_DOWN,
                _ => MELTS,
            };
            let active = transitions.play(&mut player, movement, melts);
            active.set_repeat(if ONCE.contains(&name) {
                RepeatAnimation::Never
            } else {
                RepeatAnimation::Forever
            });
            if first && name != WALLOW {
                let number = variant.map_or(0, |variant| variant.number);
                active.seek_to(f32::from(number) * OUT_OF_STEP % 1.0);
            }
        }
        if let Some(active) = player.animation_mut(movement) {
            active.set_speed(pace);
            if let Some(at) = keeps.and_then(|it| it.at) {
                active.seek_to(at);
            }
        }
    }
}

/// Turns the wheels as far as the cart went. The cart looks towards `-x` in its file.
fn turn_wheels(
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

/// The football and the tyre roll on the ground, as far as the one behind them goes.
fn roll(
    bodies: Query<&Going>,
    mut rolling: Query<(&Model, &Rolls, &ChildOf, &mut Transform), Without<Going>>,
) {
    for (model, rolls, body, mut place) in &mut rolling {
        let Ok(going) = bodies.get(body.parent()) else { continue };
        let turn = model.ahead() * Quat::from_rotation_z(going.way / rolls.radius);
        let lowest = turn * Vec3::NEG_Y * rolls.radius;
        place.set_if_neq(Transform::from_translation(rolls.middle + lowest).with_rotation(turn));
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
        assert!((pace(1.25 * ZEBU) - 1.0).abs() < 1e-6 && pace(1.5) > pace(1.0));
    }
}
