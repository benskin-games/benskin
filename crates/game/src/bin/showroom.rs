//! `just showroom`: puts every model of the game on the same stage, one by one, and takes the same
//! pictures of each: at noon, at dusk, at night, and at night under a lamp. A new model comes in by
//! itself, for the list is that of the game.
//!
//! `--only bike,Shop` keeps the models with one of these words in their name. `--tier low` picks a
//! quality tier, `--platform browser` the platform that draws it, `--hours 12,18` the hours, and
//! `--out` the folder. `--relief off` and `--round on` ask for more or less detail than the level
//! gives.

use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

use avian3d::prelude::RigidBody;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Fitted},
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    cabin::CabinPlugin,
    driver_view::{Astride, DriverViewPlugin},
    finish::ModelDetail,
    foot_down::FootDownViewPlugin,
    passenger_view::PassengerViewPlugin,
    ports::TextStore,
    quality::QualityPlugin,
    textures::ModelTexturesPlugin,
    town_detail::Better,
    town_look::Look,
    town_view::{Dressed, TownViewPlugin},
    view::ViewPlugin,
    walking::{Going, Model, WalkingPlugin},
    weather::Day,
};
use benskin_sim::{
    bike_kind::BikeKind,
    quality::{Platform, Quality},
    shop::Kit,
    weather::{Sky, Weather},
};
use bevy::{
    asset::AssetMetaCheck,
    audio::AudioPlugin,
    camera::visibility::NoFrustumCulling,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
    transform::TransformSystems,
};

/// Far from every street, in metres.
const STAGE: Vec3 = Vec3::new(6_000.0, 0.0, 6_000.0);
/// Dry ground, as in the streets.
const DUST: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);
/// Side of the ground of the stage, in metres.
const GROUND: f32 = 400.0;
/// Frames before the first picture, in which the files load, and before the next ones.
const FIRST_WAIT: u32 = 40;
const NEXT_WAIT: u32 = 40;
/// The graphics chip needs some time before its first picture, however fast the frames are.
const WARM_UP: Duration = Duration::from_secs(6);

/// What stands on the stage.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Thing {
    /// A bike of the player, with everybody on it.
    Bike(BikeKind),
    /// The driver on the bike, as close as the game's own camera shows him.
    Driver,
    Town(Look),
    Moves(Model),
}

impl Thing {
    fn all() -> impl Iterator<Item = Self> {
        BikeKind::ALL
            .map(Self::Bike)
            .into_iter()
            .chain([Self::Driver])
            .chain(Look::all().map(Self::Town))
            .chain(Model::all().map(Self::Moves))
    }

    /// A name for its files, such as `Building-Shop-0`.
    fn name(self) -> String {
        let name = match self {
            Self::Bike(BikeKind::Taxi) => "Bike".into(),
            Self::Bike(BikeKind::Trail) => "TrailBike".into(),
            Self::Bike(BikeKind::Scooter) => "Scooter".into(),
            Self::Bike(BikeKind::Giant) => "GiantBike".into(),
            Self::Bike(BikeKind::Keke) => "Keke".into(),
            Self::Bike(BikeKind::Cargo) => "CargoTricycle".into(),
            Self::Driver => "Driver".into(),
            Self::Town(look) => format!("{look:?}"),
            Self::Moves(model) => format!("{model:?}"),
        };
        name.replace([' ', ')'], "").replace(['(', ','], "-")
    }

    /// Its size: width, height and depth, in metres.
    fn size(self) -> Vec3 {
        match self {
            Self::Bike(BikeKind::Keke) => Vec3::new(1.3, 1.8, 2.8),
            Self::Bike(BikeKind::Cargo) => Vec3::new(1.4, 1.5, 3.4),
            Self::Bike(_) => Vec3::new(0.9, 1.9, 2.1),
            // His back, from the seat up.
            Self::Driver => Vec3::new(0.8, 1.2, 0.6),
            // That is only the trunk of a tree, without its crown.
            Self::Town(look) if look.is_plant() => look.stands_on() + Vec3::new(3.0, 2.5, 3.0),
            Self::Town(look) => look.stands_on(),
            Self::Moves(Model::Zebu) => Vec3::new(1.0, 1.7, 2.4),
            Self::Moves(Model::Handcart) => Vec3::new(1.2, 1.5, 2.6),
            Self::Moves(Model::Goat) => Vec3::new(0.5, 0.9, 1.2),
            Self::Moves(Model::Hen | Model::Football | Model::Tyre) => Vec3::splat(0.5),
            Self::Moves(_) => Vec3::new(0.7, 1.75, 0.7),
        }
    }
}

