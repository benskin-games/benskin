//! People who got off the bike walk to the nearest door and go inside. The player never sees one of
//! them vanish in the street. Their way is in `benskin_sim::way_home`.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    climb::{BESIDE, Room, Side},
    floors::Floors,
    lying::Lying,
    map::{Area, Lot},
    slip,
    way_home::{Door, Walk, Ways, takes},
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{Bike, Fitted},
    bystanders::{Astray, Bystander},
    cars::Car,
    client::{self, Passenger},
    climbing::Climbs,
    drenched::Drenched,
    floor::{Floor, Raised},
    floored::Floored,
    footing::Footing,
    ground::{Shape, Town},
    knock::Knocked,
    noise::Hears,
    parts, purse, rides,
    runaway::{self, Runner},
    second_client::Seat,
    soiled::Soiled,
    standing,
    stir::Wades,
    town_look::Look,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    walking::Model,
};

/// A bike slower than this stands, in metres per second.
const STANDS: f32 = 0.6;
/// How fast someone walks when nobody knows who it is, in metres per second.
pub(crate) const WALKING: f32 = 1.4;
/// Someone behind the camera is gone once they are this far from the bike, in metres.
const OUT_OF_MIND: f32 = 45.0;
/// Share of the speed of the bike that a client keeps who falls off it, and the most, in metres per
/// second: the back of the driver holds them.
const FLIES_ON: f32 = 0.4;
const FASTEST: f32 = 3.5;
/// How fast they fall to the side where they will stand, in metres per second.
const ASIDE: f32 = 1.4;
/// A car slower than this stands: people walk around it. They wait for a faster one, in metres per
/// second.
const CAR_STANDS: f32 = 0.3;
/// Someone looks for another way so many seconds after the last time, at the earliest.
const LOOKS_AGAIN: f32 = 1.0;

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
    /// They go to the door nearest to here.
    near: Vec2,
    /// For so many seconds, they keep to their way.
    keeps_on: f32,
}

impl WalksHome {
    fn is_at(&self, place: Vec3) -> bool {
        Vec2::from(self.walk.place()).distance(place.xz()) < BESIDE
    }

    /// The way they go first, seen from above.
    pub(crate) fn first_way(&self) -> Vec2 {
        let mut ahead = self.walk.clone();
        ahead.go(0.3);
        Vec2::from(ahead.place()) - Vec2::from(self.walk.place())
    }

    /// The client that they were on the bike.
    #[must_use]
    pub fn client(&self) -> Entity {
        self.client
    }
}

/// The cars that drive in the town now, for someone on foot.
#[derive(SystemParam)]
pub(crate) struct Traffic<'w, 's>(
    Query<'w, 's, (&'static Transform, &'static Car), Without<WalksHome>>,
);

impl Traffic<'_, '_> {
    /// The ground that the cars take which stand, and the ground of those that drive.
    fn stands_and_drives(&self) -> (Vec<Lot>, Vec<Lot>) {
        let there = self.0.iter().filter(|(_, car)| car.is_here());
        let (stand, drive): (Vec<_>, Vec<_>) = there.partition(|(_, car)| car.speed() < CAR_STANDS);
        let lots = |cars: Vec<(&Transform, &Car)>| {
            let lot = |(place, car): (&Transform, &Car)| {
                let (at, half) = (place.translation.xz(), car.half());
                let towards = (place.rotation * Vec3::Z).xz().normalize_or(Vec2::Y);
                takes(at.into(), (half.y, half.x), towards.into(), car.speed())
            };
            cars.into_iter().map(lot).collect()
        };
        (lots(stand), lots(drive))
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
        vehicles: &[Lot],
    ) -> Option<WalksHome> {
        let from: Vec<_> = from.iter().map(|at| (at.x, at.z)).collect();
        let walk = self.0.home_past(&from, near.into(), vehicles)?;
        Some(WalksHome { walk, speed: walking_speed(who), client, near, keeps_on: 0.0 })
    }
}

/// How fast this client walks, in metres per second.
pub(crate) fn walking_speed(who: Option<Passenger>) -> f32 {
    who.and_then(|who| Model::Passenger(who).walking()).map_or(WALKING, |walks| walks.1)
}

/// Lets people walk home.
pub struct WayHomePlugin;

impl Plugin for WayHomePlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Doors>().on_each_map(MapStage::Before, || find_the_doors);
        app.add_message::<GotOff>().add_systems(
            FixedUpdate,
            (set_down, go_home)
                .chain()
                .after(client::get_off)
                .after(rides::arrive)
                .after(runaway::run),
        );
    }
}

/// The doors of a town, the ways to them, and what is raised in front of them.
struct Doors(WaysHome, Raised);

impl OfAMap for Doors {
    fn of(town: &Town, shape: &Shape) -> Self {
        Self(ways(town), raised(town, shape))
    }
}

pub(crate) fn find_the_doors(mut commands: Commands, map: ThisMap) {
    let Doors(ways, raised) = map.part();
    commands.insert_resource(ways);
    commands.insert_resource(raised);
}

fn ways(town: &Town) -> WaysHome {
    let doors = town.0.shown().buildings().into_iter().filter_map(|building| {
        Door::of(&building, Look::of(building.kind, building.variant).door())
    });
    let around = |at, size: Vec3| Area::around(at, (size.x / 2.0, size.z / 2.0));
    let kiosk = town.0.kiosk.map(|at| around(at, purse::KIOSK_SIZE));
    let workshop = town.0.workshop.map(|at| around(at, parts::WORKSHOP_SIZE));
    let others: Vec<_> = kiosk.into_iter().chain(workshop).collect();
    WaysHome(Ways::of(town.0.shown(), doors.collect(), &others))
}

