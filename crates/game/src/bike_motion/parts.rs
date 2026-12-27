//! The parts of the bike that move, and the people who move with it.

use bevy::prelude::*;

use super::Moving;
use crate::{
    bike,
    bike_view::{BikeLook, HasParts, Seated},
    client::{self, Client},
    second_client::Seat,
};

/// A part that moves, of the model or of the boxes.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct MovingPart {
    pub(super) part: Part,
    pub(super) rest: Transform,
    /// How far the part slides along what holds it to go up by one metre: the fork is tilted.
    pub(super) slide: f32,
    /// The way to the back of the bike, seen from what holds the part.
    pub(super) back: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// It also holds the fork, the front wheel and the front mudguard.
    Handlebar,
    /// The front wheel.
    Wheel,
    RearWheel,
    /// It slides with the wheel and does not turn: the lower half of the fork.
    Slider,
    /// It slides with the wheel, unless [the bike holds it](super::Frame::mudguard_slides).
    Mudguard,
    /// It holds the rear axle, and turns where the frame holds it.
    Swingarm,
    /// A spring between the frame and the swingarm: its `y` is its length.
    Shock,
    Stand,
}

impl Part {
    fn named(name: &str) -> Option<Self> {
        match name {
            "handlebar" => Some(Self::Handlebar),
            "wheel_front" => Some(Self::Wheel),
            "wheel_rear" => Some(Self::RearWheel),
            "fork_lower" | "brake_front" => Some(Self::Slider),
            "mudguard_front" => Some(Self::Mudguard),
            "swingarm" => Some(Self::Swingarm),
            "shock_left" | "shock_right" => Some(Self::Shock),
            "stand" => Some(Self::Stand),
            _ => None,
        }
    }
}

impl MovingPart {
    /// Where the part is at rest, inside what holds it.
    pub(crate) fn rest(&self) -> Transform {
        self.rest
    }
}

/// A part that a model does not have simply does not move.
pub(super) fn find_the_parts(
    mut commands: Commands,
    looks: Query<Entity, Added<HasParts>>,
    children: Query<&Children>,
    parts: Query<(&Name, &Transform, &ChildOf)>,
    holders: Query<&Transform>,
    parents: Query<&ChildOf>,
) {
    for look in &looks {
        for entity in children.iter_descendants(look) {
            let Ok((name, &rest, holder)) = parts.get(entity) else { continue };
            let Some(part) = Part::named(name) else { continue };
            let up = holders.get(holder.parent()).map_or(1.0, |holder| holder.up().y);
            // The model looks towards `-x`.
            let turned = parents
                .iter_ancestors(entity)
                .take_while(|&it| it != look)
                .filter_map(|it| parts.get(it).ok())
                .fold(Quat::IDENTITY, |turned, (_, it, _)| it.rotation * turned);
            let back = turned.inverse() * Vec3::X;
            commands.entity(entity).insert(MovingPart { part, rest, slide: up.recip(), back });
        }
    }
}

/// Someone who just got on, or who moved on the seat.
type Squeezed = (With<Client>, Changed<Seat>);

pub(super) fn seat_the_clients(mut commands: Commands, clients: Query<(Entity, &Seat), Squeezed>) {
    for (client, seat) in &clients {
        let seat = seat.middle() + Vec3::Y * (bike::SIZE.y - client::SIZE.y) / 2.0;
        commands.entity(client).insert(Seated { seat, height: client::SIZE.y });
    }
}

pub(super) fn lean(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    mut looks: Query<(&mut Transform, &ChildOf), With<BikeLook>>,
) {
    for (mut look, bike) in &mut looks {
        let Ok(moving) = bikes.get(bike.parent()) else { continue };
        *look = moving.shown(time.overstep_fraction()).look();
    }
}

pub(crate) fn move_the_people(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    mut people: Query<(&mut Transform, &Seated, &ChildOf)>,
) {
    for (mut person, seated, bike) in &mut people {
        let Ok(moving) = bikes.get(bike.parent()) else { continue };
        *person = moving.shown(time.overstep_fraction()).person(*seated);
    }
}

pub(crate) fn move_the_parts(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    holders: Query<&ChildOf>,
    mut parts: Query<(Entity, &MovingPart, &mut Transform)>,
) {
    for (entity, part, mut place) in &mut parts {
        let bike = holders.iter_ancestors(entity).find_map(|holder| bikes.get(holder).ok());
        let Some(moving) = bike else { continue };
        *place = moving.shown(time.overstep_fraction()).part(part);
    }
}
