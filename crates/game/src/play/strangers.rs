//! Strangers who want a ride. A few of them are bandits. Their rule is in `benskin_sim::bandit`.
//!
//! No button asks for a choice. Riding on before a stranger gets on refuses them, a stop at the side
//! of the road lets them off, and a lit crossroads frightens a bandit.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    Outcome,
    bandit::{self, Clues, Moment, Ride, Step, Stranger, TALKS},
    destination::Destinations,
    story,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use fastrand::Rng;

use crate::{
    bargain::{Agreed, Bargain},
    bike::{self, Bike},
    bike_motion::OnStand,
    client::{self, Client, Passenger, RideLost},
    climbing::end_the_ride,
    drenched::MindsTheRain,
    ground::Town,
    police::Check,
    purse::Purse,
    riders::Waving,
    rides::{self, GoesTo, Patience, Places, Travels},
    runaway::{self, Flees, Prices},
    seeds::{Behaviour, Seeds, dice_at},
    way_home::{self, GotOff},
    weather::Day,
};

mod second_bike;
mod talk;

pub use second_bike::SecondBike;
pub(crate) use second_bike::follow;
pub use talk::StrangersTalkPlugin;

/// A stranger talks to a driver who is this close, in metres.
const HEARS: f32 = 14.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// Whoever stops this close to a counter or a police check stops for that, in metres.
const HAS_BUSINESS: f32 = 20.0;
/// Someone who follows by chance stays at least this long, and this much longer at most, in seconds.
const BY_CHANCE: (f32, f32) = (8.0, 10.0);

/// When it holds someone, every stranger is that one: for tests and pictures.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Cast(pub Option<Stranger>);

/// The stranger beside the road who talks to the driver now.
#[derive(Resource, Debug)]
pub struct Meeting {
    /// The one who waits, and the number of their turn there.
    who: Option<(Entity, u64)>,
    stranger: Stranger,
    /// How long the bike has stopped next to them, in seconds.
    stood: f32,
}

impl Default for Meeting {
    fn default() -> Self {
        let stranger = Stranger { is_bandit: false, clues: Clues::default() };
        Self { who: None, stranger, stood: 0.0 }
    }
}

impl Meeting {
    /// Whether the one who waits there gets on now. A stranger talks first, and the driver can ride
    /// on.
    pub(crate) fn lets_on(&self, waits: Entity, who: Passenger) -> bool {
        !who.is_stranger()
            || (self.stood >= TALKS && self.who.is_some_and(|(there, _)| there == waits))
    }
}

/// A stranger on the bike. It never says whether they are a bandit to anything that draws.
#[derive(Component, Debug)]
pub struct OnBoard {
    ride: Ride,
    /// Where someone vague really goes.
    then: Option<Vec2>,
}

/// A stranger says something.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Says {
    /// Who.
    pub who: Entity,
    /// On which occasion.
    pub moment: story::Moment,
}

/// A bandit took the cash.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Robbed {
    /// What it cost.
    pub outcome: Outcome,
}

/// Lets strangers talk, ride, and rob.
pub struct StrangersPlugin;

impl Plugin for StrangersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Meeting>()
            .init_resource::<Cast>()
            .init_resource::<Seeds>()
            .add_message::<Says>()
            .add_message::<Robbed>()
            .add_systems(
                FixedUpdate,
                (
                    meet.after(client::get_off).before(rides::get_on),
                    (join, travel, follow)
                        .chain()
                        .after(rides::get_on)
                        .before(runaway::jump_off)
                        .before(way_home::set_down),
                ),
            );
    }
}

type Ridden = (With<Bike>, Without<OnStand>);
type WhoWaits = (
    Entity,
    &'static Waving,
    &'static Passenger,
    &'static Transform,
    Option<&'static MindsTheRain>,
);

