//! What the player sees of a theft: the thief, on foot and then on the bike, and the stands where
//! colleagues look after a bike. A bike that is not the player's own has a dull paint.

mod buttons;
mod stolen_trail;

use std::f32::consts::PI;

use benskin_sim::bike_kind::BikeKind;
use bevy::prelude::*;

pub use self::buttons::TheftButtonsPlugin;
use crate::{
    bike::{self, Fitted},
    bike_mirrors::Glass,
    bike_motion::Frame,
    bike_view::{BETWEEN_THE_AXLES, BikeModel},
    figure::{bike_and_rider, someone},
    on_foot::{HEIGHT, Player},
    passenger_view::BEHIND,
    quality::QualityChoice,
    rider_models::{Bikes, RiderKind, STOLEN},
    theft::{BikeStand, Lent, StolenBike, Thief},
    view::{CREAM, RIPE_PLANTAIN},
    walking::{DrawnNear, Going, Keeps, Model, RIDE, StandIn},
};

/// The thief is a model from this far on the lowest tier, in metres: he is the clue.
const THIEF_NEAR: f32 = 30.0;
/// The colleagues at a stand are models from this near there, in metres.
const COLLEAGUES_NEAR: f32 = 12.0;
/// A stand shows from this near, in metres. The lowest tier has few triangles left.
const STAND_NEAR: (f32, f32) = (25.0, 90.0);
/// The driver sits this far in front of a passenger, in metres.
const IN_FRONT: f32 = 0.22;
/// The colours that dull the paint of the old bike, and of the bike of a colleague.
const RUSTY: Color = Color::srgb(0.62, 0.5, 0.45);
const COLLEAGUES: Color = Color::srgb(0.45, 0.75, 1.0);

/// Shows thieves and stands. It needs `WalkingPlugin` and `RiderModelsPlugin`.
pub struct TheftViewPlugin;

impl Plugin for TheftViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                dress_the_thief,
                (dress_the_stolen_bike, stolen_trail::make, dress_the_stands)
                    .run_if(resource_exists::<Bikes>),
                show_the_stands,
                dull_the_paint,
            ),
        );
    }
}

fn dress_the_thief(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    thieves: Query<Entity, Added<Thief>>,
) {
    for thief in &thieves {
        let feet = Transform::from_xyz(0.0, -HEIGHT / 2.0, 0.0);
        let stand_in = (
            StandIn,
            Mesh3d(meshes.add(someone(0.0, CREAM))),
            MeshMaterial3d(materials.add(Color::WHITE)),
            // Models look towards `z`, and those who walk towards `-z`.
            feet.with_rotation(Quat::from_rotation_y(PI)),
        );
        commands
            .entity(thief)
            .insert((Going::default(), DrawnNear(THIEF_NEAR)))
            .with_child(stand_in)
            .with_child((Model::Accomplice, feet.with_rotation(Model::Accomplice.ahead())));
    }
}

