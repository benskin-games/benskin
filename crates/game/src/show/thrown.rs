//! Those whom a hard crash throws off a bike: they fly on, roll, get up and walk back, and the one who
//! drives lifts the bike. They leave it in the same picture as the hit: until the model that can walk is
//! there, the one that sits on the bike flies. When they do what is in `benskin_sim::shock`. It is for the eyes only: a
//! bike waits by itself, in [`knock`](crate::knock).
//!
//! A client of the player who has had enough gets off for good, in [`way_home`](crate::way_home), and
//! [`floored_view`](crate::floored_view) shows the fall.

use benskin_sim::shock::Moment;
use bevy::{ecs::system::SystemParam, mesh::skinning::SkinnedMesh, prelude::*};

use crate::{
    bike::Bike,
    bike_view::Driver,
    climbing::Climbs,
    ground::Shape,
    knock::Knocked,
    on_foot::{self, OnFoot},
    riders::OtherRider,
    tumble::{self, Body, Skeleton, Tumble, TumblePlugin, Walls},
    walking::{Going, Keeps, MEND, Model, Models, Shown, looking},
};

/// Share of the speed of the bike that the driver keeps.
const FLIES_ON: f32 = 0.8;
/// Nobody flies on faster, in metres per second.
const FASTEST: f32 = 8.0;
/// How much more the head gets than the feet: the tank holds the legs back.
const TIPS: f32 = 0.35;
/// Share of the speed that the hit gives to the bike below them, which they get too.
const DRAGGED: f32 = 0.4;
/// How fast the shoulders go to one side, in metres per second: nobody falls straight on the face.
const ASIDE: f32 = 1.3;
/// How much of the speed also goes up.
const UP: f32 = 0.35;
/// How far beside the bike he stands to lift it, in metres.
const BESIDE: f32 = 0.75;
/// How much of the time to get up he needs until he kneels, from 0 to 1.
pub(crate) const KNEELS: f32 = 0.6;

/// How much later than the one before each one gets up, in seconds.
const LATER: f32 = 0.2;
/// How far behind each other those who come back stand, in metres.
const APART: f32 = 0.55;

/// Someone on the way through the air and back.
#[derive(Component, Debug, Clone, Copy)]
pub struct Thrown {
    bike: Entity,
    model: Entity,
    /// Who sat on the bike: the same person, out of sight meanwhile.
    seat: Entity,
    /// The place on the bike: 0 for the one who drives.
    number: u8,
    /// Where he got up.
    up: Option<Vec3>,
}

/// Shows those whom a crash throws off.
pub struct ThrownPlugin;

impl Plugin for ThrownPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TumblePlugin).add_observer(sit_down).add_systems(
            Update,
            (throw.run_if(resource_exists::<Models>), let_go, come_back, hide_the_other)
                .chain()
                .before(tumble::fall),
        );
    }
}

/// How someone leaves the bike: all of them, and what their head gets on top. Those who sit behind each
/// other fall to one side and the other.
fn leaves(came: Vec3, goes: Vec3, side: f32) -> (Vec3, Vec3) {
    let flat = came.with_y(0.0).clamp_length_max(FASTEST) * FLIES_ON + goes * DRAGGED;
    let aside = Vec3::Y.cross(flat).normalize_or_zero() * side * ASIDE;
    (flat + Vec3::Y * flat.length() * UP, flat * TIPS + aside)
}

type AnyBike = Or<(With<Bike>, With<OtherRider>)>;
type JustHit = (Entity, &'static Transform, &'static Knocked);

/// Who sits on a bike.
#[derive(SystemParam)]
struct Seats<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    drivers: Query<'w, 's, Entity, With<Driver>>,
    others: Query<'w, 's, (Entity, &'static Model, &'static InheritedVisibility), With<Shown>>,
}

impl Seats<'_, '_> {
    /// Their model, and where it is. The one who drives is first.
    fn on(&self, bike: Entity) -> Vec<(Entity, Model)> {
        // The model of a client of the player sits on the client, and the client on the bike.
        let is_on = |it: &Entity| self.parents.iter_ancestors(*it).take(2).any(|it| it == bike);
        let driver = self.drivers.iter().filter(is_on).map(|it| (it, Model::Driver));
        let others = self.others.iter().filter(|(it, _, look)| look.get() && is_on(it));
        let others = others.map(|(it, model, _)| (it, *model));
        let mut all: Vec<_> = driver
            .chain(others.filter(|it| matches!(it.1, Model::Rider(_) | Model::Passenger(_))))
            .collect();
        all.sort_by_key(|it| matches!(it.1, Model::Passenger(_)));
        all
    }
}