struct Shot {
    thing: Thing,
    hour: f32,
    /// Whether a lamp hangs over it.
    lamp: bool,
}

#[derive(Resource)]
struct Plan {
    shots: VecDeque<Shot>,
    tier: Quality,
    out: PathBuf,
    wait: u32,
    started: Instant,
    on_stage: Option<Thing>,
}

#[derive(Component)]
struct OnStage;

#[derive(Component)]
struct Bulb;

fn main() -> AppExit {
    match showroom() {
        Ok(exit) => exit,
        Err(error) => {
            eprintln!("{error}");
            AppExit::error()
        }
    }
}

fn showroom() -> Result<AppExit, Box<dyn std::error::Error>> {
    let mut only = Vec::new();
    let mut hours = vec![12.0, 18.0, 21.0];
    let (mut tier, mut out) = (Quality::High, PathBuf::from("target/showroom"));
    let mut platform = Platform::of_this_build();
    let mut detail = ModelDetail::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
        let words = || value.split(',').map(str::trim);
        match arg.as_str() {
            "--only" => only = words().map(str::to_lowercase).collect(),
            "--hours" => hours = words().map(str::parse).collect::<Result<_, _>>()?,
            "--tier" => tier = Quality::from_name(&value).ok_or("a tier is low, medium or high")?,
            "--platform" => {
                platform = Platform::from_name(&value)
                    .ok_or("browser, phone, built-in-chip or computer")?;
            }
            "--relief" => detail.relief = Some(value == "on"),
            "--round" => detail.round = Some(value == "on"),
            "--out" => out = value.into(),
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    std::fs::create_dir_all(&out)?;
    let is_asked = |thing: &Thing| {
        let name = thing.name().to_lowercase();
        only.is_empty() || only.iter().any(|word| name.contains(word))
    };
    let mut shots = VecDeque::new();
    for thing in Thing::all().filter(is_asked) {
        shots.extend(hours.iter().map(|&hour| Shot { thing, hour, lamp: false }));
        if let Some(&hour) = hours.last().filter(|hour| **hour >= 19.0) {
            shots.push_back(Shot { thing, hour, lamp: true });
        }
    }
    if shots.is_empty() {
        return Err("no model has such a name".into());
    }
    let store = MemoryStore::default();
    store.save(tier.name())?;
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Benskin showroom".into(),
                    resolution: (960, 720).into(),
                    resizable: false,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() })
            // It makes no sound, and the engine would wait for the loudspeaker.
            .disable::<AudioPlugin>(),
    )
    .add_plugins((
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        BikeMotionPlugin,
        ModelTexturesPlugin,
        (DriverViewPlugin, FootDownViewPlugin),
        (PassengerViewPlugin, CabinPlugin),
        TownViewPlugin,
        WalkingPlugin,
        QualityPlugin::new(store).on(platform),
    ))
    .insert_resource(detail)
    // The same steps on every computer, so that two runs show the same.
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
    .insert_resource(Plan {
        shots,
        tier,
        out,
        wait: FIRST_WAIT,
        started: Instant::now(),
        on_stage: None,
    })
    .add_systems(PostStartup, build_the_stage)
    .add_systems(PreUpdate, set_the_scene)
    .add_systems(PostUpdate, look_at_the_stage.before(TransformSystems::Propagate))
    .add_systems(Last, take_pictures);
    Ok(benskin::adapters::run(&mut app))
}

fn build_the_stage(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dust = StandardMaterial { base_color: DUST, reflectance: 0.0, ..default() };
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(GROUND, GROUND))),
        MeshMaterial3d(materials.add(dust)),
        NoFrustumCulling,
        Transform::from_translation(STAGE),
    ));
    commands.spawn((
        Bulb,
        PointLight { color: Color::srgb_u8(0xff, 0xc8, 0x70), range: 25.0, ..default() },
        Visibility::Hidden,
        Transform::default(),
    ));
}

/// From the stage to the camera.
fn arm(thing: Thing) -> Vec3 {
    if thing == Thing::Driver {
        return Vec3::new(-0.75, 0.35, -2.0);
    }
    let size = thing.size();
    let away = 1.55 * size.length().max(0.8);
    Vec3::new(0.62, 0.34, 1.0).normalize() * away
}

