//! Police checks on the street, by honest officers, corrupt ones and thieves in uniform. Their
//! rule is in `benskin_sim::checkpoint`, and where they can stand is in `benskin_sim::spots`.
//!
//! They are not in `SimulationPlugin`: without this plugin, nobody stops the player.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    Outcome,
    checkpoint::{self, Approach, Fault, Officer, Response},
    parts::{Broken, Part},
    passenger::RIDE_LENGTH,
    spots::{Places, Spot},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    client::Client,
    ground::{Shape, Town},
    headlamp::{self, HeadlampSwitch},
    parts::{self, Damage},
    purse::Purse,
    rivals::Respected,
    runaway::Prices,
    seeds::{Behaviour, Dice, Seeds},
    travel::{MapStage, OnEachMap},
    weather::Day,
};

mod car;
mod colleague;

pub(crate) use car::PLACE as CAR;
pub use car::ServiceCar;

/// Where the officer stands, from the middle of the road, in metres.
pub const BESIDE: f32 = 6.5;
/// After the answer, the officers leave once the player is this far, in metres.
const LEFT_BEHIND: f32 = 80.0;
/// The officers give up on a player who is this far, in metres.
const GONE: f32 = 230.0;
/// A second officer on the way around appears at least this far from the player, in metres: behind
/// a corner, among the houses.
const AROUND_THE_CORNER: f32 = 80.0;

/// A police check. Its origin is the middle of its line, and its `+z` points to where the player
/// comes from.
#[derive(Component, Debug)]
pub struct Check {
    officer: Officer,
    /// Side of the road where the officer stands: -1 or 1, along its own `x`.
    side: f32,
    is_second: bool,
    warned: bool,
    colleague: Transform,
    /// Whether the player had no light in the rain when the officers first saw them.
    lacks_light: bool,
    approach: Approach,
    answer: Option<Response>,
}

impl Check {
    /// A check by this officer. `side` is where they stand along the `x` of the check: only the
    /// sign counts.
    #[must_use]
    pub fn new(officer: Officer, side: f32) -> Self {
        let (side, approach) = (side.signum(), Approach::default());
        Self {
            officer,
            side,
            is_second: false,
            warned: true,
            colleague: colleague::beside(side),
            lacks_light: false,
            approach,
            answer: None,
        }
    }

    /// The same check on the way around another one: no colleague warns the player.
    #[must_use]
    pub fn on_the_way_around(self) -> Self {
        Self { is_second: true, warned: false, ..self }
    }

    /// The same check, and whether a colleague warns the player about it.
    #[must_use]
    pub fn warned(self, warned: bool) -> Self {
        Self { warned, ..self }
    }

    /// Whether a colleague warns the player. Nobody does so for a rival.
    #[must_use]
    pub fn is_warned(&self) -> bool {
        self.warned
    }

    /// Where the colleague who warns stands and looks, in the frame of the check, on level ground.
    #[must_use]
    pub fn colleague(&self) -> &Transform {
        &self.colleague
    }

    /// Whether they wait on the way around another check, where no colleague warns the player.
    #[must_use]
    pub fn is_second(&self) -> bool {
        self.is_second
    }

    /// Who is really standing there.
    #[must_use]
    pub fn officer(&self) -> Officer {
        self.officer
    }

    /// Side of the road where the officer stands: -1 or 1, along the `x` of the check.
    #[must_use]
    pub fn side(&self) -> f32 {
        self.side
    }

    /// What the player did, once it is clear.
    #[must_use]
    pub fn answer(&self) -> Option<Response> {
        self.answer
    }

    /// Whether the officers watch the player, who did not answer yet.
    #[must_use]
    pub fn waits_for_an_answer(&self) -> bool {
        self.answer.is_none() && self.approach.is_watched()
    }
}

/// The player answered a check.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    /// Who it was.
    pub officer: Officer,
    /// What the player did.
    pub response: Response,
    /// Whether the officers saw them ride in the rain without a light.
    pub lacks_light: bool,
    /// What it cost.
    pub outcome: Outcome,
}

/// Decides where checks are, and who does them.
#[derive(Resource, Default)]
struct Luck(Dice);

/// Every place of the map where a check can stand.
#[derive(Resource, Default)]
struct Spots(Places);

/// Puts checks on the street, and lets the player answer them.
pub struct PolicePlugin;

impl Plugin for PolicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Luck>()
            .init_resource::<Seeds>()
            .init_resource::<Spots>()
            .add_observer(car::park)
            .init_resource::<Respected>()
            .add_message::<Checked>()
            .on_each_map(MapStage::Now, || find_the_spots)
            .add_systems(FixedUpdate, (set_up, answer, pack_up).chain().after(parts::take_hits));
    }
}

fn find_the_spots(town: Res<Town>, mut spots: ResMut<Spots>) {
    spots.0 = Places::of(&town.0);
}

