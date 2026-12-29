//! Each thing of the town has a whole model, a light one, one for afar and food, and shows one of them. The
//! engine still looked at all of them in each frame, for each camera. So whatever is far out of its range
//! sleeps: the engine passes it over, until a camera comes closer. A car that drives stays awake, because
//! one that has left comes back somewhere else at once.

use bevy::{
    camera::{
        ShadowLodOrigin,
        visibility::{NoCpuCulling, VisibilityRange, VisibilitySystems},
    },
    prelude::*,
    transform::TransformSystems,
};

use super::{Detail, LitGlass, food::Food};
use crate::{cars::Car, mirror_copies::WaterCopy};

/// So near its range, in metres, something wakes, and so much further away it falls asleep.
const WAKES: f32 = 15.0;
const SLEEPS: f32 = 20.0;
/// Who should sleep is looked up again once a camera went so far, in metres, or after this time, in seconds.
const WENT: f32 = 4.0;
const AFTER: f32 = 0.25;

/// The engine passes this over, because it is hidden and has [`NoCpuCulling`].
#[derive(Component)]
struct Sleeps;

/// A camera of any kind, as the engine counts them for the ranges.
type AnyEye = Or<(With<Camera>, With<ShadowLodOrigin>)>;
/// Nothing else hides these.
type Copies = (Or<(With<Detail>, With<Food>, With<WaterCopy>)>, Without<LitGlass>);

pub(super) fn add_to(app: &mut App) {
    // In the same frame, a camera that jumps wakes what it sees.
    let rest = rest.after(TransformSystems::Propagate);
    app.add_systems(PostUpdate, rest.before(VisibilitySystems::VisibilityPropagate));
}

/// How far a camera at this distance is from the range where something shows, in metres.
fn outside(range: &VisibilityRange, distance: f32) -> f32 {
    (range.start_margin.start - distance).max(distance - range.end_margin.end)
}

fn rest(
    mut commands: Commands,
    time: Res<Time>,
    eyes: Query<&GlobalTransform, AnyEye>,
    copies: Query<(Entity, &GlobalTransform, &VisibilityRange, &ChildOf, Has<Sleeps>), Copies>,
    cars: Query<(), With<Car>>,
    (mut last, mut waited): (Local<Vec<Vec3>>, Local<f32>),
) {
    *waited += time.delta_secs();
    let is_still = eyes.iter().len() == last.len()
        && eyes.iter().zip(&*last).all(|(eye, at)| eye.translation().distance(*at) < WENT);
    if is_still && *waited < AFTER {
        return;
    }
    *waited = 0.0;
    last.clear();
    last.extend(eyes.iter().map(GlobalTransform::translation));
    for (copy, place, range, parent, sleeps) in &copies {
        let at = place.translation();
        let nearest = last.iter().map(|eye| outside(range, eye.distance(at)));
        let nearest = nearest.fold(f32::INFINITY, f32::min);
        if sleeps && nearest < WAKES {
            commands.entity(copy).insert(Visibility::Inherited).remove::<(Sleeps, NoCpuCulling)>();
        } else if !sleeps && nearest > SLEEPS && !cars.contains(parent.parent()) {
            commands.entity(copy).insert((Sleeps, NoCpuCulling, Visibility::Hidden));
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::map::VehicleKind;
    use bevy::{
        asset::AssetPlugin,
        camera::{
            primitives::Frustum,
            visibility::{NoFrustumCulling, VisibilityPlugin, VisibleEntityRanges},
        },
        mesh::MeshPlugin,
    };

    use super::*;

    /// Which of a whole and a light model the engine shows, and which sleep, with a camera at each distance
    /// in turn.
    fn seen(distances: &[f32], drives: bool) -> Vec<([bool; 2], [bool; 2])> {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            MeshPlugin,
            VisibilityPlugin,
            bevy::camera::visibility::VisibilityRangePlugin,
        ));
        add_to(&mut app);
        let world = app.world_mut();
        let eye = world.spawn((Camera3d::default(), Frustum::default())).id();
        let house = world.spawn((Transform::default(), Visibility::default())).id();
        if drives {
            world.entity_mut(house).insert(Car::that_waits(VehicleKind::Taxi));
        }
        let mut copy = |detail, from: f32, until: f32| {
            let range = VisibilityRange::abrupt(from, until);
            let always = (NoFrustumCulling, Mesh3d::default());
            world.spawn((Detail(detail), range, always, ChildOf(house))).id()
        };
        let copies = [copy(0, 0.0, 30.0), copy(1, 30.0, 100.0)];
        let see = |&distance: &f32| {
            app.world_mut().get_mut::<Transform>(eye).unwrap().translation.x = distance;
            app.update();
            let world = app.world();
            assert!(world.contains_resource::<VisibleEntityRanges>());
            let sees = |it| world.get::<ViewVisibility>(it).unwrap().get();
            (copies.map(sees), copies.map(|it| world.get::<Sleeps>(it).is_some()))
        };
        distances.iter().map(see).collect()
    }

    #[test]
    fn a_model_sleeps_far_out_of_its_range_and_shows_in_the_frame_when_a_camera_comes() {
        let seen = seen(&[5.0, 60.0, 500.0, 60.0, 5.0], false);
        let [whole, light, none] = [[true, false], [false, true], [false, false]];
        assert_eq!(
            seen,
            [
                (whole, [false, true]),
                (light, [true, false]),
                (none, [true, true]),
                (light, [true, false]),
                (whole, [false, true]),
            ]
        );
    }

    #[test]
    fn a_model_wakes_before_its_range_begins() {
        let seen = seen(&[60.0, 46.0, 41.0], false);
        let sleeps: Vec<bool> = seen.iter().map(|(_, sleep)| sleep[0]).collect();
        assert_eq!(sleeps, [true, true, false]);
    }

    #[test]
    fn a_car_that_drives_never_sleeps() {
        assert!(seen(&[5.0, 60.0, 500.0], true).iter().all(|(_, sleep)| *sleep == [false; 2]));
    }
}