type OnlyABike = (With<Bike>, Without<Bulb>);

fn set_the_scene(
    mut commands: Commands,
    mut plan: ResMut<Plan>,
    mut day: ResMut<Day>,
    mut bikes: Query<(Entity, &mut Transform, &RigidBody, &mut Fitted), OnlyABike>,
    bulb: Single<(&mut Transform, &mut PointLight, &mut Visibility), With<Bulb>>,
    on_stage: Query<Entity, With<OnStage>>,
) {
    let Some(shot) = plan.shots.front() else { return };
    let (thing, lamp) = (shot.thing, shot.lamp);
    *day = Day::under(Sky::always(Weather::Dry)).at_hour(shot.hour);
    for (bike, mut place, body, mut fitted) in &mut bikes {
        if !body.is_static() {
            commands.entity(bike).insert(RigidBody::Static);
        }
        let kind = if let Thing::Bike(kind) = thing { kind } else { BikeKind::default() };
        fitted.set_if_neq(Fitted(Kit::default().on(kind)));
        let aside = match thing {
            Thing::Bike(_) | Thing::Driver => Vec3::ZERO,
            _ => Vec3::NEG_Z * 1_000.0,
        };
        let up = Vec3::Y * benskin::bike::SIZE.y / 2.0;
        *place = Transform::from_translation(STAGE + aside + up).looking_to(Vec3::Z, Vec3::Y);
    }
    let size = thing.size();
    let (mut place, mut light, mut shown) = bulb.into_inner();
    let up = size.y.clamp(2.2, 5.0);
    place.translation = STAGE + Vec3::new(size.x * 0.3, up, size.z / 2.0 + 0.4 * up);
    light.intensity = 60_000.0 * up * up;
    *shown = if lamp { Visibility::Inherited } else { Visibility::Hidden };
    if plan.on_stage == Some(thing) {
        return;
    }
    plan.wait = if plan.on_stage.is_none() { FIRST_WAIT } else { NEXT_WAIT };
    plan.on_stage = Some(thing);
    for old in &on_stage {
        commands.entity(old).despawn();
    }
    let place = Transform::from_translation(STAGE);
    match thing {
        Thing::Bike(_) | Thing::Driver => {}
        Thing::Town(look) => {
            let place = place.with_translation(STAGE - look.middle_of_its_box());
            commands.spawn((OnStage, look, place, Visibility::default()));
        }
        Thing::Moves(model) => {
            // It looks towards the camera.
            let turned = Quat::from_rotation_y(std::f32::consts::PI);
            let place = place.with_rotation(turned);
            commands
                .spawn((OnStage, Going::default(), place, Visibility::default()))
                .with_child((model, Transform::from_rotation(model.ahead())));
        }
    }
}

fn look_at_the_stage(
    plan: Res<Plan>,
    mut cameras: Query<(&mut Transform, &Camera), With<Camera3d>>,
) {
    let Some(shot) = plan.shots.front() else { return };
    // The camera under the water draws first, with a negative order, and follows this one.
    for (mut place, _) in cameras.iter_mut().filter(|(_, camera)| camera.order >= 0) {
        let up = if shot.thing == Thing::Driver { 1.25 } else { shot.thing.size().y * 0.47 };
        let middle = STAGE + Vec3::Y * up;
        *place = Transform::from_translation(middle + arm(shot.thing)).looking_at(middle, Vec3::Y);
    }
}

fn take_pictures(
    mut commands: Commands,
    mut plan: ResMut<Plan>,
    pictures: Query<(), With<Screenshot>>,
    dressed: Query<(), With<Dressed>>,
    riders: Query<(), With<Astride>>,
    better: Option<Res<Better>>,
    mut exit: MessageWriter<AppExit>,
) {
    if !pictures.is_empty() {
        return;
    }
    // The town makes its looks on another thread, however long that takes.
    let is_early = plan.started.elapsed() < WARM_UP || riders.is_empty();
    if dressed.is_empty() || is_early || !better.is_some_and(|it| it.is_done()) {
        return;
    }
    if plan.wait > 0 {
        plan.wait -= 1;
        return;
    }
    let Some(shot) = plan.shots.pop_front() else {
        exit.write(AppExit::Success);
        return;
    };
    let lamp = if shot.lamp { "-lamp" } else { "" };
    let name = format!("{}_{}_{}{lamp}.png", shot.thing.name(), plan.tier.name(), shot.hour);
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(plan.out.join(name)));
    plan.wait = 3;
}