fn dress_the_stolen_bike(
    mut commands: Commands,
    (bikes, assets): (Res<Bikes>, Res<AssetServer>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    stolen: Query<(Entity, &StolenBike), Added<StolenBike>>,
) {
    for (entity, stolen) in &stolen {
        let stand_in = (
            StandIn,
            Mesh3d(meshes.add(bike_and_rider(RIPE_PLANTAIN, CREAM))),
            MeshMaterial3d(materials.add(Color::WHITE)),
        );
        // He covers his face now. He sits as a passenger does, but on the seat of the driver.
        let lift = Frame::of(stolen.kind).lift;
        let ground = Vec3::Y * (lift - bike::SIZE.y / 2.0);
        let ahead = Model::Bandit.ahead();
        let seat = ground + Vec3::Z * (BEHIND - BETWEEN_THE_AXLES - IN_FRONT);
        let bike = ground - Vec3::Z * BETWEEN_THE_AXLES;
        let sits = Keeps { clip: RIDE, at: Some(0.0) };
        commands
            .entity(entity)
            .insert((Going::default(), DrawnNear(THIEF_NEAR)))
            .with_child(stand_in)
            .with_child((
                Model::Bandit,
                sits,
                Transform::from_translation(seat).with_rotation(ahead),
            ))
            .with_children(|stolen_bike| {
                let place = Transform::from_translation(bike).with_rotation(ahead);
                let mut place = stolen_bike.spawn((place, Visibility::default()));
                match stolen.kind {
                    BikeKind::Taxi => _ = bikes.ridden(STOLEN).map(|it| _ = place.with_child(it)),
                    BikeKind::Trail => _ = place.with_child(stolen_trail::of(&assets)),
                }
            });
    }
}

type NewStands = (Entity, &'static BikeStand);

/// Two colleagues beside their bikes.
fn dress_the_stands(
    mut commands: Commands,
    bikes: Res<Bikes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    stands: Query<NewStands, Without<Children>>,
) {
    for (entity, stand) in &stands {
        for (side, x) in crate::theft::BIKES.into_iter().enumerate() {
            let number = 2 * stand.number + side;
            let Some(bike) = bikes.painted(number) else { continue };
            let who = Model::Rider(RiderKind::ALL[(number + 1) % RiderKind::ALL.len()]);
            let place = Transform::from_xyz(x, 0.0, -BETWEEN_THE_AXLES).with_rotation(who.ahead());
            // On the left of the bike, half turned to the other one.
            let turned = Quat::from_rotation_y(if x < 0.0 { -0.7 } else { 0.5 });
            let beside = Transform::from_xyz(x - 0.6, 0.0, -0.45).with_rotation(turned);
            let stand_in = (
                StandIn,
                Mesh3d(meshes.add(someone(0.0, CREAM))),
                MeshMaterial3d(materials.add(Color::WHITE)),
                Transform::from_rotation(Quat::from_rotation_y(PI)),
            );
            let feet = Transform::from_rotation(who.ahead());
            let near = (Going::default(), DrawnNear(COLLEAGUES_NEAR));
            commands.entity(entity).with_children(|stand| {
                stand.spawn((place, Visibility::default(), children![bike]));
                stand
                    .spawn((Name::new("Colleague"), near, beside, Visibility::default()))
                    .with_child(stand_in)
                    .with_child((who, feet));
            });
        }
    }
}

fn show_the_stands(
    tier: Option<Res<QualityChoice>>,
    player: Player,
    mut stands: Query<(&GlobalTransform, &mut Visibility), With<BikeStand>>,
) {
    let is_light = tier.is_some_and(|tier| tier.level().is_light());
    let near = if is_light { STAND_NEAR.0 } else { STAND_NEAR.1 };
    let here = player.place().translation;
    for (place, mut look) in &mut stands {
        let is_near = place.translation().distance(here) < near;
        look.set_if_neq(if is_near { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The one bike of the player is drawn in the paint of whoever owns it now.
fn dull_the_paint(
    lent: Query<(&Lent, &Fitted)>,
    stolen: Query<&StolenBike>,
    models: Query<Entity, With<BikeModel>>,
    children: Query<&Children>,
    painted: Query<&MeshMaterial3d<StandardMaterial>, Without<Glass>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let is_old = lent.iter().any(|(lent, fitted)| lent.0.on(fitted.0.rides()).is_old());
    let paint = if stolen.iter().any(StolenBike::is_chased) {
        COLLEAGUES
    } else if is_old {
        RUSTY
    } else {
        Color::WHITE
    };
    for part in models.iter().flat_map(|model| children.iter_descendants(model)) {
        let Ok(material) = painted.get(part) else { continue };
        let Some(now) = materials.get(&material.0).map(|it| it.base_color) else { continue };
        let wanted = paint.with_alpha(now.alpha());
        if now != wanted
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.base_color = wanted;
        }
    }
}
