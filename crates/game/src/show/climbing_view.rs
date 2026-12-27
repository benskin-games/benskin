//! What the player sees when the driver or a client gets on the bike, or off it.
//!
//! No clip shows this. The one on the seat is drawn, and their bones go between the pose of the seat
//! and the one of their model on foot, which nobody sees meanwhile. So the movement starts and ends
//! exactly as the others look, for every person, with no change to a model.

mod body;
mod boxed;
mod cabin;
mod leg;
mod moves;

use benskin_sim::climb::Room;
use bevy::{
    camera::visibility::VisibilitySystems, ecs::system::SystemParam, prelude::*,
    transform::TransformSystems,
};

use self::{
    body::Body,
    boxed::climb_in,
    cabin::step_in,
    moves::{Way, climb},
};
use crate::{
    bike::{Bike, Fitted},
    bike_view::Driver,
    cabin::sit_down,
    client::{Client, Passenger},
    climbing::Climbs,
    foot_down::put_down,
    passenger_view::{lean_out, sit},
    second_client::Seat,
    walking::{Going, Keeps, Model},
    way_home::WalksHome,
};

/// The shoulder of the driver, seen from the middle of the bike: a client holds on to it.
const SHOULDER: Vec3 = Vec3::new(0.2, 0.86, 0.3);
/// Someone who goes this fast needs their first step no more, in metres per second.
const WALKS: f32 = 0.1;

/// Shows people who get on and off. It needs `DriverViewPlugin`, `PassengerViewPlugin` and
/// `WalkingPlugin`.
pub struct ClimbingViewPlugin;

impl Plugin for ClimbingViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, stop_in_the_first_step)
            .add_systems(
                PostUpdate,
                // After every other system gave its look to a client who is new.
                hide_who_still_comes.before(VisibilitySystems::VisibilityPropagate),
            )
            .add_systems(
                PostUpdate,
                move_the_bones
                    .after(put_down)
                    .after(sit)
                    .after(lean_out)
                    .after(sit_down)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// For the rules a client sits as soon as the bike stopped. The player sees them walk there first.
fn hide_who_still_comes(
    climbers: Query<&Climbs>,
    mut clients: Query<(Entity, &mut Visibility), With<Client>>,
) {
    for (client, mut look) in &mut clients {
        let comes = |it: &Climbs| it.seat == client && it.share().is_none();
        let wanted =
            if climbers.iter().any(comes) { Visibility::Hidden } else { Visibility::Inherited };
        look.set_if_neq(wanted);
    }
}

/// Whoever gets off arrives in the first moment of their walk, and goes on from there.
fn stop_in_the_first_step(
    mut commands: Commands,
    people: Query<(&Children, &Going, Has<Climbs>), With<WalksHome>>,
    models: Query<(&Model, Option<&Keeps>)>,
) {
    for (children, going, gets_off) in &people {
        for &child in children {
            let Ok((model, keeps)) = models.get(child) else { continue };
            let Some((clip, _)) = model.walking() else { continue };
            if gets_off && keeps.is_none() {
                commands.entity(child).insert(Keeps { clip, at: Some(0.0) });
            } else if !gets_off && going.speed > WALKS && keeps.is_some_and(|it| it.clip == clip) {
                commands.entity(child).remove::<Keeps>();
            }
        }
    }
}

/// Someone on the bike: the seat of a client, and who that client is.
type Sitter = (Entity, Option<Seat>, Option<Passenger>);
/// The one on the seat, and where they sit.
type OnTheSeat = (Entity, &'static ChildOf, Option<&'static Seat>, Option<&'static Passenger>);
type HasASeat = Or<(With<Driver>, With<Seat>)>;

#[derive(SystemParam)]
pub(crate) struct People<'w, 's> {
    names: Query<'w, 's, &'static Name>,
    children: Query<'w, 's, &'static Children>,
    parents: Query<'w, 's, &'static ChildOf>,
    models: Query<'w, 's, (), With<Model>>,
    seated: Query<'w, 's, OnTheSeat, HasASeat>,
}

impl People<'_, '_> {
    /// Who sits there. The driver sits on the bike itself.
    fn on(&self, seat: Entity) -> Option<Sitter> {
        let (who, _, seat, passenger) = self
            .seated
            .iter()
            .find(|it| it.0 == seat || (it.2.is_none() && it.1.parent() == seat))?;
        Some((who, seat.copied(), passenger.copied()))
    }

    /// Whether someone sits behind this seat. Everyone sits behind the driver.
    fn has_someone_behind(&self, seat: Option<Seat>) -> bool {
        let behind = seat.map(Seat::behind);
        let mut others = self.seated.iter().filter_map(|it| it.2);
        others.any(|other| behind.is_none_or(|behind| other.behind() > behind))
    }
}

pub(crate) fn move_the_bones(
    people: People,
    bike: Single<(Entity, &Fitted), With<Bike>>,
    climbers: Query<(Entity, &Climbs)>,
    mut places: Query<&mut Transform>,
) {
    let (bike, fitted) = *bike;
    let kind = fitted.0.rides();
    let door = Room::of(kind).door;
    for (walker, climbs) in &climbers {
        let Some(share) = climbs.share() else { continue };
        let Some((who, seat, passenger)) = people.on(climbs.seat) else { continue };
        let (Ok(bike), Ok(here), Ok(there)) =
            (places.get(bike), places.get(who), places.get(walker))
        else {
            continue;
        };
        let from_the_bike = Transform::from_matrix(bike.to_matrix().inverse() * there.to_matrix());
        let find = |top: Entity, holder: Transform| {
            Body::find(top, holder, &people.names, &people.children, &people.parents, &places)
        };
        let on_foot = people.children.get(walker).ok().and_then(|children| {
            let model = children.iter().find(|&it| people.models.contains(it))?;
            find(model, from_the_bike * *places.get(model).ok()?)
        });
        // Until both models are there, they sit, or their box does.
        let (Some(seated), Some(on_foot)) = (find(who, *here), on_foot) else { continue };
        let side = climbs.climb.side().sign();
        let has_free_hands = passenger.is_some_and(|who| Model::Passenger(who).has_free_hands());
        let way = Way {
            side,
            in_front: people.has_someone_behind(seat),
            holds: has_free_hands.then(|| Vec3::new(side * SHOULDER.x, SHOULDER.y, SHOULDER.z)),
            drives: passenger.is_none(),
        };
        let body = match door {
            Some(_) if way.drives && kind.has_a_box() => climb(&seated, &on_foot, way, share),
            Some(door) if kind.has_a_box() => climb_in(&seated, &on_foot, side, door, share),
            // The driver has a door of his own, beside him.
            Some(door) => {
                step_in(&seated, &on_foot, side, if way.drives { 0.0 } else { door }, share)
            }
            None => climb(&seated, &on_foot, way, share),
        };
        let Some(body) = body else { continue };
        let moved: Vec<_> = body.places().collect();
        for (bone, moved) in moved {
            if let Ok(mut place) = places.get_mut(bone) {
                *place = moved;
            }
        }
    }
}