/// Whether the police can blame this bike for its light now.
fn lacks_light(day: &Day, switch: HeadlampSwitch, broken: Broken) -> bool {
    checkpoint::lacks_light(day.weather(), switch.0 && !broken.has(Part::Headlamp))
}

/// Each time the player has ridden as far as a ride, there may be a new check on the street ahead:
/// often on a good road, and rarely on a bad one. Its place always changes, so nobody learns it by
/// heart. A second officer may wait for those who turn off.
fn set_up(
    mut commands: Commands,
    time: Res<Time>,
    (shape, spots, day): (Res<Shape>, Res<Spots>, Res<Day>),
    bike: Single<(&Transform, &LinearVelocity, &Damage, &HeadlampSwitch), With<Bike>>,
    checks: Query<(), With<Check>>,
    (seeds, mut luck, mut respected): (Res<Seeds>, ResMut<Luck>, ResMut<Respected>),
    mut ridden: Local<f32>,
) {
    let (place, velocity, damage, switch) = *bike;
    *ridden += velocity.length() * time.delta_secs();
    if *ridden < RIDE_LENGTH || !checks.is_empty() {
        return;
    }
    let (at, way) = (place.translation.xz(), bike::heading(place).xz());
    let ahead = spots.0.ahead(at.into(), way.into());
    // Where no check can stand, the next street decides.
    let luck = luck.0.of(seeds.of(Behaviour::Police));
    let Some(spot) = luck.choice(ahead) else { return };
    *ridden = 0.0;
    let chance =
        damage.0.checkpoint_chance(checkpoint::chance_on(spot.road), headlamp::is_dark(&day));
    if luck.f32() >= checkpoint::chance_for(chance, lacks_light(&day, *switch, damage.0)) {
        return;
    }
    let check = Check::new(Officer::picked(luck.f32()), spot.side).warned(respected.helps(&seeds));
    commands.spawn(check_at(&spots.0, spot, check, &shape));
    if !checkpoint::second_waits(luck.f32()) {
        return;
    }
    let is_hidden =
        |second: &&Spot| (AROUND_THE_CORNER..GONE).contains(&at.distance(second.at.into()));
    let hidden: Vec<_> = spots.0.around(spot).iter().filter(is_hidden).collect();
    if let Some(second) = luck.choice(hidden) {
        let check = Check::new(Officer::picked(luck.f32()), second.side).on_the_way_around();
        commands.spawn(check_at(&spots.0, second, check, &shape));
    }
}

fn check_at(places: &Places, spot: &Spot, check: Check, shape: &Shape) -> impl Bundle + use<> {
    let ((x, z), (right, back)) = (spot.at, spot.from);
    let line = Transform::from_xyz(x, shape.0.height(x, z), z)
        .with_rotation(Quat::from_rotation_y(right.atan2(back)));
    (
        Name::new("Police check"),
        Check { colleague: colleague::of(places, spot, &line), ..check },
        line,
        Visibility::default(),
    )
}

fn answer(
    time: Res<Time>,
    (prices, seeds): (Res<Prices>, Res<Seeds>),
    bike: Single<(&Transform, &LinearVelocity, &Damage, &HeadlampSwitch), With<Bike>>,
    mut checks: Query<(&mut Check, &Transform)>,
    mut clients: Query<&mut Client>,
    (mut purse, mut day, mut luck): (ResMut<Purse>, ResMut<Day>, ResMut<Luck>),
    mut checked: MessageWriter<Checked>,
) {
    let luck = luck.0.of(seeds.of(Behaviour::Police));
    let (place, velocity, damage, switch) = *bike;
    for (mut check, line) in &mut checks {
        if check.answer.is_some() {
            continue;
        }
        let seen = line.rotation.inverse() * (place.translation - line.translation);
        let (before, aside) = (seen.z, seen.x * check.side);
        let speed = velocity.length();
        let was_watched = check.approach.is_watched();
        let answer = check.approach.ride(before, aside, speed, time.delta_secs());
        // Later, it is too late to switch the light on.
        if check.approach.is_watched() && !was_watched {
            check.lacks_light = lacks_light(&day, *switch, damage.0);
        }
        let Some(response) = answer else { continue };
        check.answer = Some(response);
        let officer = check.officer;
        let papers_valid = checkpoint::papers_are_valid(luck.f32());
        let lacks_light = check.lacks_light;
        let fault = Fault::found(papers_valid, clients.iter().count(), lacks_light);
        let escaped = checkpoint::gets_away(luck.f32());
        let tariffs = &prices.0.checkpoint;
        let outcome = checkpoint::resolve(officer, response, fault, escaped, tariffs);
        purse.update(|wallet| wallet.settle(outcome));
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(outcome.delay));
        day.lose(outcome.delay);
        checked.write(Checked { officer, response, lacks_light, outcome });
        info!("a check by an officer ({officer:?}): {response:?}, {outcome:?}");
    }
}

