//! What stands in a yard, and what the driver pays when he knocks it over.

use avian3d::prelude::*;
use benskin_sim::{crash::Obstacle, shortcut::Belonging, story::Moment};
use bevy::prelude::*;

use super::{OwnerSays, Yards};
use crate::{
    bike::{Bike, Driven},
    breakage::{Condition, GROUND_LAYER, HitAt, PIECE_LAYER, closing_speed},
    parts::Obstructs,
    purse::Purse,
    runaway::Prices,
};

/// Size of the pot on its stones, in metres.
pub(crate) const POT_SIZE: Vec3 = Vec3::new(0.5, 0.5, 0.5);
/// A bike slower than this only touches the pot, in metres per second.
const TIPS_OVER: f32 = 1.5;
/// Share of the speed of the bike that the pot takes, and what is left to the bike.
const PUSH: (f32, f32) = (0.5, 0.92);
/// How fast the pot flies up, in metres per second, and how fast it rolls, in radians per second.
const FLIES: (f32, f32) = (1.6, 6.0);
/// The player is this close to a bench that he has just knocked over, in metres.
const HIS_WORK: f32 = 7.0;

/// A pot of food on its fire, in the yard with this number. Its origin is on the ground.
#[derive(Component, Debug)]
pub struct Pot {
    yard: usize,
    /// It lies on the ground, and is paid.
    pub is_over: bool,
}

pub(super) fn pot(yard: usize) -> impl Bundle {
    let solid = Collider::cuboid(POT_SIZE.x, POT_SIZE.y, POT_SIZE.z);
    (
        Name::new("Pot"),
        Pot { yard, is_over: false },
        Obstructs(Obstacle::Wood),
        RigidBody::Static,
        // The physics asks for it as soon as the collider is there.
        CollisionEventsEnabled,
        Collider::compound(vec![(Vec3::Y * POT_SIZE.y / 2.0, Quat::IDENTITY, solid)]),
        Visibility::default(),
    )
}

type Hitting = (&'static Transform, &'static mut LinearVelocity, &'static Driven);

/// The pot rolls away. It is light, and the bike hardly feels it.
pub(super) fn hit_a_pot(
    hit: On<CollisionStart>,
    mut commands: Commands,
    time: Res<Time>,
    mut pots: Query<(&Transform, &mut Pot), Without<Bike>>,
    mut bikes: Query<Hitting, With<Bike>>,
    mut yards: ResMut<Yards>,
) {
    let (one, other) = (hit.collider1, hit.collider2);
    let (thing, bike) = if pots.contains(one) { (one, other) } else { (other, one) };
    let Ok((place, mut pot)) = pots.get_mut(thing) else { return };
    let Ok((bike, mut velocity, driven)) = bikes.get_mut(bike) else { return };
    let came = driven.0;
    let closing = closing_speed(place, POT_SIZE.xz() / 2.0, bike.translation, came);
    if pot.is_over || closing < TIPS_OVER {
        return;
    }
    pot.is_over = true;
    velocity.0 = came * PUSH.1;
    if let Some(yard) = yards.0.get_mut(pot.yard) {
        yard.owes.push(Belonging::Pot);
    }
    let push = came.with_y(0.0) * PUSH.0;
    commands.entity(thing).insert((
        HitAt(time.elapsed_secs()),
        RigidBody::Dynamic,
        CollisionLayers::new(PIECE_LAYER, GROUND_LAYER),
        LinearVelocity(push + Vec3::Y * FLIES.0),
        AngularVelocity(Vec3::Y.cross(push).normalize_or_zero() * FLIES.1),
    ));
}

/// The driver pays at once for what he knocked over.
pub(super) fn pay(
    prices: Res<Prices>,
    bike: Single<&Transform, With<Bike>>,
    benches: Query<&Condition>,
    mut yards: ResMut<Yards>,
    mut purse: ResMut<Purse>,
    mut says: MessageWriter<OwnerSays>,
) {
    let bike = bike.translation.xz();
    for yard in &mut yards.bypass_change_detection().0 {
        let owes = &mut yard.owes;
        yard.benches.retain(|&(bench, at)| {
            // A broken bench is gone.
            let stands = benches.get(bench).is_ok_and(|it| *it == Condition::Standing);
            if !stands && at.distance(bike) < HIS_WORK {
                owes.push(Belonging::Bench);
            }
            stands
        });
        if owes.is_empty() {
            continue;
        }
        for what in owes.drain(..) {
            let price = what.price(&prices.0.yards);
            purse.update(|wallet| wallet.settle(price));
            yard.visit.knocked = yard.visit.knocked.saturating_add(1);
            info!("the driver pays {} FCFA for a {what:?}", price.paid);
        }
        if let Some(owner) = yard.owner {
            says.write(OwnerSays { owner, about: Moment::KnocksOver });
        }
    }
}
