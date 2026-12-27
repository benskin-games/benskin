//! Clients on the bike: they feel each jolt, complain, then get off.

use avian3d::prelude::*;
use benskin_sim::{
    climb::Side,
    comfort::{self, Comfort, Mood},
    hurry::Hurry,
    seeds::kind_at_turn,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    chase::Bitten,
    climbing::end_the_ride,
    good_name::Driving,
    ground::Town,
    parts::Damage,
    rides::Travels,
    second_client::Seat,
    springs::{Sprung, Swallowed},
    way_home::GotOff,
};

/// Size of a grey-box client, in metres.
pub const SIZE: Vec3 = Vec3::new(0.45, 0.9, 0.45);

/// Where a client sits: above the ground, and behind the middle of the bike, in metres.
const SEAT: Vec3 = Vec3::new(0.0, 0.83, 0.7);

/// Who a client is. It never says whether they pay.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Passenger {
    /// He is late for school, with a full bag on his back.
    LateStudent,
    /// She comes from the market.
    MarketTrader,
    /// He wears a green cap and a long shirt.
    Grandfather,
    /// She wears a blue suit.
    Businesswoman,
    /// He is on his way to his wedding.
    Groom,
    /// He comes from the country.
    GoatOwner,
    /// A stranger with a cap. A few of them are bandits.
    ManInCap,
    /// A stranger with an open shirt. A few of them are bandits.
    ManInOpenShirt,
    /// She is about to have a baby, and has to get to the hospital.
    ExpectantMother,
    /// He fishes, and has a score to settle with [the fish that speaks](crate::minister). He is not
    /// among [everyone](Self::ALL): he only waits once it stole from the driver.
    Fisherman,
}

impl Passenger {
    /// Every passenger, but for the fisherman.
    pub const ALL: [Self; 9] = [
        Self::LateStudent,
        Self::MarketTrader,
        Self::Grandfather,
        Self::ManInCap,
        Self::Businesswoman,
        Self::Groom,
        Self::GoatOwner,
        Self::ManInOpenShirt,
        Self::ExpectantMother,
    ];

    /// Those who wait on any day, in any town.
    const EVERYDAY: [Self; 8] = [
        Self::LateStudent,
        Self::MarketTrader,
        Self::Grandfather,
        Self::ManInCap,
        Self::Businesswoman,
        Self::Groom,
        Self::GoatOwner,
        Self::ManInOpenShirt,
    ];

    /// Whether the driver never saw them before. They are a share of [`benskin_sim::bandit::STRANGERS`].
    #[must_use]
    pub fn is_stranger(self) -> bool {
        matches!(self, Self::ManInCap | Self::ManInOpenShirt)
    }

    /// Whether they have to get to the hospital, fast and without a bump. They think of nothing else:
    /// they neither flee, nor mind the rain, nor bring any luggage.
    #[must_use]
    pub fn is_urgent(self) -> bool {
        self == Self::ExpectantMother
    }

    /// How much the time matters to this passenger.
    #[must_use]
    pub fn hurry(self) -> Hurry {
        match self {
            Self::LateStudent | Self::Groom | Self::ExpectantMother => Hurry::Rushed,
            Self::Businesswoman => Hurry::Busy,
            Self::MarketTrader | Self::GoatOwner | Self::ManInCap | Self::ManInOpenShirt => {
                Hurry::Ordinary
            }
            // To follow the river takes time.
            Self::Grandfather | Self::Fisherman => Hurry::Unhurried,
        }
    }

    /// The side of the bike where they get on and off, when it has to be that one: whoever wears a long
    /// skirt sits with both legs on the left.
    pub(crate) fn only_side(self) -> Option<Side> {
        matches!(self, Self::MarketTrader | Self::Businesswoman | Self::ExpectantMother)
            .then_some(Side::Left)
    }

    /// The one who waits at this turn. Everyone comes equally often, in an order that nobody can
    /// learn, and never twice in a row.
    pub(crate) fn at_turn(seed: u64, turn: u32) -> Self {
        Self::EVERYDAY[usize::from(kind_at_turn(seed, turn, Self::EVERYDAY.len() as u8))]
    }
}

/// Someone sitting behind the driver.
#[derive(Component, Default)]
#[require(Seat)]
pub struct Client {
    comfort: Comfort,
}

impl Client {
    /// How this client feels now.
    #[must_use]
    pub fn mood(&self) -> Mood {
        self.comfort.mood()
    }

    /// What the client went through so far.
    pub(crate) fn comfort_mut(&mut self) -> &mut Comfort {
        &mut self.comfort
    }

    /// Gives the client another share of the ordinary patience.
    pub(crate) fn set_patience(&mut self, share: f32) {
        self.comfort.set_patience(share);
    }
}

/// A client asked to get off: this ride is lost.
#[derive(Message, Debug)]
pub struct RideLost;

/// The road shook the client on the bike hard enough for them to mind.
#[derive(Message, Debug)]
pub struct Bumped;

