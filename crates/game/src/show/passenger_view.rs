//! The models of the passengers: they wave at the side of the street, sit behind the driver, and run
//! away.
//!
//! Until a model is loaded, and when it is missing, a box stands in for them.

use std::f32::consts::PI;

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bike::Bike,
    bike_motion::{self, Moving},
    bike_view::BETWEEN_THE_AXLES,
    client::{self, Client, Passenger},
    drenched::Drenched,
    duck::bent_on_the_bike,
    riders::Waving,
    runaway::{Flees, Runner},
    runaway_view::{lean, leans},
    second_client::Seat,
    walking::{
        CATCH_BREATH, DrawnNear, Going, Model, Models, RIDE, Shown, StandIn, Standing, looking,
    },
    way_home::WalksHome,
};

/// How far the origin of a passenger is behind that of the model of the bike, in metres:
/// `docs/reference/recipes.md` of `benskin-assets` says so.
pub(crate) const BEHIND: f32 = 0.60;
/// How far the back is bent at the end of the clip, in radians, and how long the clip is, in seconds.
const BENT: f32 = 0.314;
const LASTS: f32 = 1.0 / 3.0;
/// The lowest part of the back.
const SPINE: &str = "mixamorig:Spine";
/// On the lowest tier, people who wait farther than this stay boxes, in metres. The herd, the driver
/// and his client already take most of the triangles.
const WAITS_NEAR: f32 = 15.0;

/// A client whose model sits on the bike, in place of the box.
#[derive(Component, Debug, Default)]
pub struct Sits(Option<Body>);

impl Sits {
    /// The model, once it is there.
    pub(crate) fn model(&self) -> Option<Entity> {
        self.0.map(|body| body.model)
    }
}

/// What moves in the model.
#[derive(Debug, Clone, Copy)]
struct Body {
    model: Entity,
    player: Entity,
    ride: AnimationNodeIndex,
    spine: Option<Entity>,
}

/// Someone who waits and moves faster than this walks to a bike, in metres per second.
const WALKS_FROM: f32 = 0.3;

/// The passenger whose model this body has.
#[derive(Component, PartialEq)]
struct Dressed(Passenger);

/// Shows the passengers. It needs `WalkingPlugin`.
pub struct PassengerViewPlugin;

impl Plugin for PassengerViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                dress_those_on_foot,
                look_around,
                (dress_clients, take_the_seat, leave_the_box).chain(),
            ),
        )
        .add_systems(
            PostUpdate,
            (sit, lean_out)
                .chain()
                .after(bike_motion::move_the_people)
                .after(lean)
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        );
    }
}

