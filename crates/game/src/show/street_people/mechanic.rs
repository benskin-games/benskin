//! After the player paid for a repair, the mechanic walks to the bike, works on it on one knee, and
//! walks back. The bike is already repaired then: the player may ride away at any time. Those who
//! [wash](super::washer) bikes go on the same kind of errand.

use bevy::prelude::*;

use super::{AtWork, Worker};
use crate::{
    bike::Bike,
    busy::Paid,
    parts::Damage,
    walking::{KNEEL, MEND, Model, Standing},
};

/// How fast he walks, in metres per second. His feet do not slide at this speed.
pub(crate) const WALKS: f32 = 1.44;
/// How far from his place he goes, in metres.
const COMES: f32 = 9.0;
/// Where he kneels: beside the rear wheel, from the middle of the bike, in metres.
const BESIDE: Vec2 = Vec2::new(0.8, 0.5);
/// How long he goes down, and how long he works after that, in seconds.
pub(super) const KNEELS_DOWN: f32 = 1.7;
const WORKS_FOR: f32 = 6.0;
/// He is there when he is this near, in metres.
const THERE: f32 = 0.06;
/// Once the bike moved this far from where he knelt, he goes back.
const LEFT: f32 = 0.5;

/// A repair that he is on his way to, or busy with.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Errand {
    /// Where the bike stood.
    bike: Vec3,
    /// Where he kneels.
    to: Vec2,
    /// How long he kneels already, and for how long he does it in all, in seconds.
    since: f32,
    lasts: f32,
    is_over: bool,
    /// His place, as in his [`Transform`].
    home: Transform,
}

impl Errand {
    /// To the side of the bike where he is, for so many seconds.
    pub(super) fn to(bike: &Transform, he: Vec3, home: Transform, lasts: f32) -> Self {
        let side = (bike.rotation.inverse() * (he - bike.translation)).x.signum();
        let beside = bike.transform_point(Vec3::new(side * BESIDE.x, 0.0, BESIDE.y));
        Self { bike: bike.translation, to: beside.xz(), since: 0.0, lasts, is_over: false, home }
    }

    /// Whether he walks: he does not kneel yet, or he goes back.
    pub(super) fn is_on_the_way(&self) -> bool {
        self.is_over || self.since == 0.0
    }

    pub(super) fn end(&mut self) {
        self.is_over = true;
    }
}

type Mechanic = (
    Entity,
    &'static AtWork,
    &'static GlobalTransform,
    &'static Transform,
    Option<&'static Errand>,
);

/// He comes when money made the broken parts fewer.
pub(super) fn notice_the_repair(
    mut commands: Commands,
    mut paid: MessageReader<Paid>,
    bike: Single<(&Transform, &Damage), With<Bike>>,
    workers: Query<Mechanic, Without<Bike>>,
    mut before: Local<usize>,
) {
    let (bike, damage) = *bike;
    let broken = damage.0.parts().count();
    let was = std::mem::replace(&mut *before, broken);
    if paid.read().count() == 0 || broken >= was {
        return;
    }
    let mechanics = workers.iter().filter(|it| it.1.post.who == Worker::Mechanic);
    for (body, _, seen, place, errand) in mechanics {
        let he = seen.translation();
        // He may still be busy with the last repair.
        let home = errand.map_or(*place, |errand| errand.home);
        let errand = Errand::to(bike, he, home, KNEELS_DOWN + WORKS_FOR);
        if errand.to.distance(he.xz()) < COMES {
            commands.entity(body).insert(errand);
        }
    }
}

type Body = (Entity, &'static mut Errand, &'static mut Transform, Option<&'static ChildOf>);

/// Walks, kneels, works, and walks back.
pub(super) fn mend(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<crate::ground::Shape>,
    bike: Single<&Transform, (With<Bike>, Without<Errand>)>,
    workshops: Query<&Transform, Without<Errand>>,
    mut bodies: Query<(Body, &Children)>,
    models: Query<Option<&Standing>, With<Model>>,
) {
    for ((body, mut errand, mut place, workshop), children) in &mut bodies {
        // Only the mechanic of the main street is a part of his workplace, which is not turned.
        let workshop = workshop.and_then(|it| workshops.get(it.parent()).ok());
        let base = workshop.map_or(Vec3::ZERO, |it| it.translation);
        let left = bike.translation.distance(errand.bike) > LEFT;
        errand.is_over |= left || errand.since > errand.lasts;
        let home = errand.home;
        let goal = if errand.is_over { home.translation.xz() } else { errand.to - base.xz() };
        let way = goal - place.translation.xz();
        let mut gesture = None;
        if way.length() > THERE {
            let step = way.clamp_length_max(WALKS * time.delta_secs());
            place.translation += Vec3::new(step.x, 0.0, step.y);
            let at = base + place.translation;
            place.translation.y = shape.0.height(at.x, at.z) - base.y;
            place.rotation = looking_at(way);
        } else if errand.is_over {
            place.rotation = home.rotation;
            commands.entity(body).remove::<Errand>();
        } else {
            place.rotation = looking_at(errand.bike.xz() - errand.to);
            gesture = Some(if errand.since < KNEELS_DOWN { KNEEL } else { MEND });
            errand.since += time.delta_secs();
        }
        for model in children {
            let Ok(does) = models.get(*model) else { continue };
            if does.map(|it| it.0) == gesture {
                continue;
            }
            match gesture {
                Some(gesture) => commands.entity(*model).insert(Standing(gesture)),
                None => commands.entity(*model).remove::<Standing>(),
            };
        }
    }
}

/// Turns a front at `+z` this way, seen from above.
fn looking_at(way: Vec2) -> Quat {
    Quat::from_rotation_y(way.x.atan2(way.y))
}
