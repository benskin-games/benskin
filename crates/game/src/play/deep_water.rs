//! What water does to the player: a brook slows a bike and a walker down, and in deep water both sink and
//! drift down the river, then find themselves on the bank again, or on the boardwalk they fell from. It
//! costs nothing. After a torrential rain, a brook is deep too. Whoever was nowhere safe on this map yet
//! comes to the nearest [`bank`], so that nobody stays in the water.

use avian3d::prelude::*;
use benskin_sim::water::WADED;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    bike_motion::OnStand,
    ground::{Shape, Town},
    knock::Knocked,
    on_foot::{self, OnFoot},
    play::groves::Groves,
    river_level::RiverLevel,
    stir::Stirs,
    travel::{self, MapStage, OnEachMap},
};

mod bank;

/// How long someone sinks before they are on the bank again, in seconds.
const SINKS: f32 = 2.4;
/// How fast they sink, in metres per second.
const SINKING: f32 = 0.7;
/// How quickly deep water stops them and carries them along, per second.
const STOPS: f32 = 3.0;
/// The top speed through a brook, in metres per second, and how quickly the water brings a faster
/// one down to it, per second.
const WADING: f32 = 4.0;
const SLOWS: f32 = 3.0;
/// They are in the water once they are this far under its surface, in metres.
const IN_IT: f32 = 0.1;
/// A bike is longer than the narrow river is wide, so it can hang between the banks, above the water.
/// Below this height, over deep water, it does not get out by itself.
const HANGS: f32 = -0.3;
/// Someone is safe this far from every bank, in metres.
const SAFE: f32 = 1.5;
/// Someone on a deck is safe this far from its edge, in metres. A boardwalk is 2.5 m wide.
const SAFE_ON_PLANKS: f32 = 0.6;
/// How hard a bike or a person hits the water, as in [`Stirs`].
const SPLASH: f32 = 1.0;

/// Where the player was last safe from the water, and which way they looked.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct LastSafe(pub(crate) Option<Transform>);

/// The player is in deep water, for so many seconds.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Sinks(pub f32);

/// Lets water slow the player down and take them.
pub struct DeepWaterPlugin;

impl Plugin for DeepWaterPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Stirs>()
            .register_required_components::<Bike, LastSafe>()
            .register_required_components::<OnFoot, LastSafe>()
            .on_each_map(MapStage::Before, || forget)
            .add_systems(FixedUpdate, sink.after(bike::drive).after(on_foot::walk));
    }
}

/// A safe place on the last map is no place on this one.
fn forget(mut commands: Commands, mut players: Query<(Entity, &mut LastSafe)>) {
    for (player, mut safe) in &mut players {
        safe.0 = None;
        commands.entity(player).remove::<Sinks>();
    }
}

/// The same place, looking back to where one came from.
fn turned_back(place: Transform) -> Transform {
    let ahead = bike::heading(&place);
    place.with_rotation(bike::looking(-ahead.xz()))
}

/// The speed that water of this depth leaves after a step, on the ground. Deep water carries them
/// along with its `current`.
fn slowed(velocity: Vec2, depth: f32, current: Vec2, seconds: f32) -> Vec2 {
    let speed = velocity.length();
    if depth > WADED {
        return current + (velocity - current) * (-STOPS * seconds).exp();
    }
    let most = WADING / (depth / WADED).clamp(0.3, 1.0);
    if speed <= most {
        return velocity;
    }
    velocity * ((most + (speed - most) * (-SLOWS * seconds).exp()) / speed)
}

type Wet = (
    Entity,
    &'static mut Transform,
    &'static mut LinearVelocity,
    Has<OnFoot>,
    &'static mut LastSafe,
    Option<&'static mut Sinks>,
);
type Player = (Or<(With<Bike>, With<OnFoot>)>, Without<OnStand>);

/// The map around the water. A test may have none.
type Land<'w> = (Option<Res<'w, Town>>, Option<Res<'w, Shape>>, Option<Res<'w, Groves>>);

