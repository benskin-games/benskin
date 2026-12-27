//! The thief rides off. If a colleague is there, the driver rides after him on the colleague's bike:
//! close to the thief, the driver has their own bike back. Else the owner lends an old, slow one.
//!
//! No button asks for a choice. There is one entity for whatever bike the player rides, so it changes
//! its owner and not its place.

use avian3d::prelude::*;
use benskin_sim::{
    bike_kind::BikeKind,
    map::{Map, Street},
    parts::Broken,
    shop::Kit,
    theft::{
        Company,
        flight::{End, Flight, colleague_comes},
        loan::Loan,
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};

use super::{Lent, News, Thief, Waits, What};
use crate::{
    bike::{self, Bike, Fitted},
    bike_motion::OnStand,
    ground::{Shape, Town},
    on_foot::OnFoot,
    parts::Damage,
    purse::Purse,
    runaway::Prices,
    weather::Day,
};

/// Without a chase, or after a lost one, the thief is out of mind after this long, in seconds.
const OUT_OF_MIND: f32 = 10.0;
/// The bike comes to the driver on this side of the road, from its middle, in metres.
const KEEPS_RIGHT: f32 = 1.6;
/// Along the road, the first of these places without anything in the way wins, in metres.
const PLACES: [f32; 7] = [0.0, -2.5, 2.5, -5.0, 5.0, -8.0, 8.0];
/// An uneven road is not in the way, in metres.
const OVER_THE_GROUND: f32 = 0.35;

/// What the player had on the bike that the thief took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Own {
    pub(super) kit: Kit,
    broken: Broken,
    loan: Loan,
}

/// The bike of the player, with the thief on it.
#[derive(Component, Debug)]
pub struct StolenBike {
    flight: Flight,
    /// What the thief rides away on.
    pub(crate) kind: BikeKind,
    /// Something only while the driver can still get it back.
    own: Option<Own>,
    /// How long nobody has chased it, in seconds.
    since: f32,
}

impl StolenBike {
    /// Whether the driver can still get it back.
    #[must_use]
    pub fn is_chased(&self) -> bool {
        self.own.is_some()
    }
}

