//! People who got off the bike walk to the nearest door and go inside. The player never sees one of
//! them vanish in the street. Their way is in `benskin_sim::way_home`.

use benskin_sim::{
    lying::Lying,
    map::Area,
    slip,
    way_home::{Door, Walk, Ways},
};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    client::{self, Passenger},
    floored::Floored,
    footing::Footing,
    ground::{Shape, Town},
    knock::Knocked,
    noise::Hears,
    parts, purse, rides,
    runaway::{self, Runner},
    standing,
    stir::Wades,
    town_look::Look,
    travel::{MapStage, OnEachMap},
    walking::Model,
};

/// From the middle of the bike to where someone gets off beside it, in metres.
const BESIDE: f32 = 0.8;
/// How fast someone walks when nobody knows who it is, in metres per second.
const WALKING: f32 = 1.4;
/// Someone behind the camera is gone once they are this far from the bike, in metres.
const OUT_OF_MIND: f32 = 45.0;
/// Share of the speed of the bike that a client keeps who falls off it, and the most, in metres per
/// second: the back of the driver holds them.
const FLIES_ON: f32 = 0.4;
const FASTEST: f32 = 3.5;
/// How fast they fall to the side where they will stand, in metres per second.
const ASIDE: f32 = 1.4;

/// A client got off the bike, after they paid or because of the ride.
#[derive(Message, Debug, Clone, Copy)]
pub struct GotOff {
    /// The client who sat on the bike.
    pub client: Entity,
    /// Who it is.
    pub who: Option<Passenger>,
    /// Where they want to go, as `x` and `z`. Without one, they go to the nearest door.
    pub to: Option<Vec2>,
}

/// Someone who was on the bike and now walks home.
#[derive(Component, Debug)]
#[require(Wades = Wades::PERSON)]
pub struct WalksHome {
    walk: Walk,
    /// In metres per second.
    speed: f32,
    /// Who they were on the bike.
    client: Entity,
}

impl WalksHome {
    /// The client that they were on the bike.
    #[must_use]
    pub fn client(&self) -> Entity {
        self.client
    }
}

/// The doors of the town, and the ways to them.
#[derive(Resource)]
pub(crate) struct WaysHome(Ways);

impl WaysHome {
    /// All the ways of the town.
    pub(crate) fn ways(&self) -> &Ways {
        &self.0
    }

    /// The way from the best of the places `from` to the door nearest to `near`.
    pub(crate) fn walk(
        &self,
        from: &[Vec3],
        near: Vec2,
        who: Option<Passenger>,
        client: Entity,
    ) -> Option<WalksHome> {
        let from: Vec<_> = from.iter().map(|at| (at.x, at.z)).collect();
        let walk = self.0.home(&from, near.into())?;
        let speed = who.and_then(|who| Model::Passenger(who).walking());
        Some(WalksHome { walk, speed: speed.map_or(WALKING, |walks| walks.1), client })
    }
}

/// Lets people walk home.
pub struct WayHomePlugin;

impl Plugin for WayHomePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GotOff>().on_each_map(MapStage::Before, || find_the_doors).add_systems(
            FixedUpdate,
            (set_down, go_home)
                .chain()
                .after(client::get_off)
                .after(rides::arrive)
                .after(runaway::run),
        );
    }
}

pub(crate) fn find_the_doors(mut commands: Commands, town: Res<Town>, shape: Res<Shape>) {
    let doors = town.0.buildings().into_iter().filter_map(|building| {
        let look = Look::of(building.kind, building.variant);
        let door = Door::of(&building, look.door())?;
        let Some(stairs) = look.stairs() else { return Some(door) };
        let foot = standing::building(&building, &shape).translation.y;
        let floors: Vec<_> = stairs.iter().map(|up| foot + up).collect();
        Some(door.up_stairs(&floors, |(x, z)| shape.0.height(x, z)))
    });
    let around = |at, size: Vec3| Area::around(at, (size.x / 2.0, size.z / 2.0));
    let kiosk = town.0.kiosk.map(|at| around(at, purse::KIOSK_SIZE));
    let workshop = town.0.workshop.map(|at| around(at, parts::WORKSHOP_SIZE));
    let others: Vec<_> = kiosk.into_iter().chain(workshop).collect();
    commands.insert_resource(WaysHome(Ways::of(&town.0, doors.collect(), &others)));
}