/// Their model comes with the crash, and takes over from the one that sits on the bike.
fn throw(
    mut commands: Commands,
    models: Res<Models>,
    bikes: Query<JustHit, (AnyBike, Added<Knocked>)>,
    (seats, skeleton): (Seats, Skeleton),
    old: Query<(Entity, &Thrown)>,
) {
    // Asked for before the first crash, so that nobody waits for it then.
    models.ask_for(Model::Driver);
    for (bike, place, knocked) in &bikes {
        old.iter().filter(|it| it.1.bike == bike).for_each(|it| commands.entity(it.0).despawn());
        if !knocked.shock.falls() {
            continue;
        }
        for (number, (seat, who)) in (0..).zip(seats.on(bike)) {
            if !models.ask_for(who) {
                continue;
            }
            if let Some(points) = skeleton.points(seat) {
                let side = if number % 2 == 0 { knocked.side } else { -knocked.side };
                let (velocity, tips) = leaves(knocked.came, knocked.goes, side);
                let tumble = Tumble::new(Body::new(points, velocity, tips));
                commands.entity(seat).insert((skeleton.of(seat), tumble));
            }
            let model = commands.spawn((who, Transform::from_rotation(who.ahead()))).id();
            commands
                .spawn((
                    Name::new("Someone in the air"),
                    Thrown { bike, model, seat, number, up: None },
                    Going::default(),
                    *place,
                    Visibility::Hidden,
                ))
                .add_child(model);
        }
    }
}

/// The skin of someone who sits on a bike. What they sit on stays in sight.
#[derive(SystemParam)]
struct Skins<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    looks: Query<'w, 's, &'static mut Visibility, (With<SkinnedMesh>, Without<Thrown>)>,
}

impl Skins<'_, '_> {
    fn show(&mut self, seat: Entity, look: Visibility) {
        for part in self.children.iter_descendants(seat) {
            if let Ok(mut skin) = self.looks.get_mut(part) {
                skin.set_if_neq(look);
            }
        }
    }
}

/// Once their model is there, it goes on where the one that sat has got to.
fn let_go(
    mut commands: Commands,
    skeleton: Skeleton,
    mut thrown: Query<(&Thrown, &mut Visibility)>,
    shown: Query<(), (With<Shown>, Without<Tumble>)>,
    tumbles: Query<&Tumble>,
    mut skins: Skins,
) {
    for (thrown, mut visibility) in &mut thrown {
        if !shown.contains(thrown.model) {
            continue;
        }
        let Ok(tumble) = tumbles.get(thrown.seat) else { continue };
        commands.entity(thrown.model).insert((skeleton.of(thrown.model), tumble.clone()));
        commands.entity(thrown.seat).remove::<Tumble>();
        *visibility = Visibility::Inherited;
        skins.show(thrown.seat, Visibility::Hidden);
    }
}

/// Whoever came back sits on the bike again.
fn sit_down(
    gone: On<Remove<Thrown>>,
    mut commands: Commands,
    thrown: Query<&Thrown>,
    mut skins: Skins,
) {
    if let Ok(thrown) = thrown.get(gone.entity) {
        commands.entity(thrown.seat).try_remove::<Tumble>();
        skins.show(thrown.seat, Visibility::Inherited);
    }
}

type Back =
    (Entity, &'static mut Thrown, &'static mut Transform, &'static mut Going, &'static Visibility);

