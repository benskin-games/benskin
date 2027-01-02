//! The shade of the low clouds, which goes over the street and the houses with the wind.
//!
//! Every shader of the land needs to know where it lies. None has room for one more picture, so the
//! camera carries four numbers, and `sun_map.wesl` draws the shade with them.

use bevy::{prelude::*, render::view::ColorGrading};

use crate::{daylight::Daylight, dome::CloudDrift, quality::QualityChoice, sky::Air, weather::Day};

/// The height of the low clouds, in metres. So fast does their shade go over the ground.
const HEIGHT: f32 = 260.0;
/// The share of the sunlight that a cloud takes.
const TAKES: f32 = 0.5;

/// Tells every camera where the shade of the clouds lies. This game never grades dark and light colours
/// each on their own, so the numbers for that are free.
pub(crate) fn lay(
    (day, air, drift): (Res<Day>, Res<Air>, Res<CloudDrift>),
    choice: Option<Res<QualityChoice>>,
    mut views: Query<&mut ColorGrading>,
) {
    let pays = choice.is_some_and(|it| it.shades_the_land_with_clouds());
    let takes = if pays { takes(&air, &Daylight::at(day.hour())) } else { 0.0 };
    let moved = drift.0 * HEIGHT;
    for mut view in &mut views {
        if takes == 0.0 && view.highlights.lift == 0.0 {
            continue;
        }
        // The camera under the water has no film. Bevy warns about each change of these numbers on such a
        // camera, which fills the log. It draws with the newest numbers without being told of a change.
        let view = view.bypass_change_detection();
        view.shadows.lift = moved.x;
        view.midtones.lift = moved.y;
        view.highlights.lift = takes;
        view.shadows.gain = cut(air.low_clouds);
    }
}

/// How much of the sunlight the clouds take. Under the clouds of a storm the sun is gone already.
fn takes(air: &Air, hour: &Daylight) -> f32 {
    TAKES * hour.sun_is_up * (1.0 - air.storm)
}

/// Where the noise of the shader becomes a cloud, when this share of the sky has clouds.
fn cut(share: f32) -> f32 {
    0.74 - 0.34 * share
}

#[cfg(test)]
mod tests {
    use benskin_sim::{
        quality::{Platform, Quality},
        weather::{Sky, Weather},
    };

    use super::*;

    fn camera(tier: Quality, platform: Platform) -> ColorGrading {
        let mut app = App::new();
        app.insert_resource(Day::under(Sky::always(Weather::Dry)).at_hour(12.0))
            .insert_resource(Air::dry())
            .insert_resource(CloudDrift(Vec2::new(2.0, 1.0)))
            .insert_resource(QualityChoice { tier, platform })
            .add_systems(Update, lay);
        let camera = app.world_mut().spawn(ColorGrading::default()).id();
        app.update();
        app.world().get::<ColorGrading>(camera).unwrap().clone()
    }

    #[test]
    fn clouds_shade_the_land_where_the_chip_has_time() {
        let shades = |tier, platform| camera(tier, platform).highlights.lift > 0.0;
        assert!(shades(Quality::Medium, Platform::Computer));
        assert!(shades(Quality::High, Platform::Computer));
        assert!(!shades(Quality::Low, Platform::Computer));
        assert!(!shades(Quality::High, Platform::Phone));
    }

    #[test]
    fn the_shade_goes_with_the_clouds_of_the_sky() {
        let seen = camera(Quality::High, Platform::Computer);
        assert_eq!((seen.shadows.lift, seen.midtones.lift), (2.0 * HEIGHT, HEIGHT));
    }

    #[test]
    fn the_shade_does_not_fill_the_log() {
        #[derive(Resource, Default)]
        struct Changes(usize);
        let count = |seen: Query<(), Changed<ColorGrading>>, mut changes: ResMut<Changes>| {
            changes.0 += seen.iter().count();
        };
        let mut app = App::new();
        app.insert_resource(Day::under(Sky::always(Weather::Dry)).at_hour(12.0))
            .insert_resource(Air::dry())
            .insert_resource(CloudDrift(Vec2::new(2.0, 1.0)))
            .insert_resource(QualityChoice { tier: Quality::High, platform: Platform::Computer })
            .init_resource::<Changes>()
            .add_systems(Update, (lay, count).chain());
        app.world_mut().spawn(ColorGrading::default());
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Changes>().0,
            1,
            "only the new camera itself is a change"
        );
    }

    #[test]
    fn neither_the_night_nor_a_storm_has_such_a_shade() {
        let (noon, night) = (Daylight::at(12.0), Daylight::at(23.0));
        let mut storm = Air::dry();
        storm.storm = 1.0;
        assert!(takes(&Air::dry(), &noon) > 0.0);
        assert_eq!(takes(&Air::dry(), &night), 0.0);
        assert_eq!(takes(&storm, &noon), 0.0);
    }

    #[test]
    fn more_clouds_shade_more_of_the_land() {
        assert!(cut(0.8) < cut(0.2));
    }
}
