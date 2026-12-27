//! The things themselves: on the rack, on the road and in front of a new home.

use avian3d::prelude::Collider;
use benskin_sim::{bike_kind::BikeKind, moving::Piece};
use bevy::prelude::*;

use super::Moves;
use crate::{
    bike::{self, Bike, Fitted},
    climbing::{Climbs, is_climbing},
    ground::{Shape, Town},
};

/// How far the rack is behind the middle of the bike, in metres.
const BEHIND: f32 = 1.2;
/// What falls out of a box falls over its end, this much further back, in metres.
const OVER_THE_END: f32 = 0.45;
/// Height of the rack above the middle of the bike, in metres.
const RACK: f32 = 0.35;
/// How long the driver needs to pick something up, in seconds.
pub(super) const PICKS_UP: f32 = 1.0;
/// How far behind the middle of the bike the things stand at the new home, in metres.
const SET_DOWN: f32 = 2.0;
/// What falls keeps this share of the speed of the bike.
const KEEPS: f32 = 0.5;
/// It also falls away from the wheel, this fast, in metres per second: a bike that stands never has
/// it in its wheel.
const BACKWARDS: f32 = 1.4;
/// How quickly it stops on the road, in metres per second squared.
const RUBS: f32 = 6.0;
const GRAVITY: f32 = 9.81;
/// Something that nobody needs any more is gone once it is this far behind the bike, in metres.
const OUT_OF_MIND: f32 = 45.0;

/// Things that stand on the ground, from the bottom to the top. Their place is on the ground.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Pile(pub Vec<Piece>);

/// Something that fell from the rack.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Fallen {
    /// What it is.
    pub piece: Piece,
    /// The client who wants it back.
    pub of: Entity,
    velocity: Vec3,
}

/// Things that wait for someone to carry them into the house.
#[derive(Component)]
pub(super) struct AtHome;

/// Things that stay on the ground until the client with this seat sits: nobody gets a leg over a bike
/// with a high load behind the seat.
#[derive(Component)]
pub(super) struct TiedLast(Entity);

/// Whoever walks to the bike leaves their things where they are.
pub(super) fn leave_beside(
    comes: On<Add<Climbs>>,
    mut commands: Commands,
    walkers: Query<(&Climbs, &Transform, &Children)>,
    piles: Query<&Transform, With<Pile>>,
) {
    let Ok((climbs, walker, children)) = walkers.get(comes.entity) else { return };
    for pile in children.iter() {
        let Ok(&place) = piles.get(pile) else { continue };
        let there = (*walker * place, TiedLast(climbs.seat));
        commands.entity(pile).remove::<ChildOf>().insert(there);
    }
}

/// The client sits, so their things are on the rack now.
pub(super) fn tie_on(
    mut commands: Commands,
    piles: Query<(Entity, &TiedLast)>,
    climbers: Query<&Climbs>,
) {
    for (pile, &TiedLast(seat)) in &piles {
        if !is_climbing(&climbers, seat) {
            commands.entity(pile).despawn();
        }
    }
}

/// How much further back the load of this bike falls than that of the usual one, in metres.
pub(super) fn further_back(kind: BikeKind) -> f32 {
    kind.longer() + if kind.has_a_box() { OVER_THE_END } else { 0.0 }
}

/// This thing, on its way from the rack to the road.
pub(crate) fn falling(
    piece: Piece,
    of: Entity,
    from: &Transform,
    velocity: Vec3,
    shape: &Shape,
) -> impl Bundle {
    let mut at = from.transform_point(Vec3::new(0.0, RACK, BEHIND));
    at.y = at.y.max(shape.0.height(at.x, at.z));
    let velocity = (velocity * KEEPS - bike::heading(from) * BACKWARDS).with_y(0.0);
    (
        Name::new("Fell from the rack"),
        Pile(vec![piece]),
        Fallen { piece, of, velocity },
        Transform::from_translation(at).with_rotation(from.rotation),
        Visibility::default(),
    )
}