type OnFoot = Or<(With<Waving>, With<Runner>, With<WalksHome>)>;
type WhoIsThere =
    (Entity, &'static Passenger, Option<&'static Dressed>, Has<Runner>, &'static Children);

type AModel = (With<Model>, Without<Passenger>);

/// Whoever waits, runs or walks home, and also whoever waits there next.
fn dress_those_on_foot(
    mut commands: Commands,
    models: Res<Models>,
    people: Query<WhoIsThere, OnFoot>,
    old: Query<(), With<Model>>,
    mut fallen: Query<(&Shown, &mut Transform), AModel>,
    mut players: Query<&mut AnimationPlayer>,
    mut boxes: Query<&mut Visibility, With<StandIn>>,
) {
    for (entity, &who, dressed, runs, children) in &people {
        let model = Model::Passenger(who);
        if dressed == Some(&Dressed(who)) || !models.ask_for(model) {
            continue;
        }
        let on_the_ground = Transform::from_xyz(0.0, -client::SIZE.y / 2.0, 0.0);
        let on_the_ground = on_the_ground.with_rotation(model.ahead());
        // Whoever fell off the bike has the model that sat on it.
        let sat = children.iter().find(|_| dressed.is_none());
        if let Some((shown, mut place)) = sat.and_then(|it| fallen.get_mut(it).ok()) {
            *place = on_the_ground;
            if let Some(mut player) = shown.player.and_then(|it| players.get_mut(it).ok()) {
                player.stop_all();
            }
            commands.entity(entity).insert((Dressed(who), Going::default(), DrawnNear(WAITS_NEAR)));
            continue;
        }
        for &child in children {
            if old.contains(child) {
                commands.entity(child).despawn();
            } else if let Ok(mut look) = boxes.get_mut(child) {
                look.set_if_neq(Visibility::Hidden);
            }
        }
        let shown = (model, on_the_ground);
        let mut body = commands.entity(entity);
        body.insert((Dressed(who), Going::default()));
        if runs {
            body.with_child((shown, Standing(CATCH_BREATH)));
        } else {
            body.insert(DrawnNear(WAITS_NEAR)).with_child(shown);
        }
    }
}

type WhereTheyGo =
    (&'static Transform, &'static Going, Option<&'static Waving>, Option<&'static WalksHome>);
type OfSomeoneOnFoot = (&'static Model, &'static ChildOf, &'static mut Transform);

/// Whoever waits looks at the player, and the others look where they go.
pub(crate) fn look_around(
    bike: Query<&Transform, With<Bike>>,
    people: Query<WhereTheyGo, (OnFoot, Without<Bike>)>,
    mut models: Query<OfSomeoneOnFoot, (Without<Going>, Without<Bike>)>,
) {
    for (model, body, mut place) in &mut models {
        let Ok((there, going, waits, home)) = people.get(body.parent()) else { continue };
        let turned = if waits.is_some_and(Waving::waits) && going.speed < WALKS_FROM {
            let to_the_bike = |bike: &Transform| (bike.translation - there.translation).xz();
            bike.iter().next().map(|bike| looking(to_the_bike(bike)))
        } else {
            let first = || home.map(|home| looking(home.first_way()));
            going.heading().or_else(first)
        };
        if let Some(turned) = turned {
            place.rotation = turned * model.ahead();
        }
    }
}

type WithoutAModel = (With<Client>, Without<Sits>);

fn dress_clients(
    mut commands: Commands,
    models: Res<Models>,
    clients: Query<(Entity, &Passenger), WithoutAModel>,
) {
    for (client, &who) in &clients {
        let model = Model::Passenger(who);
        if models.ask_for(model) {
            commands
                .entity(client)
                .insert((Sits::default(), Visibility::default()))
                .with_child((model, Transform::default()));
        }
    }
}

/// Finds what moves in a model that just came.
fn take_the_seat(
    models: Res<Models>,
    mut clients: Query<&mut Sits>,
    shown: Query<(Entity, &Model, &ChildOf, &Shown), Added<Shown>>,
    mut players: Query<&mut AnimationPlayer>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, &kind, client, shown) in &shown {
        let Ok(mut sits) = clients.get_mut(client.parent()) else { continue };
        let (Some(player), Some(ride)) = (shown.player, models.movement(kind, RIDE)) else {
            error!("{} has no clip {RIDE}: the passenger stands on the bike", kind.name());
            continue;
        };
        if let Ok(mut player) = players.get_mut(player) {
            // The brakes move the clip, and not the time.
            player.play(ride).set_speed(0.0);
        }
        let spine = children
            .iter_descendants(model)
            .find(|&part| names.get(part).is_ok_and(|name| name.as_str() == SPINE));
        sits.0 = Some(Body { model, player, ride, spine });
    }
}

type StillABox = (With<Sits>, With<Mesh3d>);

fn leave_the_box(mut commands: Commands, clients: Query<Entity, StillABox>) {
    for client in &clients {
        commands.entity(client).remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>();
    }
}

/// The model bends by itself, so it does not follow the box, which turns as one block.
pub(crate) fn sit(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    clients: Query<(&Sits, &Seat, &Transform, &ChildOf, Option<&Drenched>)>,
    mut models: Query<&mut Transform, Without<Sits>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (sits, seat, client, bike, drenched) in &clients {
        let (Some(body), Ok(moving)) = (&sits.0, bikes.get(bike.parent())) else { continue };
        let pose = moving.shown(time.overstep_fraction());
        // They look towards `+z` in their file, and the bike towards `-z`.
        let seat = Transform::from_xyz(
            seat.aside(),
            pose.hop,
            BEHIND + seat.of_the_model() - BETWEEN_THE_AXLES,
        )
        .with_rotation(Quat::from_rotation_y(PI));
        if let Ok(mut model) = models.get_mut(body.model) {
            let on_the_bike = pose.look() * seat;
            let back = client.rotation.inverse();
            *model =
                Transform::from_translation(back * (on_the_bike.translation - client.translation))
                    .with_rotation(back * on_the_bike.rotation);
        }
        if let Ok(mut player) = players.get_mut(body.player)
            && let Some(clip) = player.animation_mut(body.ride)
        {
            let bent = (pose.sway / BENT).clamp(0.0, 1.0);
            clip.seek_to(bent.max(bent_on_the_bike(drenched)) * LASTS);
        }
    }
}

/// Whoever is about to jump bends their back to the side. Their legs stay on the bike.
pub(crate) fn lean_out(
    time: Res<Time>,
    clients: Query<(&Sits, &Flees)>,
    parents: Query<&ChildOf>,
    mut parts: Query<&mut Transform>,
) {
    for (sits, flees) in &clients {
        let Some(Body { model, spine: Some(spine), .. }) = sits.0 else { continue };
        let Some(angle) = leans(flees, &time) else { continue };
        // The turn of what holds the spine, seen from the model.
        let holder = parents
            .iter_ancestors(spine)
            .take_while(|&part| part != model)
            .filter_map(|part| parts.get(part).ok())
            .fold(Quat::IDENTITY, |turn, part| part.rotation * turn);
        // The model looks backwards on the bike, so its `z` is the other way.
        let aside = holder.inverse() * Quat::from_rotation_z(-angle) * holder;
        if let Ok(mut spine) = parts.get_mut(spine) {
            spine.rotation = aside * spine.rotation;
        }
    }
}
