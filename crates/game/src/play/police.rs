//! Police checks on the street, by honest officers, corrupt ones and thieves in uniform. Their
//! rule is in `benskin_sim::checkpoint`, and where they can stand is in `benskin_sim::spots`.
//!
//! They are not in `SimulationPlugin`: without this plugin, nobody stops the player.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    checkpoint::{self, Approach, Fault, Officer, Response},
    parts::{Broken, Part},
    spots::{ON_PLANKS, Places, Spot},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    client::Client,
    drunk::HowDrunk,
    ground::{Shape, Town},
    headlamp::{self, HeadlampSwitch},
    in_view::InView,
    parts::{self, Damage},
    purse::Purse,
    rivals::Respected,
    runaway::Prices,
    seeds::{Behaviour, Dice, Seeds},
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    weather::Day,
    witnesses::Witnesses,
};

mod car;
mod checked;
mod colleague;

pub(crate) use car::PLACE as CAR;
pub use car::ServiceCar;
pub use checked::Checked;

/// Where the officer stands beside a road, from its middle, in metres. See also [`Check::beside`].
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
    /// Whether they stand on a boardwalk.
    on_planks: bool,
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
            on_planks: false,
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

    /// Thieves in uniform on a boardwalk. They stand closer together, and no colleague warns the player.
    #[must_use]
    pub fn on_planks(side: f32) -> Self {
        Self { warned: false, on_planks: true, ..Self::new(Officer::Impostor, side) }
    }

    /// Whether they stand on a boardwalk.
    #[must_use]
    pub fn is_on_planks(&self) -> bool {
        self.on_planks
    }

    /// From the middle of the road to the officer, in metres.
    #[must_use]
    pub fn beside(&self) -> f32 {
        if self.on_planks { ON_PLANKS } else { BESIDE }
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
            .init_resource::<HowDrunk>()
            .init_resource::<Witnesses>()
            .add_message::<Checked>()
            .makes_ahead::<Spots>()
            .on_each_map(MapStage::Now, || find_the_spots)
            .add_systems(FixedUpdate, (set_up, answer, pack_up).chain().after(parts::take_hits));
    }
}

impl OfAMap for Spots {
    fn of(town: &Town, _: &Shape) -> Self {
        Self(Places::of(&town.0))
    }
}

fn find_the_spots(map: ThisMap, mut spots: ResMut<Spots>) {
    *spots = map.part();
}

/// Whether the police can blame this bike for its light now.
fn lacks_light(day: &Day, switch: HeadlampSwitch, broken: Broken) -> bool {
    checkpoint::lacks_light(day.weather(), switch.0 && !broken.has(Part::Headlamp))
}

/// Each time the player has ridden far enough, there may be a new check on the street ahead:
/// often on a good road, and rarely on a bad one. Its place always changes, so nobody learns it by
/// heart. A second officer may wait for those who turn off.
fn set_up(
    mut commands: Commands,
    time: Res<Time>,
    (shape, spots, day, town): (Res<Shape>, Res<Spots>, Res<Day>, Res<Town>),
    bike: Single<(&Transform, &LinearVelocity, &Damage, &HeadlampSwitch), With<Bike>>,
    checks: Query<(), With<Check>>,
    (seeds, mut luck, mut respected): (Res<Seeds>, ResMut<Luck>, ResMut<Respected>),
    mut ridden: Local<f32>,
) {
    let (place, velocity, damage, switch) = *bike;
    *ridden += velocity.length() * time.delta_secs();
    if *ridden < spots.0.apart || !checks.is_empty() {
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
    if spot.on_planks {
        commands.spawn(check_at(&spots.0, spot, Check::on_planks(spot.side), &shape));
        return;
    }
    let who = |roll| Officer::picked_in(town.0.region, roll);
    let check = Check::new(who(luck.f32()), spot.side).warned(respected.helps(&seeds));
    commands.spawn(check_at(&spots.0, spot, check, &shape));
    if !checkpoint::second_waits(luck.f32()) {
        return;
    }
    let is_hidden =
        |second: &&Spot| (AROUND_THE_CORNER..GONE).contains(&at.distance(second.at.into()));
    let hidden: Vec<_> = spots.0.around(spot).iter().filter(is_hidden).collect();
    if let Some(second) = luck.choice(hidden) {
        let check = Check::new(who(luck.f32()), second.side).on_the_way_around();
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

type Ridden = (
    &'static Transform,
    &'static LinearVelocity,
    &'static Damage,
    &'static HeadlampSwitch,
    &'static Fitted,
);

fn answer(
    time: Res<Time>,
    (prices, seeds, drunk): (Res<Prices>, Res<Seeds>, Res<HowDrunk>),
    bike: Single<Ridden, With<Bike>>,
    mut checks: Query<(&mut Check, &Transform)>,
    mut clients: Query<&mut Client>,
    (mut purse, mut day): (ResMut<Purse>, ResMut<Day>),
    (mut luck, mut witnesses): (ResMut<Luck>, ResMut<Witnesses>),
    mut checked: MessageWriter<Checked>,
) {
    let luck = luck.0.of(seeds.of(Behaviour::Police));
    let (place, velocity, damage, switch, fitted) = *bike;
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
        let crowd = fitted.0.rides().crowd(clients.iter().count());
        let fault = Fault::found(papers_valid, crowd, lacks_light, drunk.0);
        let escaped = checkpoint::gets_away(luck.f32(), drunk.0);
        let tariffs = &prices.0.checkpoint;
        let outcome = checkpoint::resolve(officer, response, fault, escaped, tariffs);
        let met = (officer, response);
        let (outcome, fled) = witnesses.0.at_a_check(met, escaped, outcome, &prices.0);
        purse.update(|wallet| wallet.settle(outcome));
        clients.iter_mut().for_each(|mut client| client.comfort_mut().wait(outcome.delay));
        day.lose(outcome.delay);
        let smells = drunk.0.smells();
        checked.write(Checked { officer, response, lacks_light, smells, fled, outcome });
        info!("a check by an officer ({officer:?}): {response:?}, {outcome:?}");
    }
}

/// A second officer only waits for those who turn off: they leave once the player has answered the
/// first check.
fn pack_up(
    mut commands: Commands,
    (bike, seen): (Single<&Transform, With<Bike>>, Option<Res<InView>>),
    checks: Query<(Entity, &Check, &Transform)>,
) {
    let first_is_done = checks.iter().any(|(_, it, _)| !it.is_second && it.answer.is_some());
    let is_seen = |line: &Transform| seen.as_ref().is_some_and(|it| it.sees(line.translation.xz()));
    for (entity, check, line) in &checks {
        let far = bike.translation.distance(line.translation);
        let is_done = check.answer.is_some() || (check.is_second && first_is_done);
        if far > GONE || (is_done && far > LEFT_BEHIND && !is_seen(line)) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests;
