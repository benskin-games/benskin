//! At a high frame rate, the steps of the sun's shadows take turns: each picture draws only every second one
//! again, and the others stay from the picture before.
//!
//! A step is a square map of what the sun sees. Its place stays the same while it rests, so the shadows of
//! houses lie as exactly as before. Only what moves throws a shadow that is one picture old. Below
//! [`QUICK`], somebody could see that, so each picture then draws all steps.

use bevy::{
    ecs::entity::EntityHashMap,
    light::{Cascades, SimulationLightSystems, cascade::Cascade},
    pbr::{LightEntity, ViewLightEntities, ViewShadowBindings},
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems, render_resource::TextureId,
        view::ExtractedView,
    },
    time::Real,
};

use crate::mirror;

/// The steps take turns while a picture takes less than this, in seconds: from 120 pictures a second on.
const QUICK: f32 = 1.0 / 120.0;
/// How much the last picture counts for that. One slow picture changes nothing.
const NEWEST: f32 = 0.05;
/// A step may lie so far from its right place while it rests, in metres. A step is a little larger than
/// what the camera sees of it, so nothing misses its shadow.
const MOVES: f32 = 0.4;

/// Lets the steps of the shadows take turns.
pub(crate) struct ShadowTurnsPlugin;

impl Plugin for ShadowTurnsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Resting>().add_systems(
            PostUpdate,
            take_turns
                .after(mirror::leave_out_shadows)
                .before(SimulationLightSystems::UpdateLightFrusta),
        );
        // A test has nothing to draw with.
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render
            .init_resource::<Resting>()
            .init_resource::<Drawn>()
            .add_systems(ExtractSchedule, extract)
            .add_systems(
                Render,
                leave_out_the_resting.after(RenderSystems::Prepare).before(RenderSystems::Render),
            );
    }
}

/// Which steps lie where they lay in the picture before, by their number, for the one camera with shadows.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
struct Resting(Vec<bool>);

/// The steps of the picture before.
#[derive(Default)]
struct Before {
    steps: EntityHashMap<Vec<Cascade>>,
    /// How long a picture takes, in seconds, on average.
    takes: Option<f32>,
    is_odd: bool,
}

fn take_turns(
    time: Res<Time<Real>>,
    mut suns: Query<&mut Cascades>,
    mut resting: ResMut<Resting>,
    mut before: Local<Before>,
) {
    let Before { steps: before, takes, is_odd } = &mut *before;
    let last = time.delta_secs();
    let usual = takes.map_or(last, |it| it + (last - it) * NEWEST);
    // The clock stands still in the first picture.
    *takes = Some(usual).filter(|it| *it > 0.0);
    *is_odd = !*is_odd;
    resting.0.clear();
    let mut lit = suns
        .iter_mut()
        .flat_map(|sun| sun.into_inner().cascades.iter_mut())
        .filter(|(_, steps)| !steps.is_empty());
    let (Some((&camera, steps)), None) = (lit.next(), lit.next()) else {
        // Two cameras, or two lights, draw their shadows into the same maps.
        before.clear();
        return;
    };
    if let Some(old) = before.get(&camera).filter(|old| old.len() == steps.len())
        && takes.is_some_and(|it| it < QUICK || crate::probe::without("slow"))
        && !crate::probe::without("turns")
    {
        for (number, (step, old)) in steps.iter_mut().zip(old).enumerate() {
            let rests = number.is_multiple_of(2) == *is_odd && is_close(old, step);
            if rests {
                *step = old.clone();
            }
            resting.0.push(rests);
        }
    }
    let steps = steps.clone();
    before.clear();
    before.insert(camera, steps);
}

/// Whether the older place of a step still does.
fn is_close(old: &Cascade, new: &Cascade) -> bool {
    let [here, there] = [old, new].map(|it| it.world_from_cascade.w_axis.truncate());
    old.texel_size == new.texel_size && here.distance(there) < MOVES
}

fn extract(from: Extract<Res<Resting>>, mut to: ResMut<Resting>) {
    to.set_if_neq(from.clone());
}

/// Where each step was drawn in the picture before, and into which maps.
#[derive(Resource, Default)]
struct Drawn {
    maps: Option<TextureId>,
    steps: Vec<Mat4>,
}

