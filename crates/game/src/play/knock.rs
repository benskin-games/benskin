//! What a hit does to the way a bike goes: it stops while the metal gives way, bounces
//! back, turns along the obstacle, and falls on its side when the hit is hard. The rule is in
//! `benskin_sim::shock`, and what breaks is in [`parts`](crate::parts).

use avian3d::prelude::*;
use benskin_sim::{
    contact::Wobble,
    crash::Obstacle,
    shock::{Moment, Shock, scrapes, spin_after},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Driven, Hands, Motorbike, Wobbling},
    bike_motion::OnStand,
    client::Client,
    parts::{self, Touches},
    riders::{Far, OtherRider},
};

/// A bike that loses more speed in one step ran into something else, in metres per second.
const STOPS: f32 = 0.3;

/// A bike that was just hit. Until this goes away, the driver steers nothing.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Knocked {
    /// The hit itself.
    pub shock: Shock,
    /// Which way the obstacle pushed the bike, along the ground.
    pub away: Vec3,
    /// How the bike came, in metres per second.
    pub came: Vec3,
    /// How the hit leaves the bike, along the ground, in metres per second. Two bikes share their speed at
    /// once, and so do a bike and someone on foot. Anything else holds the bike until its metal has given way.
    pub goes: Vec3,
    /// How long ago, in seconds.
    pub seconds: f32,
    /// The side on which the bike falls: 1 for the left, -1 for the right.
    pub side: f32,
    spin: f32,
    /// How fast a fallen bike slows down, in metres per second, each second.
    scrapes: f32,
}

impl Knocked {
    /// A bike that points `ahead` and came with this velocity.
    pub(crate) fn new(shock: Shock, away: Vec3, came: Vec3, ahead: Vec3) -> Self {
        // Pushed to the left, the front goes to the left. A hit from behind pushes the back.
        let end = if ahead.dot(away) > 0.0 { -1.0 } else { 1.0 };
        let aside = end * ahead.cross(away).y;
        let side = if aside < 0.0 { -1.0 } else { 1.0 };
        let spin = shock.spin(aside);
        let goes = if matches!(shock.obstacle, Obstacle::Bike | Obstacle::Person) {
            came.with_y(0.0) + away * shock.lost()
        } else {
            Vec3::ZERO
        };
        Self { shock, away, came, goes, seconds: 0.0, side, spin, scrapes: 0.0 }
    }

    /// What happens to the bike now.
    #[must_use]
    pub fn moment(&self) -> Moment {
        Moment::after(self.seconds, self.shock.falls())
    }

    /// Whether the bike lies on its side, or is falling.
    #[must_use]
    pub fn lies(&self) -> bool {
        self.shock.falls() && self.moment().lies()
    }

    /// Whether the hit throws people off the bike at this moment.
    #[must_use]
    pub fn throws(&self) -> bool {
        self.shock.falls() && self.moment() == Moment::Gives
    }

    /// Whether the obstacle stood ahead of a bike that points this way.
    #[must_use]
    pub fn is_from_ahead(&self, ahead: Vec3) -> bool {
        self.away.dot(ahead) < 0.0
    }
}

/// The player's bike ran into this.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Struck {
    /// What the bike hit.
    pub entity: Entity,
    /// The hit, as the bike feels it.
    pub shock: Shock,
    /// Which way the bike pushes it, along the ground.
    pub away: Vec3,
}

/// Knocks bikes about.
pub struct KnockPlugin;

impl Plugin for KnockPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Struck>().add_systems(
            FixedUpdate,
            // `drive` forgets how fast the bike came at an obstacle.
            (forget_the_far, hit, carry).chain().after(parts::crash).before(bike::drive),
        );
    }
}

type Rides = (With<Bike>, Without<Knocked>, Without<OnStand>);
type OnTheWay = (With<OtherRider>, Without<Bike>, Without<Knocked>);

