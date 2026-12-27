//! Who sits on the tricycles that drive. The other vehicles hide their driver behind their windows.
//!
//! The front of a tricycle for goods is that of a motorbike, so its driver holds the pose of the other
//! riders. Those in a kéké sit on chairs.

use benskin_sim::{map::VehicleKind, quality::Level};
use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    cars::Car,
    chair::{Bones, Chair, bend_the_limbs, seen},
    client::Passenger,
    quality::QualityChoice,
    rider_models::{NEAR, RiderKind, STRAIGHT},
    walking::{DrawnNear, Going, Keeps, Model, RIDE, STEER, Shown},
};

/// The middle of the motorbike in front of a tricycle for goods, ahead of the middle of the tricycle, in
/// metres.
const BIKE_AHEAD: f32 = 0.632;
/// The driver of a kéké holds its bar.
const AT_THE_BAR: Chair = Chair {
    hips: Vec3::new(0.0, 0.79, 0.2),
    foot: Vec3::new(0.15, -0.36, 0.26),
    hand: Some(Vec3::new(0.24, 0.2, 0.35)),
};
/// Those on its bench keep their hands on their knees.
const ON_THE_BENCH: Chair = Chair {
    hips: Vec3::new(0.26, 0.75, -0.86),
    foot: Vec3::new(0.1, -0.3, 0.42),
    hand: Some(Vec3::new(0.12, 0.11, 0.34)),
};
/// Who sits on the bench, on the left and on the right. On the levels below Strong, it is empty.
const PASSENGERS: [(Passenger, f32); 2] =
    [(Passenger::Businesswoman, 1.0), (Passenger::LateStudent, -1.0)];

impl Chair {
    /// The same seat on this side of the bench.
    fn on(self, side: f32) -> Self {
        Self { hips: self.hips * Vec3::new(side, 1.0, 1.0), ..self }
    }
}

/// Shows who drives a tricycle. It needs `CarsPlugin` and `WalkingPlugin`.
pub struct TricycleDriversPlugin;

impl Plugin for TricycleDriversPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (get_on, find_the_bones)).add_systems(
            PostUpdate,
            sit.after(AnimationSystems).before(TransformSystems::Propagate),
        );
    }
}

fn get_on(
    mut commands: Commands,
    mut number: Local<u32>,
    tier: Option<Res<QualityChoice>>,
    cars: Query<(Entity, &Car), Added<Car>>,
) {
    // Three people in one kéké have as many triangles as four cars.
    let has_room = tier.is_none_or(|choice| choice.level() >= Level::Strong);
    for (entity, car) in &cars {
        let who = Model::Rider(RiderKind::of(*number));
        let steers = Keeps { clip: STEER, at: Some(STRAIGHT) };
        let mut body = commands.entity(entity);
        match car.kind() {
            VehicleKind::Tricycle | VehicleKind::SandTricycle | VehicleKind::GoodsTricycle => {
                let place = Transform::from_xyz(0.0, 0.0, BIKE_AHEAD);
                body.with_child((who, steers, place, Visibility::Hidden));
            }
            VehicleKind::Keke => {
                body.with_child((
                    who,
                    steers,
                    AT_THE_BAR,
                    Transform::default(),
                    Visibility::Hidden,
                ));
                for (who, side) in PASSENGERS.into_iter().filter(|_| has_room) {
                    let rides = Keeps { clip: RIDE, at: Some(0.0) };
                    let (who, seat) = (Model::Passenger(who), ON_THE_BENCH.on(side));
                    body.with_child((who, rides, seat, Transform::default(), Visibility::Hidden));
                }
            }
            _ => continue,
        }
        body.insert((Going::default(), DrawnNear(NEAR)));
        *number += 1;
    }
}

type JustSatDown = (With<Chair>, Added<Shown>);

fn find_the_bones(
    mut commands: Commands,
    shown: Query<(Entity, &Model), JustSatDown>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, who) in &shown {
        match Bones::of(model, &children, &names) {
            Some(bones) => _ = commands.entity(model).insert(bones),
            None => error!("a bone of {who:?} is missing: they sit in a kéké as on a bike"),
        }
    }
}

/// Runs after the clips have moved the bones.
fn sit(
    people: Query<(Entity, &InheritedVisibility, &Shown, &Chair, &Bones)>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    for (model, visible, shown, chair, bones) in &people {
        if !visible.get() || shown.rests {
            continue;
        }
        // Seen from the model, which looks the same way as its vehicle.
        let hips = seen((model, bones.hips), &parents, &places);
        if let Ok(mut place) = places.get_mut(model) {
            place.translation = chair.hips - hips;
        }
        bend_the_limbs((model, bones), chair, &parents, &mut places);
    }
}
