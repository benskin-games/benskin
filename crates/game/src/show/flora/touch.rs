//! Grass and leaves that the player rides or walks through. They bend away from the wheel, and rise again
//! behind it.

use benskin_sim::map::{HALF_WIDTH, Map};
use bevy::prelude::*;

use super::leafy::{Leafy, PlantPaint};
use crate::{
    ground::{Shape, Town},
    on_foot::{OnFoot, Player},
    travel::{Journey, MapStage, OnEachMap, Over, RidesOver, rides_over},
};

/// The places that the shader knows. The player went from the last one to the first one.
pub(super) const PLACES: usize = 8;
/// After so many seconds, a plant stands as before.
const RISES: f32 = 3.2;
/// From one place to the next, in seconds. All of them together last as long as a plant takes to rise.
const EVERY: f32 = RISES / (PLACES - 2) as f32;
/// Nobody rides this far in one frame, in metres.
const JUMP: f32 = 6.0;
/// How far a plant is that still bends, in metres.
const BESIDE_A_BIKE: f32 = 1.3;
const BESIDE_A_WALKER: f32 = 0.8;
/// From the middle of the bike to its front wheel, in metres.
const FRONT: f32 = 0.7;

/// On the middle of a street, up to this distance, nothing grows that a bike touches.
const BARE: f32 = HALF_WIDTH - 0.5;

/// Whether something may grow near the wheel at `x`, `z`.
fn may_grow(map: &Map, x: f32, z: f32) -> bool {
    !map.streets.iter().any(|street| {
        let here = street.locate(x, z);
        !street.is_path() && here.beyond == 0.0 && here.across.abs() < BARE
    })
}

/// Bends what grows where the player goes.
pub(super) struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Trail>()
            .on_each_map(MapStage::After, || forget)
            .add_systems(RidesOver, go_on)
            .add_systems(
                Update,
                bend.run_if(resource_exists::<Shape>.and_then(resource_exists::<Town>)),
            );
    }
}

fn forget(journey: Option<Res<Journey>>, mut trail: ResMut<Trail>) {
    if !rides_over(journey) {
        *trail = Trail::default();
    }
}

/// The grass behind a rider who comes over a gate rises as if there was none.
fn go_on(over: Res<Over>, mut trail: ResMut<Trail>) {
    trail.0.iter_mut().for_each(|it| it.0 = over.place(it.0));
}

/// Where the player was just now, on the ground, from the newest place on, with the seconds since then
/// and whether something may grow there.
#[derive(Resource, Default)]
struct Trail(Vec<(Vec3, f32, bool)>);

impl Trail {
    fn go_on(&mut self, at: Vec3, seconds: f32, grows: bool) {
        self.0.iter_mut().for_each(|it| it.1 += seconds);
        if self.0.first().is_some_and(|last| last.0.distance(at) > JUMP) {
            self.0.clear();
        }
        match self.0.as_mut_slice() {
            // The newest place goes along with the player, and stays behind from time to time.
            [newest, before, ..] if before.1 < EVERY => *newest = (at, 0.0, grows),
            _ => self.0.insert(0, (at, 0.0, grows)),
        }
        // One older place stays, so that the end of the way gets shorter little by little.
        let last = self.0.iter().position(|it| it.1 >= RISES).map_or(self.0.len(), |it| it + 1);
        self.0.truncate(last.min(PLACES));
    }

    /// Each place, with how far a plant is bent there, from 0 to 1.
    ///
    /// On a bare street, it is nothing: a new trail for the shader costs time in every frame.
    fn places(&self) -> [Vec4; PLACES] {
        if !self.0.iter().any(|it| it.2) {
            return [Vec4::ZERO; PLACES];
        }
        let last = self.0.last().map_or(Vec3::ZERO, |it| it.0);
        let mut all = [last.extend(0.0); PLACES];
        for (place, (at, age, _)) in all.iter_mut().zip(&self.0) {
            let stands = (age / RISES).clamp(0.0, 1.0);
            // It rises quickly at first.
            *place = at.extend((1.0 - stands).powf(1.5));
        }
        all
    }