/// It falls, and slides along the road for a moment.
pub(super) fn tumble(
    time: Res<Time>,
    shape: Res<Shape>,
    mut fallen: Query<(&mut Fallen, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (mut thing, mut place) in &mut fallen {
        if thing.velocity == Vec3::ZERO {
            continue;
        }
        let along = thing.velocity.with_y(0.0);
        let next = place.translation + thing.velocity * seconds;
        let ground = shape.0.height(next.x, next.z);
        if next.y > ground {
            place.translation = next;
            thing.velocity.y -= GRAVITY * seconds;
        } else {
            place.translation = next.with_y(ground);
            let slower = (along.length() - RUBS * seconds).max(0.0);
            thing.velocity = along.normalize_or_zero() * slower;
        }
        let turned = bike::heading(&place);
        place.rotation = bike::looking(turned.xz());
    }
}

/// The client is off the bike, and so are their things: behind it, where the driver just rode.
pub(super) fn set_down(
    gone: On<Remove<Moves>>,
    mut commands: Commands,
    movers: Query<&Moves>,
    shape: Option<Res<Shape>>,
    bikes: Query<(&Transform, Option<&Fitted>), With<Bike>>,
) {
    let (Ok(moves), Ok((bike, fitted)), Some(shape)) =
        (movers.get(gone.entity), bikes.single(), shape)
    else {
        return;
    };
    if moves.on_the_rack.is_empty() {
        return;
    }
    let mut at =
        bike.translation - bike::heading(bike) * (SET_DOWN + bike::kind_of(fitted).longer());
    at.y = shape.0.height(at.x, at.z);
    commands.spawn((
        Name::new("Things of someone who moved"),
        Pile(moves.on_the_rack.clone()),
        AtHome,
        Transform::from_translation(at).with_rotation(bike::looking(bike::heading(bike).xz())),
        Visibility::default(),
    ));
}

type Left = (Entity, &'static Transform, Option<&'static Fallen>);
type OnTheGround = (Or<(With<Fallen>, With<AtHome>)>, Without<Bike>);

/// Nobody sees the things on the road vanish. Nothing comes along to another map.
pub(super) fn forget(
    mut commands: Commands,
    town: Res<Town>,
    bike: Single<&Transform, With<Bike>>,
    movers: Query<(), With<Moves>>,
    left: Query<Left, OnTheGround>,
) {
    for (entity, place, fallen) in &left {
        let is_wanted = fallen.is_some_and(|thing| movers.contains(thing.of));
        let away = place.translation - bike.translation;
        let is_behind = away.dot(bike::heading(&bike)) < 0.0;
        let is_far = is_behind && away.length() > OUT_OF_MIND;
        if !is_wanted && (is_far || town.is_changed()) {
            commands.entity(entity).despawn();
        }
    }
}

/// A wide load touches what the bike alone would pass, and so does the end of a long bike or the cabin of a
/// tricycle.
pub(super) fn widen(
    mut commands: Commands,
    bike: Single<(Entity, &Fitted), With<Bike>>,
    movers: Query<&Moves>,
    mut now: Local<(Option<f32>, BikeKind)>,
) {
    let wide = |moves: &Moves| {
        let widest = moves.on_the_rack.iter().map(|piece| piece.half_width());
        widest.fold(0.0, f32::max)
    };
    let (bike, fitted) = *bike;
    let kind = fitted.0.rides();
    let load = movers.iter().next().map(wide).filter(|&half| 2.0 * half > bike::SIZE.x);
    // Nothing sticks out of a box.
    let load = load.filter(|_| !kind.has_a_box());
    let next = (load, kind);
    if *now != next {
        *now = next;
        let width = load.map_or(0.0, |half| 2.0 * half);
        let collider: Collider = bike::collider_with_a_load(width, BEHIND, kind);
        commands.entity(bike).insert(collider);
    }
}