fn come_back(
    mut commands: Commands,
    bikes: Query<(&Transform, &Knocked), Without<Thrown>>,
    walls: Walls,
    shape: Res<Shape>,
    mut thrown: Query<Back>,
    mut tumbles: Query<(&mut Tumble, &Model)>,
) {
    for (entity, mut thrown, mut place, mut going, visibility) in &mut thrown {
        let Ok((bike, knocked)) = bikes.get(thrown.bike) else {
            commands.entity(entity).despawn();
            continue;
        };
        if *visibility == Visibility::Hidden {
            continue;
        }
        let on_the_ground = |at: Vec3| at.with_y(shape.0.height(at.x, at.z));
        // The bike lies on the other side of its wheels.
        let behind = *bike.back() * APART * f32::from(thrown.number);
        let beside = bike.translation + *bike.right() * knocked.side * BESIDE + behind;
        let stands = on_the_ground(beside + walls.push(beside, on_foot::RADIUS));
        let to_the_bike = looking((bike.translation - stands).xz());
        let Ok((mut tumble, who)) = tumbles.get_mut(thrown.model) else { continue };
        // Only he has a clip for it.
        let can_kneel = *who == Model::Driver;
        let hips = tumble.body.points()[0];
        // One after the other. The one who drives is first.
        let seconds = knocked.seconds - LATER * f32::from(thrown.number);
        let moment = Moment::after(seconds, true);
        let share = smooth(moment.share(seconds));
        going.speed = 0.0;
        match moment {
            Moment::Gives | Moment::Slides => place.translation = on_the_ground(hips),
            Moment::Rises => {
                let up = *thrown.up.get_or_insert_with(|| {
                    let middle = hips.with_y(hips.y.max(shape.0.height(hips.x, hips.z) + 1.0));
                    on_the_ground(middle + walls.push(middle, on_foot::RADIUS))
                });
                *place = Transform::from_translation(up).with_rotation(looking((stands - up).xz()));
                tumble.weight = 1.0 - smooth((share / KNEELS).min(1.0));
                kneel(&mut commands, thrown.model, can_kneel && share < KNEELS);
            }
            Moment::Returns => {
                let up = thrown.up.unwrap_or(stands);
                let way = stands - up;
                let takes = Moment::Returns.lasts();
                *place = Transform::from_translation(on_the_ground(up + way * share))
                    .with_rotation(looking(way.xz()));
                going.speed = way.length() / takes;
                tumble.weight = 0.0;
                kneel(&mut commands, thrown.model, false);
            }
            Moment::Lifts | Moment::Rides => {
                *place = Transform::from_translation(stands).with_rotation(to_the_bike);
                kneel(&mut commands, thrown.model, can_kneel && share < 0.5);
            }
        }
    }
}

fn kneel(commands: &mut Commands, model: Entity, kneels: bool) {
    let mut model = commands.entity(model);
    if kneels {
        model.insert_if_new(Keeps { clip: MEND, at: Some(0.0) });
    } else {
        model.remove::<Keeps>();
    }
}

/// Slow at both ends.
pub(crate) fn smooth(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

/// There is only one driver: on the bike, on foot, or in the air.
pub(crate) fn hide_the_other(
    walkers: Query<Option<&Climbs>, With<OnFoot>>,
    thrown: Query<(&Thrown, &Visibility), Without<Driver>>,
    mut drivers: Query<(Entity, &mut Visibility), With<Driver>>,
) {
    for (driver, mut look) in &mut drivers {
        let flies =
            thrown.iter().any(|(it, look)| it.seat == driver && *look != Visibility::Hidden);
        // While he gets on or off, the one on the bike shows it.
        let walks = |climbs: Option<&Climbs>| climbs.and_then(Climbs::share).is_none();
        let is_off = walkers.iter().any(walks) || flies;
        look.set_if_neq(if is_off { Visibility::Hidden } else { Visibility::Inherited });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_fly_on_the_way_the_bike_went_and_never_too_fast() {
        let (slow, _) = leaves(Vec3::NEG_Z * 6.0, Vec3::ZERO, 1.0);
        let (fast, tips) = leaves(Vec3::NEG_Z * 40.0, Vec3::ZERO, 1.0);
        assert!(slow.z < 0.0 && slow.y > 0.0 && fast.z < slow.z);
        assert!((fast + tips).length() < 1.5 * FASTEST);
    }

    #[test]
    fn someone_on_a_bike_that_stood_goes_where_the_hit_pushes_it() {
        let (velocity, _) = leaves(Vec3::ZERO, Vec3::Z * 5.0, 1.0);
        assert!(velocity.z > 1.0, "{velocity}");
    }
}