pub(crate) fn set_down(
    mut commands: Commands,
    ways: Res<WaysHome>,
    shape: Res<Shape>,
    bike: Single<(&Transform, Option<&Knocked>), With<Bike>>,
    bodies: Query<&Children>,
    models: Query<(), With<Model>>,
    mut got_off: MessageReader<GotOff>,
) {
    let (bike, knocked) = *bike;
    for &GotOff { client, who, to } in got_off.read() {
        let seat = client::seat();
        let sides = [-BESIDE, BESIDE].map(|x| bike.transform_point(seat.with_x(x)));
        let near = to.unwrap_or(bike.translation.xz());
        let falls = knocked.filter(|it| it.throws());
        let Some(home) = ways.walk(&sides, near, who, client) else {
            commands.entity(client).try_despawn();
            continue;
        };
        let place = stands(&home.walk, &shape);
        let mut person =
            commands.spawn((Name::new("Walks home"), home, place, Visibility::default()));
        if let Some(who) = who {
            person.insert(who);
        }
        if let Some(knocked) = falls {
            let aside = (place.translation - bike.translation).with_y(0.0).normalize_or_zero();
            let came = knocked.came.with_y(0.0) * FLIES_ON;
            let thrown = came.clamp_length_max(FASTEST) + aside * ASIDE;
            let lying = Lying::person((7.0 * came.length()).fract());
            person.insert(Floored { seconds: knocked.seconds, thrown, lying });
            // The same model falls, so nobody sees it change.
            let body = bodies.get(client).into_iter().flatten().copied();
            person.add_children(&body.filter(|it| models.contains(*it)).collect::<Vec<_>>());
        }
        commands.entity(client).try_despawn();
    }
}

/// The middle of the body of someone who walks.
fn stands(walk: &Walk, shape: &Shape) -> Transform {
    let (x, z) = walk.place();
    let ground = shape.0.height(x, z);
    // The hill may cover the lowest steps.
    let feet = walk.floor().map_or(ground, |floor| floor.max(ground));
    Transform::from_xyz(x, feet + client::SIZE.y / 2.0, z)
}

type NotTheBike = (Without<Bike>, Without<Runner>);
type Walker = (
    Entity,
    &'static mut WalksHome,
    &'static mut Transform,
    Option<&'static mut Floored>,
    Option<&'static Hears>,
);

pub(crate) fn go_home(
    mut commands: Commands,
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    bike: Single<&Transform, With<Bike>>,
    eyes: Query<&GlobalTransform, crate::mirror::Eye>,
    mut people: Query<Walker, NotTheBike>,
) {
    let ground = footing.now();
    for (entity, mut home, mut place, floored, hears) in &mut people {
        if let Some(mut floored) = floored {
            floored.seconds += time.delta_secs();
            if !floored.is_over() {
                continue;
            }
            commands.entity(entity).remove::<Floored>();
        }
        // A noise makes them stop, or run.
        let pace = hears.map_or(1.0, |hears| hears.0.pace());
        let careful = slip::on_foot(ground.grip(place.translation));
        let metres = home.speed * careful * pace * time.delta_secs();
        let is_inside = home.walk.go(metres);
        *place = stands(&home.walk, &shape);
        let is_far = place.translation.distance(bike.translation) > OUT_OF_MIND;
        let is_seen =
            |eye: &GlobalTransform| eye.forward().dot(place.translation - eye.translation()) > 0.0;
        if is_inside || (is_far && !eyes.iter().any(is_seen)) {
            commands.entity(entity).despawn();
        }
    }
}