    /// A circle round all that bends: its middle, and how far it reaches.
    fn around(&self, beside: f32) -> Vec3 {
        let places = || self.0.iter().map(|it| it.0.xz());
        let low = places().fold(Vec2::MAX, Vec2::min);
        let high = places().fold(Vec2::MIN, Vec2::max);
        ((low + high) / 2.0).extend((high - low).length() / 2.0 + beside)
    }
}

fn bend(
    time: Res<Time>,
    player: Player,
    walks: Query<(), With<OnFoot>>,
    (shape, town): (Res<Shape>, Res<Town>),
    paint: Res<PlantPaint>,
    mut trail: ResMut<Trail>,
    mut leaves: ResMut<Assets<Leafy>>,
) {
    let is_walking = !walks.is_empty();
    let (beside, front) = if is_walking { (BESIDE_A_WALKER, 0.0) } else { (BESIDE_A_BIKE, FRONT) };
    let place = player.place();
    let at = place.translation + place.forward() * front;
    let grows = may_grow(town.0.shown(), at.x, at.z);
    trail.go_on(at.with_y(shape.0.height(at.x, at.z)), time.delta_secs(), grows);
    let places = trail.places();
    let has_changed = |now: &Leafy| {
        let mut all = now.extension.trail.iter().zip(&places);
        all.any(|(old, new)| old.distance(*new) > 0.01)
    };
    // Whoever stands still changes nothing.
    if leaves.get(&paint.leaves).is_some_and(has_changed)
        && let Some(mut leaf) = leaves.get_mut(&paint.leaves)
    {
        leaf.extension.trail = places;
        leaf.extension.around = trail.around(beside).extend(beside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ride(trail: &mut Trail, from: f32, speed: f32, seconds: f32) -> f32 {
        let frame = 1.0 / 60.0;
        let count = (seconds / frame) as u16;
        for number in 1..=count {
            trail.go_on(Vec3::X * (from + speed * frame * f32::from(number)), frame, true);
        }
        from + speed * frame * f32::from(count)
    }

    #[test]
    fn plants_bend_at_the_wheel_and_rise_behind_it() {
        let mut trail = Trail::default();
        let end = ride(&mut trail, 0.0, 10.0, 6.0);
        let places = trail.places();
        assert!((places[0].x - end).abs() < 1e-3 && places[0].w > 0.999, "{places:?}");
        assert!(places.is_sorted_by(|new, old| new.w >= old.w && new.x >= old.x), "{places:?}");
        // The end of the way stands again, so that no plant jumps up when it leaves the list.
        assert!(places[PLACES - 1].w < 0.02, "{places:?}");
        let around = trail.around(1.0);
        assert!(places.iter().all(|it| (it.x - around.x).abs() <= around.z), "{around}");
    }

    #[test]
    fn a_plant_under_a_bike_that_stands_stays_down() {
        let mut trail = Trail::default();
        let end = ride(&mut trail, 0.0, 10.0, 2.0);
        ride(&mut trail, end, 0.0, 5.0);
        assert!(trail.places().iter().all(|it| (it.x - end).abs() < 1e-3), "{:?}", trail.places());
        assert!(trail.places()[0].w > 0.999);
    }

    #[test]
    fn nothing_bends_on_the_way_of_a_jump() {
        let mut trail = Trail::default();
        ride(&mut trail, 0.0, 10.0, 2.0);
        trail.go_on(Vec3::X * 500.0, 1.0 / 60.0, true);
        assert_eq!(trail.0.len(), 1);
    }

    #[test]
    fn a_ride_on_a_bare_street_changes_nothing() {
        let map = Map::first(1);
        let street = map.streets.iter().find(|it| !it.is_path() && it.length() > 60.0).unwrap();
        let (x, z) = street.point(30.0, 1.5);
        assert!(!may_grow(&map, x, z));
        let mut trail = Trail::default();
        trail.go_on(Vec3::new(x, 0.0, z), 0.1, may_grow(&map, x, z));
        assert_eq!(trail.places(), [Vec4::ZERO; PLACES]);
        // A wheel that just left the grass still leaves it bent.
        trail.go_on(Vec3::new(x + 1.0, 0.0, z), 0.5, true);
        trail.go_on(Vec3::new(x, 0.0, z), 0.5, false);
        assert!(trail.places().iter().any(|it| it.w > 0.5));
    }
}
