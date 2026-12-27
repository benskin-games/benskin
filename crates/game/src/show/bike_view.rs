//! What the player sees of the bike: its model, the boxes that stand in for it, and its driver.
//!
//! The model has one entity for each part, with a `Name`: `bike_motion` turns `wheel_front`,
//! `wheel_rear`, `handlebar` and others. `docs/reference/recipes.md` of `benskin-assets` lists
//! them. The boxes have parts with the same names and the same axes.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{bike_kind::BikeKind, quality::Level};
use bevy::{prelude::*, world_serialization::WorldInstanceReady};

use crate::{
    bike::{self, Bike, Fitted},
    bike_motion::Frame,
    driver_view::Astride,
    quality::{self, QualityChoice},
    view::{CHARCOAL, CREAM, DRIVER_SIZE, RIPE_PLANTAIN, body_mesh, painted},
};

/// Middle of the two axles along the model, which looks towards `-x`, in metres.
pub(crate) const BETWEEN_THE_AXLES: f32 = -0.059;

/// Where the driver sits: above the ground, and behind the middle of the bike, in metres.
const DRIVER_SEAT: Vec3 = Vec3::new(0.0, 0.79, 0.35);
/// Where the driver sits on the boxes.
const BOX_SEAT: Vec3 = Vec3::new(0.0, bike::SIZE.y, 0.0);

/// Radius and width of a wheel of the boxes, in metres.
const BOX_WHEEL: Vec2 = Vec2::new(bike::SIZE.x / 2.0, bike::SIZE.x * 0.6);
/// Height of the handlebar of the boxes, in metres.
const BOX_HANDLEBAR: f32 = bike::SIZE.y + 0.05;

/// Holds everything drawn of the bike, but nobody who sits on it. Its origin is on the ground,
/// under the middle of the bike, so that turning it around `z` leans the bike.
#[derive(Component)]
pub struct BikeLook;

/// Holds the model of the bike.
#[derive(Component)]
pub struct BikeModel;

/// The file that a [`BikeModel`] shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BikeFile {
    /// Which bike it is.
    pub kind: BikeKind,
    /// Whether it has the same parts with fewer triangles.
    pub is_light: bool,
}

impl BikeFile {
    /// The bike is always close to the camera, so only the slowest devices get the light one.
    fn of(kind: BikeKind, level: Level) -> Self {
        Self { kind, is_light: level <= Level::Light }
    }

    /// Where it is among the assets.
    pub(crate) fn path(self) -> &'static str {
        match (self.kind, self.is_light) {
            (BikeKind::Taxi, false) => "models/player-bike.glb",
            (BikeKind::Taxi, true) => "models/player-bike-light.glb",
            (BikeKind::Trail, false) => "models/player-trail.glb",
            (BikeKind::Trail, true) => "models/player-trail-light.glb",
            (BikeKind::Scooter, false) => "models/player-scooter.glb",
            (BikeKind::Scooter, true) => "models/player-scooter-light.glb",
            (BikeKind::Giant, false) => "models/player-giant.glb",
            (BikeKind::Giant, true) => "models/player-giant-light.glb",
            (BikeKind::Keke, false) => "models/player-keke.glb",
            (BikeKind::Keke, true) => "models/player-keke-light.glb",
            (BikeKind::Cargo, false) => "models/player-cargo.glb",
            (BikeKind::Cargo, true) => "models/player-cargo-light.glb",
        }
    }
}

/// Holds the boxes that show until the model is loaded, and when it is missing.
#[derive(Component)]
pub struct BikeBoxes;

/// The named parts of the bike are all below this entity.
#[derive(Component)]
pub(crate) struct HasParts;

/// The driver of the player's bike: a box, until `driver_view` shows his model.
#[derive(Component)]
pub struct Driver;

/// Someone who sits on the bike.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Seated {
    /// Where they sit: above the ground, and behind the middle of the bike, in metres.
    pub(crate) seat: Vec3,
    /// How tall they are, in metres.
    pub(crate) height: f32,
}

impl Seated {
    /// Where the middle of this person is while the bike stands still, seen from the bike.
    fn at_rest(self) -> Transform {
        Transform::from_translation(self.seat + Vec3::Y * (self.height - bike::SIZE.y) / 2.0)
    }
}

fn driver_on(seat: Vec3) -> (Seated, Transform) {
    let seated = Seated { seat, height: DRIVER_SIZE.y };
    (seated, seated.at_rest())
}

/// Shows the bike and its driver.
pub struct BikeViewPlugin;

impl Plugin for BikeViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (show, change_the_model.run_if(another_model_may_be_wanted)));
    }
}

