//! People and animals who cross the street. Their rule is in `benskin_sim::crossing`.
//!
//! They are not in `SimulationPlugin`: without this plugin, only the goats walk on the street.

use std::f32::consts::{FRAC_PI_2, PI};

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    crossing::{self as rule, Kind, Member, Party, Who, scare},
    lying::Lying,
};
use benskin_streaming::domain::near::Band;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Motorbike},
    cars::{self, Car},
    client::Client,
    floored::{Floored, FlooredPlugin, KnockedOver},
    footing::Footing,
    games::OpenGame,
    ground::{Shape, Town},
    noise::{self, Hears},
    on_foot::OnFoot,
    parts::Obstructs,
    seeds::{Behaviour, Seeds},
    stir::Wades,
    street,
    travel::{GoThere, MapStage, OnEachMap},
};

/// Distance to the player under which a party is there and acts, and distance over which nobody
/// sees it, in metres. The ground of the main street exists as far.
const NEAR: Band = Band { enter: 90.0, leave: 100.0 };
/// Nobody crosses this close to the end of the ground, in metres.
const END: f32 = 20.0;
/// Nobody crosses this close to where the player starts, in metres.
const CLEAR: f32 = 30.0;

/// A bike further than this from the middle of the street is on another street, in metres.
const ON_THE_STREET: f32 = 20.0;

/// How fast anyone turns, per second.
const TURNING: f32 = 10.0;

/// Who crosses the street.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crossings {
    /// The same seed always gives the same parties at the same places.
    pub seed: u64,
    /// How many parties live along the whole street.
    pub parties: u8,
}

impl Crossings {
    /// Nobody.
    pub const EMPTY: Self = Self { seed: 0, parties: 0 };
}

impl Default for Crossings {
    fn default() -> Self {
        Self { seed: 118, parties: 12 }
    }
}

/// Someone jumped away from the player's bike.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Scared {
    /// How fast the bike went, in metres per second.
    pub speed: f32,
}

/// A party that crosses the street, and the place along the street where it does.
#[derive(Component)]
pub struct Crossing {
    party: Party,
    z: f32,
    bodies: Vec<Entity>,
    near: bool,
}

impl Crossing {
    /// Who crosses here.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.party.kind()
    }

    /// Where along the main street they cross, in metres.
    #[must_use]
    pub fn along(&self) -> f32 {
        self.z
    }

    /// An angry hen is after this body: when it is one of them, they all run.
    pub(crate) fn flee(&mut self, from: Entity) {
        if self.bodies.contains(&from) {
            self.party.flee();
        }
    }

    /// The driver kicks this body over, when it is one of them.
    pub(crate) fn knock_over(&mut self, who: Entity, thrown: Vec3, lying: Lying) {
        if let Some(index) = self.bodies.iter().position(|&body| body == who) {
            self.party.knock_over(index, (thrown.x, thrown.z), lying);
        }
    }

    /// Everyone on the road, with their place along the street.
    pub(crate) fn on_the_road(&self) -> impl Iterator<Item = (&Member, f32)> {
        let on_the_road = self.party.members().iter().filter(|member| member.is_on_the_road());
        on_the_road.map(|member| (member, self.z + member.along))
    }
}

/// The body of one of those who cross.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crosser {
    /// Who it is.
    pub who: Who,
    /// Tells two of the same kind apart.
    pub number: u8,
    /// Whether they walk now.
    pub moves: bool,
}

/// Puts people and animals beside the street, and lets them cross.
pub struct CrossingPlugin;

impl Plugin for CrossingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FlooredPlugin)
            .init_resource::<Crossings>()
            .add_message::<Scared>()
            .init_resource::<Seeds>()
            .on_each_map(MapStage::After, || spawn)
            .add_systems(OpenGame, (clear, spawn).chain().after(GoThere))
            .add_systems(FixedUpdate, cross.before(bike::drive));
    }
}

type WhoCrosses = Or<(With<Crossing>, With<Crosser>)>;

/// In another game, others cross at other places.
fn clear(mut commands: Commands, all: Query<Entity, WhoCrosses>) {
    all.iter().for_each(|it| commands.entity(it).despawn());
}

