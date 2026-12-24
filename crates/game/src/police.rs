//! Police checks on the street, by honest officers, corrupt ones and thieves in uniform. Their
//! rule is in `benskin_sim::checkpoint`.
//!
//! They are not in `SimulationPlugin`: without this plugin, nobody stops the player.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    Outcome,
    checkpoint::{self, Approach, Officer, Response},
    passenger::RIDE_LENGTH,
};
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::{self, Bike},
    client::Client,
    ground::Shape,
    parts::{self, Damage},
    purse::Purse,
    runaway::Prices,
    street,
    weather::Day,
};

/// Where the officer stands, from the middle of the road, in metres.
pub const BESIDE: f32 = 7.0;
/// Quality of the road for the police. Every road counts the same until the police know the map
/// (#27).
const ROAD: f32 = 0.5;
/// A check appears at least this far from the player, and up to `SOMEWHERE` further, in metres.
const OUT_OF_SIGHT: f32 = 130.0;
const SOMEWHERE: f32 = 60.0;
/// How close to the end of the street a check can be, in metres.
const END: f32 = street::HALF_LENGTH - 40.0;
/// After the answer, the officers leave once the player is this far, in metres.
const LEFT_BEHIND: f32 = 80.0;
/// The officers give up on a player who is this far, in metres.
const GONE: f32 = 230.0;
/// The same seed always gives the same checks.
const SEED: u64 = 27;

/// A police check on the street.
#[derive(Component, Debug)]
pub struct Check {
    officer: Officer,
    /// Side of the road where the officer stands: -1 or 1, along `x`.
    side: f32,
    /// Where the player comes from: -1 or 1, along `z`.
    from: f32,
    approach: Approach,
    answer: Option<Response>,
}

impl Check {
    /// A check by this officer. `side` is where they stand along `x`, and `from` is where the
    /// player comes from along `z`: only the sign counts.
    #[must_use]
    pub fn new(officer: Officer, side: f32, from: f32) -> Self {
        let (side, from) = (side.signum(), from.signum());
        Self { officer, side, from, approach: Approach::default(), answer: None }
    }

    /// Who is really standing there.
    #[must_use]
    pub fn officer(&self) -> Officer {
        self.officer
    }

    /// Side of the road where the officer stands: -1 or 1, along `x`.
    #[must_use]
    pub fn side(&self) -> f32 {
        self.side
    }

    /// Where the player comes from: -1 or 1, along `z`.
    #[must_use]
    pub fn from(&self) -> f32 {
        self.from
    }

    /// What the player did, once it is clear.
    #[must_use]
    pub fn answer(&self) -> Option<Response> {
        self.answer
    }
}

/// The player answered a check.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    /// Who it was.
    pub officer: Officer,
    /// What the player did.
    pub response: Response,
    /// What it cost.
    pub outcome: Outcome,
}

/// Decides where checks are, and who does them.
#[derive(Resource)]
struct Luck(Rng);

/// Puts checks on the street, and lets the player answer them.
pub struct PolicePlugin;

impl Plugin for PolicePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Luck(Rng::with_seed(SEED)))
            .add_message::<Checked>()
            .add_systems(FixedUpdate, (set_up, answer, pack_up).chain().after(parts::take_hits));
    }
}

/// Each time the player has ridden as far as a ride, there may be a new check somewhere ahead. Its
/// place always changes, so nobody learns it by heart.
fn set_up(
    mut commands: Commands,
    time: Res<Time>,
    shape: Res<Shape>,
    bike: Single<(&Transform, &LinearVelocity, &Damage), With<Bike>>,
    checks: Query<(), With<Check>>,
    mut luck: ResMut<Luck>,
    mut ridden: Local<f32>,
) {
    let (place, velocity, damage) = *bike;
    *ridden += velocity.length() * time.delta_secs();
    // The police only stand on the main street.
    let on_the_main_street = place.translation.x.abs() < street::WIDTH / 2.0;
    if *ridden < RIDE_LENGTH || !on_the_main_street {
        return;
    }
    *ridden = 0.0;
    let chance = damage.0.checkpoint_chance(checkpoint::chance_on(ROAD));
    if luck.0.f32() >= chance || !checks.is_empty() {
        return;
    }
    let ahead = bike::heading(place).z.signum();
    let far = OUT_OF_SIGHT + SOMEWHERE * luck.0.f32();
    let there = |way: f32| place.translation.z + way * far;
    // At the end of the street the player has to turn around.
    let Some(way) = [ahead, -ahead].into_iter().find(|&way| there(way).abs() < END) else {
        return;
    };
    let side = if luck.0.bool() { 1.0 } else { -1.0 };
    let check = Check::new(Officer::picked(luck.0.f32()), side, -way);
    let z = there(way);
    commands.spawn((
        Name::new("Police check"),
        check,
        Transform::from_xyz(0.0, shape.0.height(0.0, z), z),
        Visibility::default(),
    ));
}

