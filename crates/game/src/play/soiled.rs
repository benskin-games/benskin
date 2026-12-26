//! Mud on the player's bike, and on the shoes of the driver and his clients, when they go through
//! water. The rule is in `benskin_sim::dirt`, and `mud_view` shows it.
//!
//! A brook rinses it off, and everyone is clean in the morning.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    dirt::{Dirt, Ground},
    soil::Soils,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{self, Bike},
    client::Client,
    ground::{Shape, Town},
    on_foot::{self, OnFoot},
    runaway::Runner,
    stir::Waters,
    way_home::WalksHome,
    weather::DaysBefore,
};

/// The mud on the bike, or on the shoes of a client.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Soiled(pub Dirt);

/// The mud on the shoes of the driver, on the bike and off it.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct DriverShoes(pub Dirt);

/// The place of someone on foot in the last step.
#[derive(Component, Debug, Clone, Copy)]
struct Stood(Vec2);

/// Who moves further than this in one step did not walk there, in metres.
const JUMP: f32 = 1.0;

/// Lets water dirty the bike and the shoes.
pub(crate) struct SoiledPlugin;

impl Plugin for SoiledPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DriverShoes>()
            .register_required_components::<Bike, Soiled>()
            .register_required_components::<Client, Soiled>()
            .add_systems(
                FixedUpdate,
                (
                    wash.run_if(resource_exists::<DaysBefore>),
                    ride.run_if(on_foot::on_the_bike).after(bike::drive),
                    walk.after(on_foot::walk),
                )
                    .chain(),
            );
    }
}

/// The water, and the earth under it.
#[derive(SystemParam)]
struct Mud<'w, 's> {
    waters: Waters<'w, 's>,
    shape: Option<Res<'w, Shape>>,
    town: Option<Res<'w, Town>>,
}

impl Mud<'_, '_> {
    /// Whether a river or the sea flows here, and not under a bridge.
    fn rinses(&self, at: Vec2) -> bool {
        self.town.as_ref().is_some_and(|town| {
            let waters = &town.0.waters;
            waters.depth(at.x, at.y) > 0.0 && waters.bridge_at(at.x, at.y).is_none()
        })
    }

    /// What is under someone here, and which soils lie there. Nothing where no water stands.
    fn under(&self, at: Vec2) -> Option<(Ground, Soils)> {
        let (wetness, in_a_puddle) = (self.waters.wetness(), self.waters.at(at).is_some());
        if wetness <= 0.0 && !in_a_puddle {
            return None;
        }
        let soils = self.town.as_ref()?.0.soils();
        let surface = self.shape.as_ref()?.0.surface(at.x, at.y);
        let drinks = soils.drinks(at.x, at.y);
        Some((Ground { in_a_puddle, surface, wetness, drinks }, soils))
    }
}

/// How much of each soil lies at a place.
fn lies(soils: &Soils, at: Vec2, dirt: &mut Dirt, share: f32) {
    dirt.add(share, |soil| soils.mix(at.x, at.y, |it| f32::from(u8::from(it == soil))));
}

/// The wheels throw mud on the bike and on the shoes of everyone on it.
fn ride(
    time: Res<Time>,
    mud: Mud,
    bike: Single<(&Transform, &LinearVelocity, &mut Soiled), With<Bike>>,
    mut clients: Query<&mut Soiled, (With<Client>, Without<Bike>)>,
    mut driver: ResMut<DriverShoes>,
) {
    let (place, velocity, mut bike) = bike.into_inner();
    let speed = velocity.0.xz().length();
    let metres = speed * time.delta_secs();
    let ahead = bike::heading(place) * (bike::WHEELBASE / 2.0);
    let wheels = [place.translation + ahead, place.translation - ahead].map(Vec3::xz);
    if metres > 0.0 && mud.rinses(place.translation.xz()) {
        let shoes = clients.iter_mut().map(|client| &mut client.into_inner().0);
        shoes.chain([&mut bike.0, &mut driver.0]).for_each(|dirt| dirt.rinse(metres));
        return;
    }
    // The wheel in the deeper water counts.
    let thrown = wheels.into_iter().filter_map(|at| {
        let (ground, soils) = mud.under(at)?;
        Some((ground.throws(metres, speed), at, soils))
    });
    let Some((share, at, soils)) = thrown.max_by(|a, b| a.0.total_cmp(&b.0)) else { return };
    if share <= 0.0 {
        return;
    }
    let shoes = clients.iter_mut().map(|client| &mut client.into_inner().0);
    for dirt in shoes.chain([&mut bike.0, &mut driver.0]) {
        lies(&soils, at, dirt, share);
    }
}