pub(crate) fn spawn(
    mut commands: Commands,
    (crossings, seeds): (Res<Crossings>, Res<Seeds>),
    town: Res<Town>,
    shape: Res<Shape>,
) {
    let Crossings { seed, parties } = *crossings;
    // They cross the main street, as far from both of its ends.
    let Some((far, near)) = town.0.main_street() else { return };
    let half = street::HALF_LENGTH.min(near).min(-far) - END;
    let homes = seeds.with(Behaviour::PlacesOfCrossings, seed);
    let seed = seeds.with(Behaviour::Crossings, seed);
    let places = rule::places(&town.0, homes, parties, half, CLEAR);
    for (number, (kind, z)) in places.into_iter().enumerate() {
        add_party(&mut commands, &shape, kind, seed ^ (number as u64 + 1), z);
    }
}

/// Puts a party beside the street at `z`.
pub fn add_party(commands: &mut Commands, shape: &Shape, kind: Kind, seed: u64, z: f32) -> Entity {
    let mut party = Party::new(kind, seed);
    // Each party of one kind looks a little different.
    let first = (seed % 7) as u8;
    // Nobody with a baby on her back falls.
    if (first..).zip(party.members()).any(|(number, it)| it.who.has_a_baby(number)) {
        party.takes_care();
    }
    let mut bodies = Vec::new();
    for (number, member) in (first..).zip(party.members()) {
        let who = member.who;
        let crosser = Crosser { who, number, moves: false };
        let mut body = commands.spawn((
            Name::new(format!("{who:?}")),
            crosser,
            place(shape, member, z).with_rotation(Quat::from_rotation_y(PI)),
            Visibility::Hidden,
            wades(who),
        ));
        if who.is_solid() {
            let [length, height, width] = who.size();
            let obstacle = if who == Who::Handcart { Obstacle::Cart } else { Obstacle::Cattle };
            body.insert((
                RigidBody::Kinematic,
                Collider::cuboid(width, height, length),
                Obstructs(obstacle),
            ));
        }
        bodies.push(body.id());
    }
    let place = Transform::from_xyz(0.0, 0.0, z);
    commands.spawn((Name::new("Crossing"), Crossing { party, z, bodies, near: false }, place)).id()
}

/// How they stir the water that they cross. A wheel and a ball never leave the water.
fn wades(who: Who) -> Wades {
    let (strength, stride) = match who {
        Who::Adult | Who::LeadingPupil | Who::Pupil | Who::Child | Who::Herder => {
            return Wades::PERSON;
        }
        Who::Zebu => (0.55, 0.45),
        Who::Handcart => (0.45, 0.2),
        Who::Ball => (0.3, 0.2),
        Who::Hen => (0.12, 0.15),
        Who::Chick => (0.05, 0.1),
    };
    Wades { strength, stride }
}

/// Where a body is. Its middle is half its height above the ground.
fn place(shape: &Shape, member: &Member, z: f32) -> Transform {
    let (x, z) = (member.across, z + member.along);
    Transform::from_xyz(x, shape.0.height(x, z) + member.who.size()[1] / 2.0, z)
}

/// The bike, as those who cross see it.
fn seen(place: &Transform, velocity: Vec3, along: f32, grip: f32) -> rule::Bike {
    let ahead = bike::heading(place);
    let half = bike::SIZE / 2.0;
    rule::Bike {
        across: place.translation.x,
        along: place.translation.z - along,
        speed_across: velocity.x,
        speed_along: velocity.z,
        // A bike across the road is as wide as it is long.
        half_width: half.x.max(ahead.x.abs() * half.z),
        half_length: half.x.max(ahead.z.abs() * half.z),
        grip,
    }
}

/// A bike far from the player has no physics, and nobody near the player sees it.
pub(crate) type RealBike = (With<Motorbike>, Without<RigidBodyDisabled>, Without<Crosser>);
type Seen = (Entity, &'static Transform, &'static LinearVelocity, Has<Bike>);
type DrivingCars<'w, 's> = Query<'w, 's, (&'static Car, &'static Transform), Without<Crosser>>;
type Body = (
    &'static mut Crosser,
    &'static mut Transform,
    &'static mut Visibility,
    Option<&'static mut LinearVelocity>,
    Option<&'static mut Floored>,
);

type Walker = (With<OnFoot>, Without<Crosser>);