/// A second officer only waits for those who turn off: they leave once the player has answered the
/// first check.
fn pack_up(
    mut commands: Commands,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(Entity, &Check, &Transform)>,
) {
    let first_is_done = checks.iter().any(|(_, it, _)| !it.is_second && it.answer.is_some());
    for (entity, check, line) in &checks {
        let far = bike.translation.distance(line.translation);
        let is_done = check.answer.is_some() || (check.is_second && first_is_done);
        if far > GONE || (is_done && far > LEFT_BEHIND) {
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
        weather::{Sky, Weather},
    };
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const RIDES: usize = 400;

    /// Where checks appear on many rides, seen from a bike at `at` that looks this way and never
    /// gets any further.
    fn checks_met(at: Vec2, way: Vec3, broken: Broken) -> Vec<Transform> {
        all_met(at, way, broken).into_iter().filter(|it| !it.1).map(|it| it.0).collect()
    }

    /// The same, and whether each one waits on the way around another.
    fn all_met(at: Vec2, way: Vec3, broken: Broken) -> Vec<(Transform, bool)> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(200)))
            .insert_resource(Shape(Relief::flat()))
            .init_resource::<Luck>()
            .init_resource::<Seeds>()
            .insert_resource(Day::under(Sky::always(Weather::Dry)))
            .init_resource::<Town>()
            .init_resource::<Spots>()
            .init_resource::<Respected>()
            .add_systems(Startup, find_the_spots)
            .add_systems(Update, set_up);
        // One ride in each step.
        let velocity = LinearVelocity(way * RIDE_LENGTH * 5.1);
        let place = Transform::from_xyz(at.x, 0.0, at.y).looking_to(way, Vec3::Y);
        app.world_mut().spawn((Bike, place, velocity, Damage(broken)));
        app.update();
        let mut met = Vec::new();
        for _ in 0..RIDES {
            app.update();
            let world = app.world_mut();
            let mut checks = world.query::<(Entity, &Transform, &Check)>();
            let found: Vec<_> =
                checks.iter(world).map(|(e, line, check)| (e, *line, check.is_second)).collect();
            for (check, line, is_second) in found {
                met.push((line, is_second));
                world.despawn(check);
            }
        }
        met
    }

    /// A place on a straight road, and the way of a driver there.
    type Ride = (Vec2, Vec3);
    /// The good road to the other towns.
    const GOOD_ROAD: Ride = (Vec2::new(1162.5, -1009.0), Vec3::new(-0.999_014, 0.0, 0.044_401));
    /// The worn main street.
    const WORN_ROAD: Ride = (Vec2::new(0.0, -68.8), Vec3::NEG_Z);

    #[test]
    fn a_check_stands_out_of_sight_and_looks_at_the_player() {
        for (at, way) in [GOOD_ROAD, WORN_ROAD] {
            let met = checks_met(at, way, Broken::default());
            assert!(met.len() > RIDES / 6, "{} checks from {at}", met.len());
            for line in met {
                let ahead = line.translation - Vec3::new(at.x, 0.0, at.y);
                assert!((129.0..=191.0).contains(&ahead.dot(way)), "{ahead}");
                assert!((line.rotation * Vec3::Z).distance(-way) < 1e-3, "{line:?}");
            }
        }
    }

    #[test]
    fn a_second_officer_often_waits_out_of_sight_on_the_way_around() {
        let (at, way) = WORN_ROAD;
        let all = all_met(at, way, Broken::default());
        let seconds: Vec<_> = all.iter().filter(|it| it.1).map(|it| it.0).collect();
        let firsts = all.len() - seconds.len();
        println!("{} seconds for {firsts} checks", seconds.len());
        assert!(seconds.len() * 2 > firsts && seconds.len() * 10 < firsts * 8);
        for line in seconds {
            assert!(line.translation.xz().distance(at) >= AROUND_THE_CORNER, "{line:?}");
        }
    }

    #[test]
    fn the_place_of_a_check_changes() {
        let met = checks_met(GOOD_ROAD.0, GOOD_ROAD.1, Broken::default());
        let same = met.windows(2).filter(|two| two[0].translation == two[1].translation).count();
        assert!(same * 5 < met.len(), "{same} of {} checks where the last one was", met.len());
    }

    #[test]
    fn a_good_road_has_more_checks_than_a_worn_one() {
        let good = checks_met(GOOD_ROAD.0, GOOD_ROAD.1, Broken::default()).len();
        let worn = checks_met(WORN_ROAD.0, WORN_ROAD.1, Broken::default()).len();
        assert!(worn > 0 && good * 5 > worn * 6, "{good} on the good road, {worn} on the worn one");
    }

    #[test]
    fn without_a_mirror_the_player_meets_more_checks() {
        let [whole, broken] = [Broken::default(), Broken::default().with(Part::Mirror)]
            .map(|bike| checks_met(GOOD_ROAD.0, GOOD_ROAD.1, bike).len());
        assert!(broken * 5 > whole * 6, "{broken} without a mirror, {whole} with it");
    }
}
