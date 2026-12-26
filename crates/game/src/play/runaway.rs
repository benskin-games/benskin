//! A client who jumps off with the fare. Their rule is in `benskin_sim::runaway`.
//!
//! No button asks for a choice: the player rides after the runner, or rides on.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    passenger::RunawayOutcome,
    runaway::{End, Nerves, Plan, Pursuer, Runaway},
    tariffs::Tariffs,
};
use bevy::prelude::*;

use crate::{
    bargain::Agreed,
    bike::{self, Bike},
    client::{self, Client, Passenger},
    floor::Floor,
    footing::Footing,
    ground::Town,
    on_foot::OnFoot,
    rides::GoesTo,
    soiled::Soiled,
    stir::Wades,
    way_home::WaysHome,
};

/// The runner starts this far to the side for each metre ahead, so the player sees them go.
const ASIDE: f32 = 1.7;
/// Once the chase is over, the runner walks home at this distance from the player, in metres.
const OUT_OF_MIND: f32 = 45.0;
/// Someone who got away stops running after this long in any case, in seconds.
const RUNS_FOR: f32 = 15.0;
/// Someone who was caught needs this long to catch their breath, in seconds.
const BREATHES_FOR: f32 = 8.0;

/// A client who plans to flee.
#[derive(Component, Debug, Default)]
pub struct Flees {
    plan: Plan,
    clue: Option<Side>,
}

impl Flees {
    /// The side the client leans to, once they show the clue.
    #[must_use]
    pub fn clue(&self) -> Option<Side> {
        self.clue
    }
}

/// A side of the bike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The driver's left.
    Left,
    /// The driver's right.
    Right,
}

impl Side {
    /// The side of the bike with more room before the edge of the street.
    fn with_more_room(bike: &Transform) -> Self {
        let to_the_middle = -bike.translation.x * bike.right().x;
        if to_the_middle < 0.0 { Self::Left } else { Self::Right }
    }

    /// -1 on the left, and 1 on the right.
    pub(crate) fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// A client who jumped off and runs.
#[derive(Component, Debug)]
pub struct Runner {
    rule: Runaway,
    end: Option<End>,
    /// What they agreed to pay, in FCFA.
    price: i64,
    /// How long ago the chase ended, in seconds.
    since: f32,
}

impl Runner {
    /// How the chase ended, or `None` while the player can still catch the runner.
    #[must_use]
    pub fn end(&self) -> Option<End> {
        self.end
    }

    /// Someone who runs in a test.
    #[cfg(test)]
    pub(crate) fn who_runs() -> Self {
        Self { rule: Runaway::from((10.0, 0.0), (1.0, 0.0)), end: None, price: 300, since: 0.0 }
    }
}

/// The player caught the runner, or lost them.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ChaseOver {
    /// How it ended.
    pub end: End,
    /// What the rule leaves to the driver.
    pub outcome: RunawayOutcome,
}

/// The prices and durations of the game.
#[derive(Resource, Debug, Clone)]
pub struct Prices(pub Tariffs);

/// Lets clients flee, and the player chase them.
pub struct RunawayPlugin;

impl Plugin for RunawayPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChaseOver>()
            .add_systems(PreStartup, read_prices.run_if(not(resource_exists::<Prices>)))
            .add_systems(FixedUpdate, (jump_off, run).chain().after(client::get_off));
    }
}

fn read_prices(mut commands: Commands) -> Result {
    commands.insert_resource(Prices(Tariffs::shipped()?));
    Ok(())
}

type Ridden = (&'static Transform, &'static LinearVelocity);

type Nervous = (
    Entity,
    &'static Transform,
    &'static mut Flees,
    &'static GoesTo,
    &'static Agreed,
    Option<&'static Passenger>,
    Option<&'static Soiled>,
);

pub(crate) fn jump_off(
    mut commands: Commands,
    time: Res<Time>,
    bike: Single<Ridden, With<Bike>>,
    mut clients: Query<Nervous, Without<Bike>>,
) {
    let (bike, velocity) = *bike;
    let ahead = bike::heading(bike);
    for (client, seat, mut flees, goes_to, agreed, who, soiled) in &mut clients {
        let nerves = flees.plan.ride(goes_to.away(bike), velocity.dot(ahead), time.delta_secs());
        let side = flees.clue.unwrap_or_else(|| Side::with_more_room(bike));
        flees.clue = (nerves != Nerves::Quiet).then_some(side);
        if nerves == Nerves::Jumps {
            let place = bike.transform_point(seat.translation);
            let direction = ahead + bike.right() * side.sign() * ASIDE;
            let rule = Runaway::from((place.x, place.z), (direction.x, direction.z));
            commands.entity(client).despawn();
            let mut runner = commands.spawn((
                Name::new("Runner"),
                Runner { rule, end: None, price: agreed.fare().price, since: 0.0 },
                Wades::RUNNER,
                Transform::from_translation(place),
                Visibility::default(),
            ));
            // The mud of the ride stays on their shoes.
            runner.insert(soiled.copied().unwrap_or_default());
            if let Some(&who) = who {
                runner.insert(who);
            }
            info!("a client jumped off without paying");
        }
    }
}