fn show(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    choice: Option<Res<QualityChoice>>,
    bikes: Query<(Entity, &Fitted), Added<Bike>>,
) {
    let level = quality::now(choice);
    // The model and the boxes look towards `-x`, and the bike towards `-z`.
    let turned = Quat::from_rotation_y(-FRAC_PI_2);
    for (bike, fitted) in &bikes {
        let file = BikeFile::of(fitted.0.rides(), level);
        let paint = MeshMaterial3d(materials.add(Color::WHITE));
        let mut part = |name: &'static str, mesh: Mesh, place: Vec3| {
            let look = (Mesh3d(meshes.add(mesh)), paint.clone());
            (Name::new(name), look, Transform::from_translation(place))
        };
        let axle = Vec3::new(bike::WHEELBASE / 2.0, BOX_WHEEL.x, 0.0);
        let fork = Vec3::new(-axle.x, BOX_HANDLEBAR, 0.0);
        let frame = body_mesh(RIPE_PLANTAIN).rotated_by(turned.inverse());
        let frame = part("frame", frame, Vec3::Y * bike::SIZE.y / 2.0);
        let handlebar = part("handlebar", boxed(Vec3::new(0.08, 0.08, 0.9)), fork);
        let front = part("wheel_front", wheel_mesh(), Vec3::Y * (axle.y - fork.y));
        let rear = part("wheel_rear", wheel_mesh(), axle);
        let stand = boxed(Vec3::new(0.05, 0.28, 0.4)).translated_by(Vec3::NEG_Y * 0.14);
        let stand = part("stand", stand, Vec3::new(0.1, BOX_WHEEL.x, 0.0));

        let driver = Mesh3d(meshes.add(Cuboid::from_size(DRIVER_SIZE)));
        let driver = (driver, MeshMaterial3d(materials.add(CREAM)), driver_on(BOX_SEAT));
        let boxes = (Name::new("Bike boxes"), BikeBoxes, HasParts, Visibility::default());
        let ground = Transform::from_xyz(0.0, -bike::SIZE.y / 2.0, 0.0);
        commands.entity(bike).with_children(|bike| {
            bike.spawn((Name::new("Driver"), Driver, driver));
            bike.spawn((Name::new("Bike look"), BikeLook, ground, Visibility::default()))
                .with_children(|look| {
                    look.spawn((boxes, Transform::from_rotation(turned))).with_children(|boxes| {
                        boxes.spawn(frame);
                        boxes.spawn(handlebar).with_child(front);
                        boxes.spawn(rear);
                        boxes.spawn(stand);
                    });
                    look.spawn(model(file, &assets)).observe(leave_only_the_driver);
                });
        });
    }
}

fn model(file: BikeFile, assets: &AssetServer) -> impl Bundle {
    (
        Name::new("Bike model"),
        BikeModel,
        file,
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(file.path()))),
        Transform::from_xyz(0.0, 0.0, -BETWEEN_THE_AXLES)
            .with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    )
}

/// Whether the player picked another quality, or something changed on the bike.
fn another_model_may_be_wanted(
    choice: Option<Res<QualityChoice>>,
    fitted: Query<(), (With<Bike>, Changed<Fitted>)>,
) -> bool {
    choice.is_some_and(|choice| choice.is_changed()) || !fitted.is_empty()
}

/// Loads the model of another quality or of another bike. The old one shows until then.
fn change_the_model(
    mut commands: Commands,
    assets: Res<AssetServer>,
    choice: Option<Res<QualityChoice>>,
    bikes: Query<&Fitted, With<Bike>>,
    looks: Query<(Entity, &Children, &ChildOf), With<BikeLook>>,
    models: Query<(&BikeFile, Has<HasParts>)>,
) {
    let level = quality::now(choice);
    for (look, children, bike) in &looks {
        let Ok(fitted) = bikes.get(bike.parent()) else { continue };
        let wanted = BikeFile::of(fitted.0.rides(), level);
        // A model that still loads and that nobody wants any more would replace the right one.
        for child in children.iter() {
            if models.get(child).is_ok_and(|(file, is_ready)| !is_ready && *file != wanted) {
                commands.entity(child).despawn();
            }
        }
        if !children.iter().any(|it| models.get(it).is_ok_and(|(file, _)| *file == wanted)) {
            let model = commands.spawn(model(wanted, &assets)).observe(leave_only_the_driver).id();
            commands.entity(look).add_child(model);
        }
    }
}

fn boxed(size: Vec3) -> Mesh {
    painted(Cuboid::from_size(size).into(), CHARCOAL)
}

/// A dark wheel around `z`, with a light bar across it that shows how it rolls.
fn wheel_mesh() -> Mesh {
    let Vec2 { x: radius, y: width } = BOX_WHEEL;
    let mut wheel = painted(Cylinder::new(radius, width).into(), CHARCOAL)
        .rotated_by(Quat::from_rotation_x(FRAC_PI_2));
    let bar = painted(Cuboid::new(radius * 1.8, 0.08, width + 0.02).into(), CREAM);
    // Both have the same attributes, so merging them cannot fail.
    let _ = wheel.merge(&bar);
    wheel
}

type IsABox = (With<Driver>, Without<Astride>);

/// What the new model takes the place of: the boxes, or the model of another quality or bike.
type Replaced = Or<(With<BikeBoxes>, With<BikeModel>)>;

/// Once the model shows, only the driver can still be a box. A model before this one leaves too.
fn leave_only_the_driver(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    boxes: Query<(Entity, &ChildOf), Replaced>,
    drivers: Query<(Entity, &ChildOf), IsABox>,
    files: Query<&BikeFile>,
) {
    commands.entity(ready.entity).insert(HasParts);
    let Ok(look) = parents.get(ready.entity).map(ChildOf::parent) else { return };
    for (old, child) in &boxes {
        if child.parent() == look && old != ready.entity {
            commands.entity(old).despawn();
        }
    }
    let Ok(bike) = parents.get(look).map(ChildOf::parent) else { return };
    if let Ok(file) = files.get(ready.entity) {
        commands.entity(bike).insert(Frame::of(file.kind));
    }
    for (driver, _) in drivers.iter().filter(|(_, child)| child.parent() == bike) {
        commands.entity(driver).insert(driver_on(DRIVER_SEAT));
    }
}