type OnTheirFeet = Or<(With<OnFoot>, With<WalksHome>, With<Runner>)>;
type Walker =
    (Entity, &'static Transform, Option<&'static Stood>, Option<&'static mut Soiled>, Has<OnFoot>);

/// Feet get dirty in the water that they step into.
fn walk(
    mut commands: Commands,
    time: Res<Time>,
    mud: Mud,
    mut walkers: Query<Walker, OnTheirFeet>,
    mut driver: ResMut<DriverShoes>,
) {
    let seconds = time.delta_secs();
    for (walker, place, stood, soiled, is_the_driver) in &mut walkers {
        let at = place.translation.xz();
        let metres = stood.map_or(0.0, |stood| stood.0.distance(at));
        // They may leave the street in the same step.
        commands.entity(walker).try_insert(Stood(at));
        if seconds <= 0.0 || metres <= 0.0 || metres > JUMP {
            continue;
        }
        let dirt = match soiled {
            _ if is_the_driver => &mut driver.0,
            Some(soiled) => &mut soiled.into_inner().0,
            None => continue,
        };
        if mud.rinses(at) {
            dirt.rinse(metres);
        } else if let Some((ground, soils)) = mud.under(at) {
            lies(&soils, at, dirt, ground.soils_a_foot(metres, metres / seconds));
        }
    }
}

/// A new day starts clean.
fn wash(days: Res<DaysBefore>, mut soiled: Query<&mut Soiled>, mut driver: ResMut<DriverShoes>) {
    if !days.is_changed() || days.is_added() {
        return;
    }
    for mut one in &mut soiled {
        one.set_if_neq(Soiled::default());
    }
    driver.set_if_neq(DriverShoes::default());
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::soil::Soil;
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{hazard::Puddle, weather::Wetness};

    /// A street with a puddle at its start, a bike with one client, and a step of a tenth of a second.
    fn street(wetness: f32, speed: f32) -> (World, Entity, Entity) {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(100));
        world.insert_resource(time);
        world.insert_resource(Wetness(wetness));
        world.init_resource::<Town>();
        world.init_resource::<Shape>();
        world.init_resource::<DriverShoes>();
        world.spawn((Puddle, Transform::default(), Visibility::Inherited));
        let velocity = LinearVelocity(Vec3::NEG_Z * speed);
        let bike = world.spawn((Bike, Transform::default(), velocity, Soiled::default())).id();
        let client = world.spawn((Client::default(), Soiled::default())).id();
        (world, bike, client)
    }

    fn amount(world: &World, of: Entity) -> f32 {
        world.get::<Soiled>(of).unwrap().0.amount()
    }

    #[test]
    fn a_puddle_dirties_the_bike_and_the_shoes_of_the_driver_and_the_client() {
        let (mut world, bike, client) = street(0.0, 9.0);
        world.run_system_once(ride).unwrap();
        let dirty = amount(&world, bike);
        assert!(dirty > 0.0);
        assert_eq!(amount(&world, client), dirty);
        assert_eq!(world.resource::<DriverShoes>().0.amount(), dirty);
    }

    #[test]
    fn a_dry_street_and_a_bike_that_stands_stay_clean() {
        for (wetness, speed, x) in [(0.0, 9.0, 40.0), (1.0, 0.0, 0.0)] {
            let (mut world, bike, _) = street(wetness, speed);
            world.get_mut::<Transform>(bike).unwrap().translation.x = x;
            world.run_system_once(ride).unwrap();
            assert_eq!(amount(&world, bike), 0.0);
        }
    }

    #[test]
    fn a_brook_rinses_the_bike_and_the_shoes() {
        let (mut world, bike, client) = street(0.0, 9.0);
        let town = world.resource::<Town>().0.clone();
        let wet = |x: &f32| {
            town.waters.depth(*x, -100.0) > 0.0 && town.waters.bridge_at(*x, -100.0).is_none()
        };
        let x = (-700..700_i16).map(f32::from).find(wet).unwrap();
        world.get_mut::<Transform>(bike).unwrap().translation = Vec3::new(x, 0.0, -100.0);
        for who in [bike, client] {
            world.get_mut::<Soiled>(who).unwrap().0 = Dirt::of(Soil::RedClay, 0.8);
        }
        world.run_system_once(ride).unwrap();
        assert!(amount(&world, bike) < 0.8 && amount(&world, client) < 0.8);
    }

    #[test]
    fn the_mud_is_of_the_earth_that_lies_there() {
        let (mut world, bike, _) = street(1.0, 9.0);
        world.run_system_once(ride).unwrap();
        let soils = world.resource::<Town>().0.soils();
        let dirt = world.get::<Soiled>(bike).unwrap().0;
        for (soil, share) in dirt.mix() {
            let lies = soils.mix(0.0, 0.0, |it| f32::from(u8::from(it == soil)));
            assert!((share - lies).abs() < 0.05, "{soil:?}: {share}, not {lies}");
        }
    }

    #[test]
    fn the_driver_dirties_his_shoes_on_foot_and_the_bike_stays_clean() {
        let (mut world, bike, _) = street(0.0, 0.0);
        let driver = world.spawn((OnFoot { view: 0.0 }, Transform::default())).id();
        for step in 0..4_u8 {
            world.get_mut::<Transform>(driver).unwrap().translation.z = f32::from(step) * 0.1;
            world.run_system_once(walk).unwrap();
        }
        assert!(world.resource::<DriverShoes>().0.amount() > 0.0);
        assert_eq!(amount(&world, bike), 0.0);
    }

    #[test]
    fn a_client_who_runs_away_dirties_their_shoes() {
        let (mut world, bike, _) = street(0.0, 0.0);
        let runner =
            world.spawn((Runner::who_runs(), Transform::default(), Soiled::default())).id();
        for step in 0..4_u8 {
            world.get_mut::<Transform>(runner).unwrap().translation.z = f32::from(step) * 0.1;
            world.run_system_once(walk).unwrap();
        }
        assert!(amount(&world, runner) > 0.0);
        assert_eq!(amount(&world, bike), 0.0);
    }

    #[test]
    fn everything_is_clean_in_the_morning() {
        let (mut world, bike, client) = street(1.0, 9.0);
        for who in [bike, client] {
            world.get_mut::<Soiled>(who).unwrap().0 = Dirt::of(Soil::RedClay, 0.8);
        }
        world.resource_mut::<DriverShoes>().0 = Dirt::of(Soil::RedClay, 0.8);
        world.init_resource::<DaysBefore>();
        let wash = world.register_system(wash);
        world.run_system(wash).unwrap();
        assert!(amount(&world, bike) > 0.7);
        world.resource_mut::<DaysBefore>().0 += 1;
        world.run_system(wash).unwrap();
        assert_eq!((amount(&world, bike), amount(&world, client)), (0.0, 0.0));
        assert_eq!(world.resource::<DriverShoes>().0.amount(), 0.0);
    }
}