/// Where someone at this place in the water gets out who was nowhere safe before: on the nearest bank
/// with room, looking away from the water, or else where everyone comes to the map.
fn out_of_the_water((town, shape, groves): &Land, from: Vec2, walks: bool) -> Option<Transform> {
    let (town, shape) = (town.as_ref()?, shape.as_ref()?);
    let groves = groves.as_ref().and_then(|groves| groves.ready());
    let bank = bank::nearest(town.0.shown(), groves.map(AsRef::as_ref), from);
    let place = bank.map_or_else(
        || travel::first_place(&town.0, shape, None),
        |at| bike::standing(shape, at.x, at.y).with_rotation(bike::looking(at - from)),
    );
    let Vec3 { x, z, .. } = place.translation;
    Some(if walks { place.with_translation(on_foot::standing(shape, x, z)) } else { place })
}

fn sink(
    mut commands: Commands,
    time: Res<Time>,
    (level, land): (RiverLevel, Land),
    mut players: Query<Wet, Player>,
    mut stirs: MessageWriter<Stirs>,
) {
    let Some(waters) = level.waters() else { return };
    let seconds = time.delta_secs();
    for (player, mut place, mut velocity, walks, mut safe, sinks) in &mut players {
        let Vec3 { x, z, .. } = place.translation;
        let foot = place.translation.y - if walks { on_foot::HEIGHT } else { bike::SIZE.y } / 2.0;
        let is_on_planks = || foot > HANGS && waters.has_planks_around(x, z, SAFE_ON_PLANKS);
        if !waters.is_near(x, z, SAFE) || is_on_planks() {
            safe.0 = Some(*place);
            if sinks.is_some() {
                commands.entity(player).remove::<Sinks>();
            }
            continue;
        }
        let depth = level.depth(place.translation.xz());
        let is_deep = depth > WADED;
        if depth > 0.0 && foot <= level.surface(place.translation.xz()) - IN_IT.min(depth / 2.0) {
            let current = if is_deep { level.current(place.translation.xz()) } else { Vec2::ZERO };
            let slow = slowed(velocity.xz(), depth, current, seconds);
            (velocity.x, velocity.z) = (slow.x, slow.y);
            if is_deep {
                velocity.y = velocity.y.max(-SINKING);
            }
        }
        // Nobody rides or walks out of it, so once they sink, the time always runs.
        if sinks.is_none() && (!is_deep || foot > HANGS + level.hill(place.translation.xz())) {
            continue;
        }
        let before = sinks.as_ref().map_or(0.0, |sinks| sinks.0);
        match sinks {
            Some(mut sinks) => sinks.0 += seconds,
            None => {
                commands.entity(player).insert(Sinks(seconds));
                stirs.write(Stirs { at: place.translation.xz(), strength: SPLASH });
            }
        }
        if before < SINKS {
            continue;
        }
        info!("the water at {x}, {z} is too deep: the player is on the bank again");
        let bank = || out_of_the_water(&land, place.translation.xz(), walks);
        if let Some(dry) = safe.0.map(turned_back).or_else(bank) {
            *place = dry;
        }
        velocity.0 = Vec3::ZERO;
        commands.entity(player).remove::<(Sinks, Knocked)>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 64.0;

    fn after_a_second(speed: f32, depth: f32) -> f32 {
        let slowed = |velocity, _| slowed(velocity, depth, Vec2::ZERO, STEP);
        (0..64).fold(Vec2::X * speed, slowed).length()
    }

    #[test]
    fn a_brook_slows_a_fast_bike_and_no_walker() {
        assert!((4.0..5.0).contains(&after_a_second(15.0, WADED)));
        assert_eq!(after_a_second(1.6, WADED), 1.6);
        assert!(after_a_second(15.0, 0.2) > after_a_second(15.0, WADED));
    }

    #[test]
    fn deep_water_stops_anyone() {
        assert!(after_a_second(15.0, 2.0) < 1.0);
    }

    #[test]
    fn deep_water_carries_them_along() {
        let current = Vec2::new(0.0, 1.5);
        let drifts = (0..64).fold(Vec2::ZERO, |velocity, _| slowed(velocity, 2.0, current, STEP));
        assert!(drifts.y > 1.2 && drifts.x == 0.0, "{drifts}");
        assert_eq!(slowed(Vec2::ZERO, WADED, current, STEP), Vec2::ZERO, "one stands in a brook");
    }
}