/// Lets every party near the player act, and shows where everyone is.
pub(crate) fn cross(
    mut commands: Commands,
    (time, shape, footing): (Res<Time>, Res<Shape>, Footing),
    (bikes, cars): (Query<Seen, RealBike>, DrivingCars),
    walker: Option<Single<&Transform, Walker>>,
    (mut crossings, mut clients): (Query<&mut Crossing>, Query<&mut Client>),
    (mut bodies, ears): (Query<Body>, Query<&Hears>),
    (mut scared, mut falls): (MessageWriter<Scared>, MessageWriter<KnockedOver>),
) {
    let bike = || bikes.iter().find(|bike| bike.3).map(|bike| bike.1.translation);
    let Some(player) = walker.map(|walker| walker.translation).or_else(bike) else { return };
    let seconds = time.delta_secs();
    let ground = footing.now();
    for mut crossing in &mut crossings {
        let Crossing { party, z, bodies: ids, near } = &mut *crossing;
        let was_near = *near;
        *near = NEAR.is_near(was_near, player.xz().distance(Vec2::new(0.0, *z)));
        if !*near {
            if was_near {
                leave(ids, &mut bodies);
            }
            continue;
        }
        let here = ground.grip(Vec3::Z * *z);
        party.walks_on(here);
        if let Some(alert) = noise::begins(ids.iter().filter_map(|&id| ears.get(id).ok()), seconds)
        {
            party.hears(alert.reaction, alert.at.0, alert.left);
        }
        // Asphalt may end between a bike and the party: the worst of both counts.
        let grip = |place: &Transform| ground.grip(place.translation).min(here);
        let near_bikes = || bikes.iter().filter(|bike| bike.1.translation.x.abs() < ON_THE_STREET);
        // The cars come last, so that the number of a bike stays the same.
        let seen: Vec<_> = near_bikes()
            .map(|(_, place, velocity, _)| seen(place, velocity.0, *z, grip(place)))
            .chain(cars.iter().filter_map(|(car, place)| cars::seen(car, place, *z, grip(place))))
            .collect();
        if let Some(by) = party.step(&seen, seconds)
            && let Some((.., velocity, true)) = near_bikes().nth(by)
        {
            let speed = velocity.0.with_y(0.0).length();
            scared.write(Scared { speed });
            clients.iter_mut().for_each(|mut client| client.comfort_mut().jolt(scare(speed)));
        }
        let faces = party.faces();
        for (member, &id) in party.members().iter().zip(ids.iter()) {
            let Ok((mut crosser, mut body, mut visibility, velocity, floored)) = bodies.get_mut(id)
            else {
                continue;
            };
            match (member.down, floored) {
                (Some(down), Some(mut floored)) => floored.seconds = down.seconds,
                (Some(down), None) => {
                    let thrown = Vec3::new(down.aside, 0.0, down.thrown);
                    commands.entity(id).insert(Floored {
                        seconds: down.seconds,
                        thrown,
                        lying: down.lying,
                    });
                    if let Some((bike, _, velocity, _)) =
                        down.by.and_then(|by| near_bikes().nth(by))
                    {
                        falls.write(KnockedOver { who: id, bike, speed: velocity.length() });
                    }
                }
                (None, Some(_)) => {
                    commands.entity(id).remove::<Floored>();
                }
                (None, None) => {}
            }
            visibility.set_if_neq(Visibility::Inherited);
            if crosser.moves != member.moves {
                crosser.moves = member.moves;
            }
            // Those who rest look along the street. They turn to the road before they cross it.
            let wanted = Quat::from_rotation_y(faces.map_or(PI, |across| -across * FRAC_PI_2));
            let blend = 1.0 - (-TURNING * seconds).exp();
            // Nobody turns while they lie there.
            let blend = if member.down.is_some() { 0.0 } else { blend };
            let turned = body.rotation.slerp(wanted, blend);
            let next = place(&shape, member, *z).with_rotation(turned);
            if let Some(mut velocity) = velocity {
                // The physics moves the solid ones there, so that a bike feels them.
                velocity.0 = (next.translation - body.translation) / seconds.max(f32::EPSILON);
                body.rotation = next.rotation;
            } else {
                *body = next;
            }
        }
    }
}

/// Without this, the physics would carry a body on after its party stopped.
fn leave(ids: &[Entity], bodies: &mut Query<Body>) {
    for &id in ids {
        let Ok((.., mut visibility, velocity, _)) = bodies.get_mut(id) else { continue };
        visibility.set_if_neq(Visibility::Hidden);
        if let Some(mut velocity) = velocity {
            velocity.0 = Vec3::ZERO;
        }
    }
}
