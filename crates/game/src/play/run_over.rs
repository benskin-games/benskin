//! A moto-taxi or a car runs over the driver while he is on foot. He falls as everyone does, gets up at
//! once and walks on. It costs nothing. Who falls is in `benskin_sim::bystander`.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    bystander::{self, Meets, meets},
    crash::Obstacle,
    lying::Lying,
};
use bevy::prelude::*;

use crate::{
    bar::AtTheBar,
    bike::{self, Bike, Fitted},
    busy::{Busy, Work},
    cars::Car,
    crossing::RealBike,
    deep_water::Sinks,
    floored::{Floored, KnockedOver},
    kick::Kicks,
    noise::Clash,
    on_foot::{self, OnFoot},
};

/// His body is solid, so a bike stops against it. He falls this much sooner, in metres.
const SOONER: f32 = 0.2;

/// Lets others run over the driver on foot.
pub struct RunOverPlugin;

impl Plugin for RunOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KnockedOver>()
            .add_message::<Clash>()
            .add_systems(FixedUpdate, (fall, lie_there).chain().after(on_foot::walk));
    }
}

/// In a bar he is inside, and whoever pays or climbs stands still for it.
type OnHisFeet = (With<OnFoot>, Without<Busy>, Without<Kicks>, Without<AtTheBar>, Without<Sinks>);
/// His own bike stands on its stand.
type Rides = (RealBike, Without<Bike>, Without<OnFoot>);
type Drives = (Without<OnFoot>, Without<Bike>);
type Ridden = (Entity, &'static Transform, &'static LinearVelocity, Option<&'static Fitted>);

fn fall(
    mut commands: Commands,
    walker: Option<Single<(Entity, &Transform), OnHisFeet>>,
    bikes: Query<Ridden, Rides>,
    cars: Query<(&Car, &Transform, &LinearVelocity), Drives>,
    (mut falls, mut clashes): (MessageWriter<KnockedOver>, MessageWriter<Clash>),
) {
    let Some(walker) = walker else { return };
    let (body, place) = *walker;
    let at = place.translation.xz();
    let hits = |by: &Transform, velocity: Vec3, half: Vec2| {
        let seen = bystander::Bike {
            at: by.translation.xz().into(),
            velocity: velocity.xz().into(),
            half_width: half.x,
            half_length: half.y + SOONER,
        };
        match meets(&seen, at.into(), false) {
            Some(Meets::Falls((x, z))) => Some(Vec3::new(x, 0.0, z)),
            _ => None,
        }
    };
    let by_a_bike = bikes.iter().find_map(|(bike, by, velocity, fitted)| {
        let half = Vec2::new(bike::half_width(bike::kind_of(fitted)), bike::SIZE.z / 2.0);
        let thrown = hits(by, velocity.0, half)?;
        let (what, speed) = (Obstacle::Person, velocity.length());
        falls.write(KnockedOver { who: body, what, bike, speed });
        Some(thrown)
    });
    let by_a_car = || {
        cars.iter().filter(|it| it.0.is_here()).find_map(|(car, by, velocity)| {
            let thrown = hits(by, velocity.0, car.half())?;
            clashes.write(Clash {
                at: place.translation,
                one: Obstacle::Vehicle,
                other: Obstacle::Person,
                closing: velocity.length(),
            });
            Some(thrown)
        })
    };
    if let Some(thrown) = by_a_bike.or_else(by_a_car) {
        let floored = Floored { seconds: 0.0, thrown, lying: Lying::driver() };
        commands.entity(body).insert((floored, Busy::until_done(Work::Lies)));
        info!("someone runs over the driver on foot");
    }
}

type Lies = (Entity, &'static mut Floored, &'static mut LinearVelocity);

/// He slides on the ground, gets up and walks again.
fn lie_there(mut commands: Commands, time: Res<Time>, walker: Option<Single<Lies, With<OnFoot>>>) {
    let Some(walker) = walker else { return };
    let (body, mut floored, mut velocity) = walker.into_inner();
    let slides = floored.thrown * Lying::slides(floored.seconds);
    velocity.0 = slides.with_y(velocity.y);
    floored.seconds += time.delta_secs();
    if floored.is_over() {
        commands.entity(body).remove::<(Floored, Busy)>();
    }
}