/// Takes the resting steps from the list of what is drawn. A new map is empty, so all are drawn into it.
fn leave_out_the_resting(
    resting: Res<Resting>,
    mut drawn: ResMut<Drawn>,
    mut cameras: Query<(&mut ViewLightEntities, &ViewShadowBindings)>,
    steps: Query<(&LightEntity, &ExtractedView)>,
) {
    let place = |step: Entity| match steps.get(step) {
        Ok((LightEntity::Directional { cascade_index, .. }, view)) => {
            Some((*cascade_index, view.clip_from_world?))
        }
        _ => None,
    };
    let before = std::mem::take(&mut *drawn);
    let mut lit = cameras.iter_mut().filter(|(steps, _)| !steps.lights.is_empty());
    let (Some((mut lights, maps)), None) = (lit.next(), lit.next()) else { return };
    let maps = Some(maps.directional_light_depth_texture.id());
    let places: Vec<_> = lights.lights.iter().filter_map(|&step| place(step)).collect();
    // Lamps with shadows share the maps.
    if places.len() != lights.lights.len() || places.iter().enumerate().any(|(at, it)| at != it.0) {
        return;
    }
    if before.maps == maps {
        lights.lights.retain(|&step| {
            place(step).is_none_or(|(number, place)| {
                !(resting.0.get(number) == Some(&true) && before.steps.get(number) == Some(&place))
            })
        });
    }
    *drawn = Drawn { maps, steps: places.into_iter().map(|(_, place)| place).collect() };
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const FAST: Duration = Duration::from_millis(5);
    const SLOW: Duration = Duration::from_millis(12);

    struct Ride {
        app: App,
        sun: Entity,
        at: f32,
    }

    impl Ride {
        fn new() -> Self {
            let mut app = App::new();
            app.init_resource::<Resting>()
                .init_resource::<Time<Real>>()
                .add_systems(Update, take_turns);
            let sun = app.world_mut().spawn(Cascades::default()).id();
            Self { app, sun, at: 0.0 }
        }

        /// The next picture, after so long and so many metres further. Gives where the steps lie, and which rest.
        fn go(&mut self, takes: Duration, metres: f32, cameras: u32) -> (Vec<f32>, Vec<bool>) {
            self.at += metres;
            let world_from_cascade = Mat4::from_translation(Vec3::X * self.at);
            let step = Cascade { world_from_cascade, texel_size: 1.0, ..default() };
            let world = self.app.world_mut();
            world.resource_mut::<Time<Real>>().advance_by(takes);
            let mut cascades = world.get_mut::<Cascades>(self.sun).unwrap();
            cascades.cascades.clear();
            for camera in 1..=cameras {
                let camera = Entity::from_raw_u32(camera).unwrap();
                cascades.cascades.insert(camera, vec![step.clone(); 2]);
            }
            self.app.update();
            let cascades = self.app.world().get::<Cascades>(self.sun).unwrap();
            let steps = cascades.cascades.values().next().unwrap();
            let places = steps.iter().map(|it| it.world_from_cascade.w_axis.x).collect();
            (places, self.app.world().resource::<Resting>().0.clone())
        }
    }

    #[test]
    fn each_step_is_drawn_in_every_second_picture() {
        let mut ride = Ride::new();
        assert!(ride.go(FAST, 0.0, 1).1.is_empty());
        let mut before = ride.go(FAST, 0.1, 1);
        for _ in 0..6 {
            let now = ride.go(FAST, 0.1, 1);
            assert_eq!(now.1.iter().filter(|rests| **rests).count(), 1);
            for number in 0..2 {
                assert_ne!(now.1[number], before.1[number], "they take turns");
                let place = if now.1[number] { before.0[number] } else { ride.at };
                assert_eq!(now.0[number], place, "a step that rests stays where it was");
            }
            before = now;
        }
    }

    #[test]
    fn a_slow_game_draws_all_steps_each_time() {
        let mut ride = Ride::new();
        ride.go(SLOW, 0.0, 1);
        assert!(ride.go(SLOW, 0.1, 1).1.is_empty());
    }

    #[test]
    fn no_step_rests_after_a_jump_or_with_two_cameras() {
        let mut ride = Ride::new();
        ride.go(FAST, 0.0, 1);
        assert_eq!(ride.go(FAST, 30.0, 1), (vec![ride.at; 2], vec![false; 2]));
        assert!(ride.go(FAST, 0.1, 1).1.contains(&true));
        assert!(ride.go(FAST, 0.1, 2).1.is_empty());
        assert!(ride.go(FAST, 0.1, 1).1.is_empty(), "nothing to stay from");
    }
}