/// A stranger who is close enough talks to a driver with a free seat.
pub(crate) fn meet(
    time: Res<Time>,
    (cast, seeds): (Res<Cast>, Res<Seeds>),
    bike: Option<Single<(&Transform, &LinearVelocity), Ridden>>,
    seated: Query<(), With<Client>>,
    waiting: Query<WhoWaits, Without<Bike>>,
    mut meeting: ResMut<Meeting>,
    mut says: MessageWriter<Says>,
) {
    let near = bike.filter(|_| seated.is_empty()).and_then(|bike| {
        let (place, velocity) = *bike;
        waiting
            .iter()
            .filter(|(_, waving, who, ..)| waving.waits() && who.is_stranger())
            // Whoever stays out of the rain has nothing to talk about.
            .filter(|(.., minds)| !minds.is_some_and(MindsTheRain::refuses))
            .map(|(it, waving, _, at, _)| {
                (it, waving.number_of_turn(), at.translation.distance(place.translation))
            })
            .filter(|(.., away)| *away < HEARS)
            .min_by(|one, other| one.2.total_cmp(&other.2))
            .map(|found| (found, velocity.length()))
    });
    let Some(((who, turn, away), speed)) = near else {
        if meeting.who.is_some() {
            *meeting = Meeting::default();
        }
        return;
    };
    if meeting.who != Some((who, turn)) {
        let mut rng = dice_at(seeds.of(Behaviour::Strangers), turn);
        let stranger = Stranger::met(std::array::from_fn(|_| rng.f32()));
        let stranger = cast.0.unwrap_or(stranger);
        *meeting = Meeting { who: Some((who, turn)), stranger, stood: 0.0 };
        if stranger.clues.vague {
            says.write(Says { who, moment: story::Moment::Destination });
        }
    }
    let stands = speed < STOPPED && away < rides::NEXT_TO;
    meeting.stood = if stands { meeting.stood + time.delta_secs() } else { 0.0 };
}

type JustGotOn = (Entity, &'static Passenger, Option<&'static GoesTo>);

/// The stranger who just got on goes where strangers go, and a bandit has no fare to hold up.
fn join(
    mut commands: Commands,
    (places, bargain, day, seeds): (Res<Places>, Bargain, Res<Day>, Res<Seeds>),
    bike: Single<&Transform, With<Bike>>,
    clients: Query<JustGotOn, Added<Client>>,
    meeting: Res<Meeting>,
    mut says: MessageWriter<Says>,
) {
    for (client, &who, goes_to) in &clients {
        let Some((_, turn)) = meeting.who.filter(|_| who.is_stranger()) else { continue };
        let stranger = meeting.stranger;
        let mut rng = Rng::with_seed(
            seeds.of(Behaviour::Strangers) ^ !turn.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        );
        let from = bike.translation.xz();
        let mut on_board = commands.entity(client);
        if stranger.is_bandit {
            on_board.remove::<(Travels, Flees)>();
        }
        let (first, then) = where_to(&places.0, stranger, from, goes_to.map(|to| to.0), &mut rng);
        if let Some(first) = first {
            let through: Vec<_> = [from, first].into_iter().chain(then).collect();
            // Someone who never bargains takes any price.
            let gives_in = if stranger.clues.never_bargains { 1.0 } else { rng.f32() / 2.0 };
            let agreed = bargain.agree(who, &through, gives_in, &day);
            on_board.insert((GoesTo(first), Patience::running(who, agreed.metres()), agreed));
        }
        let stays = (!stranger.is_bandit).then(|| BY_CHANCE.0 + BY_CHANCE.1 * rng.f32());
        commands.spawn(SecondBike::behind(client, rng.u32(0..8), stays));
        commands.entity(client).insert(OnBoard { ride: Ride::new(stranger), then });
        if stranger.clues.never_bargains {
            says.write(Says { who: client, moment: story::Moment::Fare });
        }
    }
}