pub(crate) fn set_down(
    mut commands: Commands,
    (ways, floor, traffic): (Res<WaysHome>, Floor, Traffic),
    bike: Single<(&Transform, &LinearVelocity, Option<&Knocked>, &Fitted), With<Bike>>,
    (seats, bodies, models): (Query<&Seat>, Query<&Children>, Query<(), With<Model>>),
    (soiled, drenched): (Query<&Soiled>, Query<&Drenched>),
    mut got_off: MessageReader<GotOff>,
) {
    let (bike, velocity, knocked, fitted) = *bike;
    let room = Room::of(fitted.0.rides());
    let falls = knocked.filter(|it| it.throws());
    let (mut cars, drive) = traffic.stands_and_drives();
    cars.extend(drive);
    for &GotOff { client, who, to } in got_off.read() {
        let behind = seats.get(client).map_or(0.0, |seat| seat.behind());
        let seat = client::seat() + Vec3::Z * behind;
        let seat = seat.with_z(room.door.unwrap_or(seat.z));
        let beside = |x: f32, z: f32| bike.transform_point(seat.with_x(x).with_z(z));
        let sides = [Side::Left, Side::Right].map(|side| side.sign() * room.beside);
        let sides = sides.map(|x| beside(x, seat.z));
        let near = to.unwrap_or(bike.translation.xz());
        let Some(mut home) = ways.walk(&sides, near, who, client, &cars) else {
            commands.entity(client).try_despawn();
            continue;
        };
        // Whoever has to get off on the other side walks around the back of the bike.
        if let Some(only) = who.and_then(Passenger::only_side) {
            let x = only.sign() * room.beside;
            let is_there = home.is_at(beside(x, seat.z));
            if !is_there {
                let around = [(x, seat.z), (x, room.around), (-x, room.around)];
                let around = around.map(|(x, z)| beside(x, z).xz().into());
                home.walk = home.walk.after(around);
            }
        }
        let place = floor.body(home.walk.place());
        let mut person =
            commands.spawn((Name::new("Walks home"), home, place, Visibility::default()));
        person.insert(Bystander { has_own_way: true });
        // The mud of the ride stays on their shoes, and the rain in their clothes.
        person.insert((
            soiled.get(client).copied().unwrap_or_default(),
            drenched.get(client).copied().unwrap_or_default(),
        ));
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
        } else if velocity.length() < STANDS && seats.contains(client) {
            let climbs =
                Climbs::client((client, who), behind, (bike, room), place.translation, true);
            person.insert((climbs, Visibility::Hidden));
            // They sit there until they are off.
            continue;
        }
        // Nobody takes their time on a bike that rides or falls.
        commands.entity(client).try_despawn();
    }
}

/// The verandas, the steps and the halls of the town.
pub(crate) fn raised(town: &Town, shape: &Shape) -> Raised {
    let mut floors = Floors::default();
    for building in town.0.buildings() {
        let slabs = Look::of(building.kind, building.variant).floor();
        if !slabs.is_empty() {
            floors.add(&building, standing::building(&building, shape).translation.y, slabs);
        }
    }
    Raised(floors)
}

type NotTheBike = (Without<Bike>, Without<Runner>, Without<Climbs>);
type Walker = (
    Entity,
    &'static mut WalksHome,
    &'static mut Transform,
    Option<&'static mut Floored>,
    Option<&'static Hears>,
);

pub(crate) fn go_home(
    mut commands: Commands,
    (time, floor, footing, ways): (Res<Time>, Floor, Footing, Res<WaysHome>),
    traffic: Traffic,
    bike: Single<&Transform, With<Bike>>,
    eyes: Query<&GlobalTransform, crate::mirror::Eye>,
    mut people: Query<Walker, (NotTheBike, Without<Astray>)>,
) {
    let ground = footing.now();
    if people.is_empty() {
        return;
    }
    let (stand, drive) = traffic.stands_and_drives();
    for (entity, mut home, mut place, floored, hears) in &mut people {
        if let Some(mut floored) = floored {
            floored.seconds += time.delta_secs();
            if !floored.is_over() {
                continue;
            }
            commands.entity(entity).remove::<Floored>();
        }
        home.keeps_on -= time.delta_secs();
        if home.walk.meets(&drive) {
            continue;
        }
        if home.keeps_on <= 0.0 && home.walk.meets(&stand) {
            home.keeps_on = LOOKS_AGAIN;
            let here = home.walk.place();
            if let Some(around) = ways.0.home_past(&[here], home.near.into(), &stand) {
                home.walk = around;
            }
        }
        // A noise makes them stop, or run.
        let pace = hears.map_or(1.0, |hears| hears.0.pace());
        let careful = slip::on_foot(ground.grip(place.translation));
        let metres = home.speed * careful * pace * time.delta_secs();
        let is_inside = home.walk.go(metres);
        *place = floor.body(home.walk.place());
        let is_far = place.translation.distance(bike.translation) > OUT_OF_MIND;
        let is_seen =
            |eye: &GlobalTransform| eye.forward().dot(place.translation - eye.translation()) > 0.0;
        if is_inside || (is_far && !eyes.iter().any(is_seen)) {
            commands.entity(entity).despawn();
        }
    }
}