fn answer(
    time: Res<Time>,
    prices: Res<Prices>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut checks: Query<(&mut Check, &Transform)>,
    mut clients: Query<&mut Client>,
    (mut purse, mut day, mut luck): (ResMut<Purse>, ResMut<Day>, ResMut<Luck>),
    mut checked: MessageWriter<Checked>,
) {
    let (place, velocity) = *bike;
    for (mut check, line) in &mut checks {
        if check.answer.is_some() {
            continue;
        }
        let before = (place.translation.z - line.translation.z) * check.from;
        let aside = place.translation.x * check.side;
        let speed = velocity.length();
        let answer = check.approach.ride(before, aside, speed, time.delta_secs());
        let Some(response) = answer else { continue };
        check.answer = Some(response);
        let officer = check.officer;
        let papers_valid = checkpoint::papers_are_valid(luck.0.f32());
        let escaped = checkpoint::gets_away(luck.0.f32());
        let tariffs = &prices.0.checkpoint;
        let outcome = checkpoint::resolve(officer, response, papers_valid, escaped, tariffs);
        purse.update(|wallet| wallet.settle(outcome));
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(outcome.delay));
        day.lose(outcome.delay);
        checked.write(Checked { officer, response, outcome });
        info!("a check by an officer ({officer:?}): {response:?}, {outcome:?}");
    }
}

fn pack_up(
    mut commands: Commands,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(Entity, &Check, &Transform)>,
) {
    for (entity, check, line) in &checks {
        let far = bike.translation.distance(line.translation);
        if far > GONE || (check.answer.is_some() && far > LEFT_BEHIND) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::{
        parts::{Broken, Part},
        relief::Relief,
    };
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const RIDES: usize = 400;

    /// How far away each check appears on many rides, seen from a bike at `z` that never gets any
    /// further.
    fn checks_met(z: f32, broken: Broken) -> Vec<f32> {
        checks_met_at(Vec3::new(0.0, 0.0, z), broken)
    }

    fn checks_met_at(at: Vec3, broken: Broken) -> Vec<f32> {
        let z = at.z;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(200)))
            .insert_resource(Shape(Relief::flat()))
            .insert_resource(Luck(Rng::with_seed(SEED)))
            .add_systems(Update, set_up);
        // One ride in each step.
        let velocity = LinearVelocity(Vec3::NEG_Z * RIDE_LENGTH * 5.1);
        app.world_mut().spawn((Bike, Transform::from_translation(at), velocity, Damage(broken)));
        app.update();
        let mut met = Vec::new();
        for _ in 0..RIDES {
            app.update();
            let world = app.world_mut();
            let mut checks = world.query_filtered::<(Entity, &Transform), With<Check>>();
            let found: Vec<_> =
                checks.iter(world).map(|(check, place)| (check, place.translation.z)).collect();
            for (check, place) in found {
                assert!(place.abs() < END, "a check at {place}, past the end of the street");
                met.push(place - z);
                world.despawn(check);
            }
        }
        met
    }

    #[test]
    fn one_ride_in_five_meets_a_check_somewhere_else_and_out_of_sight() {
        let met = checks_met(0.0, Broken::default());
        assert!((RIDES / 7..RIDES / 4).contains(&met.len()), "{} checks", met.len());
        assert!(met.iter().all(|far| (-190.0..=-130.0).contains(far)), "{met:?}");
        assert!(met.windows(2).all(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn no_check_appears_for_a_player_in_another_street() {
        assert_eq!(checks_met_at(Vec3::new(120.0, 0.0, 0.0), Broken::default()), Vec::<f32>::new());
    }

    #[test]
    fn at_the_end_of_the_street_the_check_is_on_the_way_back() {
        let met = checks_met(-250.0, Broken::default());
        assert!(!met.is_empty() && met.iter().all(|far| *far >= OUT_OF_SIGHT), "{met:?}");
    }

    #[test]
    fn without_a_mirror_the_player_meets_more_checks() {
        let whole = checks_met(0.0, Broken::default()).len();
        let broken = checks_met(0.0, Broken::default().with(Part::Mirror)).len();
        assert!(broken * 5 > whole * 6, "{broken} without a mirror, {whole} with it");
    }
}