/// The first place that a stranger names, and the one where someone vague goes after it. `usual` is
/// where any client would go from here.
fn where_to(
    places: &Destinations,
    stranger: Stranger,
    from: Vec2,
    usual: Option<Vec2>,
    rng: &mut Rng,
) -> (Option<Vec2>, Option<Vec2>) {
    let vague = stranger.clues.vague;
    let mut roll = || rng.f32();
    if stranger.is_bandit {
        let first = places.in_the_dark(from.into(), [roll(), roll()]).map(Vec2::from).or(usual);
        let then = first.filter(|_| vague);
        (
            first,
            then.and_then(|at| places.further_into_the_dark(from.into(), at.into(), roll()))
                .map(Vec2::from),
        )
    } else {
        let then = usual.filter(|_| vague);
        (
            usual,
            then.and_then(|at| places.further_on(from.into(), at.into(), roll())).map(Vec2::from),
        )
    }
}

type OnTheSeat = (
    Entity,
    &'static mut OnBoard,
    (&'static mut GoesTo, &'static mut Agreed),
    Option<&'static Passenger>,
    Has<Flees>,
);

/// What the rest of the game hears about a ride with a stranger.
#[derive(SystemParam)]
struct Tells<'w> {
    says: MessageWriter<'w, Says>,
    lost: MessageWriter<'w, RideLost>,
    got_off: MessageWriter<'w, GotOff>,
    robbed: MessageWriter<'w, Robbed>,
}

/// Where the driver rides and stops is his answer.
fn travel(
    mut commands: Commands,
    (time, town, prices, bargain): (Res<Time>, Res<Town>, Res<Prices>, Bargain),
    mut bike: Single<(&Transform, &mut LinearVelocity), With<Bike>>,
    checks: Query<&Transform, With<Check>>,
    mut strangers: Query<OnTheSeat>,
    (mut purse, mut day): (ResMut<Purse>, ResMut<Day>),
    mut tells: Tells,
) {
    let place = *bike.0;
    let at = place.translation.xz();
    for (client, mut stranger, (mut goes_to, mut agreed), who, flees) in &mut strangers {
        let has_business = checks
            .iter()
            .map(|check| check.translation.xz())
            .chain(town.0.kiosk.into_iter().chain(town.0.repair_shops()).map(Vec2::from))
            .any(|counter| counter.distance(at) < HAS_BUSINESS);
        let step = Step {
            away: goes_to.away(&place),
            from_the_lights: bandit::from_the_lights(&town.0, at.into()),
            aside: if has_business { 0.0 } else { bandit::aside(&town.0, at.into()) },
            speed: bike.1.dot(bike::heading(&place)),
            seconds: time.delta_secs(),
        };
        let mut say = |moment| _ = tells.says.write(Says { who: client, moment });
        let Some(now) = stranger.ride.go(step) else { continue };
        match now {
            Moment::SecondBike => say(story::Moment::SecondBike),
            Moment::WantsOff => say(story::Moment::Rerouted),
            Moment::FurtherOn => {
                if let Some(then) = stranger.then.take() {
                    bargain.goes_on(&mut agreed, goes_to.0, then);
                    goes_to.0 = then;
                    say(story::Moment::Destination);
                }
            }
            // Someone who is about to flee does so.
            Moment::LetOff if flees => {}
            Moment::GivesUp | Moment::LetOff => {
                end_the_ride(&mut commands, client);
                tells.got_off.write(GotOff { client, who: who.copied(), to: None });
                if stranger.ride.stranger().is_bandit {
                    // Nobody is angry above the empty seat: that tells the driver who it was.
                    purse.update(|wallet| wallet.pay(prices.0.costs.fuel_per_ride));
                } else {
                    tells.lost.write(RideLost);
                }
                info!("a stranger gets off: {now:?}, {:?}", stranger.ride.stranger());
            }
            Moment::Robs => {
                let outcome = bandit::robbery(&prices.0);
                purse.update(|wallet| {
                    wallet.settle(outcome);
                    wallet.pay(prices.0.costs.fuel_per_ride);
                });
                day.lose(outcome.delay);
                bike.1.0 = Vec3::ZERO;
                commands.entity(client).despawn();
                tells.robbed.write(Robbed { outcome });
                info!("a bandit took the cash: {outcome:?}");
            }
        }
    }
}

impl OnBoard {
    /// The rule of this ride.
    #[must_use]
    pub fn ride(&self) -> &Ride {
        &self.ride
    }
}
