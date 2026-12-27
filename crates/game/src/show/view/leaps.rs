//! What a rule puts somewhere else is there at once.
//!
//! Between two steps, the picture shows everything on its way from one place to the next. A car that
//! comes back 300 m away would race through the town for a moment.
//!
//! What stands still is not on its way. The library would write its place again in every frame, and
//! the engine would then place every part of it again: hundreds of animals that nobody sees.

use avian3d::prelude::TransformInterpolation;
use bevy::prelude::*;
use bevy_transform_interpolation::{
    RotationEasingState, ScaleEasingState, TransformEasingSystems, TranslationEasingState,
};

/// Nothing goes as far as this in one step, in metres: it would be 190 metres per second.
const LEAP: f32 = 3.0;

pub(super) struct LeapsPlugin;

impl Plugin for LeapsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedLast, (land, stand).chain().after(TransformEasingSystems::UpdateEnd));
    }
}

type Eased = (&'static mut TranslationEasingState, Option<&'static mut RotationEasingState>);

fn land(mut all: Query<Eased, With<TransformInterpolation>>) {
    for (mut at, looks) in &mut all {
        let leaps =
            at.start.zip(at.end).is_some_and(|(from, to)| from.distance_squared(to) > LEAP * LEAP);
        if leaps {
            at.start = None;
            if let Some(mut looks) = looks {
                looks.start = None;
            }
        }
    }
}

type Standing = (
    &'static mut TranslationEasingState,
    Option<&'static mut RotationEasingState>,
    Option<&'static mut ScaleEasingState>,
);

fn stand(mut all: Query<Standing, With<TransformInterpolation>>) {
    for (mut at, looks, size) in &mut all {
        if at.start == at.end {
            (at.start, at.end) = (None, None);
        }
        if let Some(mut looks) = looks.filter(|looks| looks.start == looks.end) {
            (looks.start, looks.end) = (None, None);
        }
        if let Some(mut size) = size.filter(|size| size.start == size.end) {
            (size.start, size.end) = (None, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use bevy_transform_interpolation::prelude::TransformInterpolationPlugin;

    use super::*;

    #[derive(Component)]
    struct Walks;

    #[derive(Resource, Default)]
    struct Written(Vec<Entity>);

    fn walk(mut all: Query<&mut Transform, With<Walks>>) {
        for mut place in &mut all {
            place.translation.x += 0.1;
        }
    }

    fn note(all: Query<Entity, Changed<Transform>>, mut written: ResMut<Written>) {
        written.0 = all.iter().collect();
    }

    #[test]
    fn only_what_moves_is_placed_again() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformInterpolationPlugin::default(), LeapsPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)))
            .init_resource::<Written>()
            .add_systems(FixedUpdate, walk)
            .add_systems(PostUpdate, note);
        let place = Transform::from_xyz(1.0, 2.0, 3.0).with_scale(Vec3::splat(1.2));
        let stands = app.world_mut().spawn((place, TransformInterpolation)).id();
        let walks = app.world_mut().spawn((place, TransformInterpolation, Walks)).id();
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().resource::<Written>().0, [walks]);
        assert_eq!(app.world().get::<Transform>(stands), Some(&place));

        // Who stops ends exactly where the last step put them.
        app.world_mut().entity_mut(walks).remove::<Walks>();
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().resource::<Written>().0.is_empty());
        let x = app.world().get::<Transform>(walks).expect("they still exist").translation.x;
        let steps = (x - 1.0) / 0.1;
        assert!((steps - steps.round()).abs() < 0.001 && steps > 5.0, "{steps}");
    }
}