/// The worst of what the bike hits at one moment knocks it. Benches, animals that jump aside and
/// people on foot, in [`floored`](crate::floored), have their own rules. The bike rides over a bump. Two bikes that only touch wobble, in
/// [`riders`](crate::riders): a hard hit throws both riders off.
pub(crate) fn hit(
    mut commands: Commands,
    bike: Option<Single<(Entity, &Transform, &Driven), Rides>>,
    others: Query<(&Transform, &Driven), OnTheWay>,
    clients: Query<(), With<Client>>,
    touches: Touches,
    mut struck: MessageWriter<Struck>,
) {
    let Some(bike) = bike else { return };
    let (bike, place, came) = *bike;
    let clients = clients.iter().count() as u8;
    let worst = touches
        .of(bike, came.0)
        .filter_map(|it| {
            let shock = Shock { obstacle: it.obstacle, closing: it.comes, clients };
            Some((it.other, it.away?, shock))
        })
        .filter(|(other, _, shock)| match shock.obstacle {
            Obstacle::Bike => shock.falls() && others.contains(*other),
            Obstacle::Wood | Obstacle::Animal | Obstacle::Person | Obstacle::Road => false,
            _ => shock.is_felt(),
        })
        .max_by(|(.., one), (.., other)| one.lost().total_cmp(&other.lost()));
    let Some((other, away, shock)) = worst else { return };
    commands.entity(bike).insert(Knocked::new(shock, away, came.0, bike::heading(place)));
    if let Ok((place, came)) = others.get(other) {
        let shock = Shock { clients: 0, ..shock };
        commands.entity(other).insert(Knocked::new(shock, -away, came.0, bike::heading(place)));
    }
    struck.write(Struck { entity: other, shock, away: -away });
    info!("{shock:?} knocks the bike");
}

/// A rider who is far from the player rides on: nobody sees them.
fn forget_the_far(mut commands: Commands, far: Query<Entity, (With<Knocked>, Added<Far>)>) {
    for bike in &far {
        commands.entity(bike).remove::<Knocked>();
    }
}

type Carried = (
    Entity,
    &'static mut Knocked,
    &'static mut LinearVelocity,
    &'static mut AngularVelocity,
    &'static mut Driven,
    &'static mut Wobbling,
    Option<&'static mut Hands>,
);

/// Moves the bike while nobody steers it.
fn carry(
    mut commands: Commands,
    time: Res<Time>,
    mut bikes: Query<Carried, (With<Motorbike>, Without<RigidBodyDisabled>)>,
) {
    let seconds = time.delta_secs();
    for (bike, mut knocked, mut velocity, mut spin, mut driven, mut wobbling, hands) in &mut bikes {
        let (before, away) = (knocked.moment(), knocked.away);
        knocked.seconds += seconds;
        let mut flat = velocity.0.with_y(0.0);
        match knocked.moment() {
            Moment::Gives if knocked.goes != Vec3::ZERO => flat = knocked.goes,
            Moment::Gives => {
                // A wall holds the bike. Something that moves takes it along.
                flat -= away * flat.dot(away).min(0.0);
            }
            Moment::Slides => {
                let came = driven.0.with_y(0.0);
                if before == Moment::Gives {
                    if knocked.goes == Vec3::ZERO {
                        flat += away * (knocked.shock.back() - flat.dot(away)).max(0.0);
                    }
                    knocked.scrapes = scrapes(flat.length());
                } else if knocked.shock.falls() {
                    // The road already slows it, and less when it is wet.
                    let most = came.length() - knocked.scrapes * seconds;
                    flat = flat.clamp_length_max(most.max(0.0));
                } else if flat.distance(came) < STOPS {
                    // It rolls: the road does not hold it.
                    flat = came;
                }
            }
            Moment::Rises | Moment::Returns | Moment::Lifts => flat = Vec3::ZERO,
            Moment::Rides => {
                commands.entity(bike).remove::<Knocked>();
                if !knocked.shock.falls() {
                    wobbling.0 = Wobble::after_a_touch(knocked.shock.lost(), knocked.side > 0.0);
                }
            }
        }
        velocity.0 = flat.with_y(velocity.y);
        spin.0 = Vec3::Y * spin_after(knocked.spin, knocked.seconds);
        driven.0 = velocity.0;
        if let Some(mut hands) = hands {
            hands.0 = 0.0;
        }
    }
}