type WhoRuns = (Entity, &'static mut Runner, &'static mut Transform, Option<&'static Passenger>);

/// The bike, and the driver while he is off it.
type Players<'w, 's> =
    (Single<'w, 's, Ridden, With<Bike>>, Option<Single<'w, 's, Ridden, With<OnFoot>>>);
type NotThePlayer = (Without<Bike>, Without<OnFoot>);

pub(crate) fn run(
    mut commands: Commands,
    (time, prices, footing): (Res<Time>, Res<Prices>, Footing),
    (floor, town, ways): (Floor, Res<Town>, Res<WaysHome>),
    (bike, walker): Players,
    mut clients: Query<&mut Client>,
    mut runners: Query<WhoRuns, NotThePlayer>,
    mut over: MessageWriter<ChaseOver>,
) {
    // The driver can also run after them.
    let (player, velocity) = walker.map_or(*bike, |walker| *walker);
    let driver = Pursuer {
        place: (player.translation.x, player.translation.z),
        velocity: (velocity.x, velocity.z),
    };
    let (longest, seconds) = (prices.0.time.chase, time.delta_secs());
    let ground = footing.now();
    for (entity, mut runner, mut place, who) in &mut runners {
        let (x, z) = runner.rule.place();
        let bounds = town.0.open_street(x, z);
        runner.rule.runs_on(ground.grip(place.translation));
        match runner.end {
            None => {
                let others = clients.iter_mut().map(|client| client.into_inner().comfort_mut());
                let end = runner.rule.run(&driver, others, bounds, longest, seconds);
                if let Some(end) = end {
                    let outcome = runner.rule.outcome(end, runner.price, &prices.0);
                    runner.end = Some(end);
                    over.write(ChaseOver { end, outcome });
                    info!("the chase is over: {end:?}, {} FCFA back", outcome.recovered);
                }
            }
            Some(end) => {
                runner.since += seconds;
                if end == End::Gone {
                    runner.rule.run(&driver, [], bounds, longest, seconds);
                }
                let far = place.translation.distance(player.translation) > OUT_OF_MIND;
                let rests = if end == End::Gone { RUNS_FOR } else { BREATHES_FOR };
                let near = place.translation;
                if (far || runner.since > rests)
                    && let Some(home) = ways.walk(&[near], near.xz(), who.copied(), entity, &[])
                {
                    commands.entity(entity).remove::<Runner>().insert(home);
                }
            }
        }
        place.translation = floor.body(runner.rule.place()).translation;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::{comfort::Comfort, relief::Relief};
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{ground::Shape, way_home::find_the_doors};

    /// What a client went through while the player rode at `velocity` for two seconds, and
    /// someone else ran away on the right.
    fn felt_by_the_other_client(velocity: Vec3) -> Comfort {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(250));
        world.insert_resource(time);
        world.insert_resource(Shape(Relief::flat()));
        world.init_resource::<Town>();
        world.run_system_once(find_the_doors).unwrap();
        world.insert_resource(Prices(Tariffs::shipped().unwrap()));
        world.init_resource::<Messages<ChaseOver>>();
        world.spawn((Bike, Transform::default(), LinearVelocity(velocity)));
        world.spawn((Runner::who_runs(), Transform::default()));
        let other = world.spawn(Client::default()).id();
        for _ in 0..8 {
            world.run_system_once(run).unwrap();
        }
        world.get_mut::<Client>(other).unwrap().comfort_mut().clone()
    }

    #[test]
    fn riding_after_the_runner_costs_the_other_client_patience() {
        let mut expected = Comfort::default();
        expected.chase(2.0);
        assert_eq!(felt_by_the_other_client(Vec3::X * 5.0), expected);
    }

    #[test]
    fn riding_away_costs_the_other_client_nothing() {
        assert_eq!(felt_by_the_other_client(Vec3::X * -5.0), Comfort::default());
    }
}