/// Seats the first client and lets clients feel the road.
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RideLost>()
            .add_message::<Bumped>()
            .add_message::<Bitten>()
            .add_message::<GotOff>()
            .add_systems(PostStartup, seat_first_client)
            .add_systems(
                FixedUpdate,
                (feel_the_road.after(bike::drive), feel_the_bites, get_off).chain(),
            );
    }
}

pub(crate) fn seat_first_client(mut commands: Commands, bike: Single<Entity, With<Bike>>) {
    commands.entity(*bike).with_child((seated(Passenger::LateStudent), Travels::default()));
}

/// The middle of a client on the seat behind the driver, from the middle of the bike.
pub(crate) fn seat() -> Vec3 {
    SEAT + Vec3::Y * (SIZE.y - bike::SIZE.y) / 2.0
}

/// This client, on the seat behind the driver.
pub(crate) fn seated(who: Passenger) -> impl Bundle {
    (Name::new("Client"), Client::default(), who, Transform::from_translation(seat()))
}

type Shakes = (
    &'static LinearVelocity,
    &'static Swallowed,
    &'static Sprung,
    Option<&'static Damage>,
    Option<&'static Fitted>,
);

pub(crate) fn feel_the_road(
    bike: Single<Shakes, With<Bike>>,
    mut clients: Query<&mut Client>,
    town: Option<Res<Town>>,
    mut last_velocity: Local<Vec3>,
    mut bumped: MessageWriter<Bumped>,
) {
    let (velocity, swallowed, sprung, damage, fitted) = *bike;
    let velocity = swallowed.of_the_wheels(velocity);
    let broken = damage.map(|damage| damage.0).unwrap_or_default();
    // The next map turns the bike, and nobody feels that.
    if town.is_some_and(|town| town.is_changed()) {
        *last_velocity = velocity;
    }
    let changed = velocity - *last_velocity;
    // Soft springs do nothing against the brakes.
    let jolt = changed.with_y(sprung.0.felt * changed.y).length();
    let jolt = broken.felt(bike::kind_of(fitted).felt(jolt, clients.iter().count()));
    *last_velocity = velocity;
    for mut client in &mut clients {
        client.comfort.jolt(jolt);
        if comfort::is_felt(jolt) {
            bumped.write(Bumped);
        }
    }
}

/// A bite makes everyone on the bike angry with the driver.
fn feel_the_bites(
    mut bitten: MessageReader<Bitten>,
    bike: Single<Entity, With<Bike>>,
    mut clients: Query<&mut Client>,
) {
    for _ in bitten.read().filter(|bite| bite.who == *bike) {
        clients.iter_mut().for_each(|mut client| client.comfort.bite());
    }
}

/// Whoever falls with the bike keeps their body until [`way_home`](crate::way_home) lets them walk.
/// Their things fall at once.
pub(crate) fn get_off(
    mut commands: Commands,
    clients: Query<(Entity, &Client, Option<&Passenger>)>,
    mut driving: Option<ResMut<Driving>>,
    mut lost: MessageWriter<RideLost>,
    mut got_off: MessageWriter<GotOff>,
) {
    for (entity, client, who) in &clients {
        if client.mood() == Mood::WantsOff {
            if let Some(driving) = &mut driving {
                driving.ends(client.mood());
            }
            end_the_ride(&mut commands, entity);
            lost.write(RideLost);
            got_off.write(GotOff { client: entity, who: who.copied(), to: None });
            info!("the client asked to get off: this ride is lost");
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::weather::{Sky, Weather};
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    use super::*;
    use crate::{bike::BikePlugin, ground::Shape, weather::Day};

    /// The bike and its client, without physics.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BikePlugin, ClientPlugin))
            .init_resource::<Shape>()
            .insert_resource(Day::under(Sky::always(Weather::Dry)));
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        app
    }

    /// `drive` takes the sideways speed away on a dry road. A client who felt the road before
    /// `drive` would feel that speed appear.
    #[test]
    fn the_client_feels_the_road_after_the_bike_is_driven() {
        let mut app = app();
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
        bikes.single_mut(world).unwrap().0 = Vec3::X * 10.0;
        world.run_schedule(FixedUpdate);
        let mood = world.query::<&Client>().single(world).ok().map(Client::mood);
        assert_eq!(mood, Some(Mood::Calm));
    }

    /// The simulated days count on the same share.
    #[test]
    fn one_client_in_four_is_a_stranger() {
        let everyday = Passenger::EVERYDAY;
        let strangers = everyday.into_iter().filter(|who| who.is_stranger()).count();
        let share = strangers as f32 / everyday.len() as f32;
        assert_eq!(share, benskin_sim::bandit::STRANGERS);
    }

    /// Without an explicit order, the test above could still pass by luck.
    #[test]
    fn the_order_of_the_fixed_step_never_depends_on_luck() {
        let mut app = app();
        app.edit_schedule(FixedUpdate, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        let build = app
            .world_mut()
            .schedule_scope(FixedUpdate, |world, schedule| schedule.initialize(world).map(|_| ()));
        assert!(build.is_ok(), "two systems have no fixed order: {build:?}");
    }
}