type OnTheBike = (With<Bike>, Without<OnFoot>, Without<StolenBike>);
type Things = (&'static mut Fitted, &'static mut Damage, &'static mut Lent);

/// Whatever bike the player rides, and what losing it changes.
#[derive(SystemParam)]
pub(super) struct Ridden<'w, 's> {
    things: Single<'w, 's, Things, OnTheBike>,
    pub(super) purse: ResMut<'w, Purse>,
    pub(super) prices: Res<'w, Prices>,
    pub(super) day: ResMut<'w, Day>,
    news: MessageWriter<'w, News>,
}

impl Ridden<'_, '_> {
    pub(super) fn own(&self) -> Own {
        let (fitted, damage, lent) = &*self.things;
        Own { kit: fitted.0, broken: damage.0, loan: lent.0 }
    }

    fn change_to(&mut self, bike: Own) {
        let (fitted, damage, lent) = &mut *self.things;
        fitted.set_if_neq(Fitted(bike.kit));
        damage.set_if_neq(Damage(bike.broken));
        lent.set_if_neq(Lent(bike.loan));
    }

    /// The owner lends an old bike. It is whole, and has nothing on it.
    pub(super) fn lose(&mut self, own: Own, at: Vec3) {
        let Own { mut kit, mut loan, .. } = own;
        let tariffs = &self.prices.0;
        let mut lost = benskin_sim::Outcome::default();
        self.purse.update(|wallet| lost = loan.lose_the_bike(&mut kit, wallet, tariffs));
        self.day.lose(lost.delay);
        self.change_to(Own { kit, broken: Broken::default(), loan });
        self.news.write(News { what: What::Gone, at });
        info!("the bike is gone, and the owner lends an old one for {} FCFA", lost.paid);
    }
}

type ParkedBike = (Entity, &'static mut Transform, Option<&'static Waits>);
type Parking = (With<Bike>, Without<OnFoot>, Without<StolenBike>);

pub(super) fn start(
    mut commands: Commands,
    mut news: ParamSet<(MessageReader<News>, Ridden)>,
    (town, shape, spatial): (Res<Town>, Res<Shape>, SpatialQuery),
    bike: Single<ParkedBike, Parking>,
    walker: Option<Single<(Entity, &Transform), With<OnFoot>>>,
    sensors: Query<(), With<Sensor>>,
) {
    let stolen = news.p0().read().filter(|it| it.what == What::RodeOff).last().copied();
    let (Some(News { at, .. }), Some(walker)) = (stolen, walker) else { return };
    let (bike, mut place, waits) = bike.into_inner();
    let (walker, driver) = *walker;
    let driver = driver.translation;

    let flight = Flight::from(&town.0, (at.x, at.z), (driver.x, driver.z));
    let has_help = waits.is_some_and(|waits| {
        waits.spot.is_some_and(|spot| spot.company == Company::Colleagues)
            || colleague_comes(waits.colleague)
    });
    let body = Collider::cuboid(bike::SIZE.x, bike::SIZE.y - OVER_THE_GROUND, bike::SIZE.z);
    let filter = SpatialQueryFilter::from_excluded_entities([bike, walker]);
    let is_free = |at: &Transform| {
        let middle = at.translation + Vec3::Y * OVER_THE_GROUND / 2.0;
        let there = spatial.shape_intersections(&body, middle, at.rotation, &filter);
        there.into_iter().all(|it| sensors.contains(it))
    };
    let places = on_the_road(&town.0, &shape, driver.xz(), at.xz());
    *place = places.iter().find(|it| is_free(it)).or(places.first()).copied().unwrap_or(*place);
    commands.entity(walker).despawn();
    commands.entity(bike).remove::<(OnStand, Waits)>().insert((
        RigidBody::Dynamic,
        LinearVelocity::ZERO,
        AngularVelocity::ZERO,
    ));

    let mut ridden = news.p1();
    let own = ridden.own();
    if has_help {
        let colleagues =
            Own { kit: Kit::default(), broken: Broken::default(), loan: Loan::default() };
        ridden.change_to(colleagues);
        info!("a colleague takes the driver along");
    } else {
        ridden.lose(own, at);
    }
    commands.spawn((
        Name::new("Stolen bike"),
        StolenBike { flight, kind: own.kit.rides(), own: has_help.then_some(own), since: 0.0 },
        Transform::from_translation(at),
        Visibility::default(),
    ));
}

/// Where a bike can stop for the driver on the nearest road, pointing to where the thief is.
fn on_the_road(map: &Map, shape: &Shape, driver: Vec2, thief: Vec2) -> Vec<Transform> {
    let far = |street: &&Street| Vec2::from(street.nearest(driver.x, driver.y)).distance(driver);
    let nearest = map.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
    let Some(street) = nearest else { return Vec::new() };
    let along = |at: Vec2| street.locate(at.x, at.y).along;
    let sign = if along(thief) >= along(driver) { 1.0 } else { -1.0 };
    let ahead = Vec2::from(street.ahead()) * sign;
    PLACES
        .iter()
        .map(|metres| {
            let along = (along(driver) + metres * sign).clamp(0.0, street.length());
            let (x, z) = street.point(along, KEEPS_RIGHT * sign);
            bike::standing(shape, x, z).with_rotation(bike::looking(ahead))
        })
        .collect()
}

type OnTheRun = (Entity, &'static mut StolenBike, &'static mut Transform);
type NotThePlayer = (Without<Bike>, Without<OnFoot>);

pub(super) fn ride(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<Shape>,
    bike: Single<&Transform, OnTheBike>,
    walker: Option<Single<&Transform, With<OnFoot>>>,
    mut ridden: Ridden,
    mut stolen: Query<OnTheRun, NotThePlayer>,
) {
    let driver = walker.map_or(*bike, |walker| *walker).translation;
    let (seconds, longest) = (time.delta_secs(), ridden.prices.0.time.chase);
    for (entity, mut stolen, mut place) in &mut stolen {
        let end = stolen.flight.ride((driver.x, driver.z), longest, seconds);
        let ((x, z), ahead) = (stolen.flight.place(), Vec2::from(stolen.flight.ahead()));
        *place = bike::standing(&shape, x, z).with_rotation(bike::looking(ahead));
        let at = place.translation;
        match (end, stolen.own) {
            (Some(End::Caught), Some(own)) => {
                ridden.change_to(own);
                ridden.news.write(News { what: What::CameBack, at });
                commands.entity(entity).despawn();
                commands.spawn(Thief::runs_away(at, driver));
                info!("the driver has the bike back");
            }
            (Some(End::Gone), Some(own)) => {
                stolen.own = None;
                ridden.lose(own, at);
            }
            (_, None) => {
                stolen.since += seconds;
                if stolen.since > OUT_OF_MIND {
                    commands.entity(entity).despawn();
                }
            }
            (None, Some(_)) => {}
        }
    }
}
