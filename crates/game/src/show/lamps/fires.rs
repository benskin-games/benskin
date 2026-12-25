//! The glow of what burns beside the street: the coals of a grill after dark, and the wood under a
//! pot at any hour. A flame is never still, so its glow is not either.

use bevy::prelude::*;

use crate::{
    glow::{Glow, Hue, Surface},
    sky::StreetLight,
    town_look::Look,
};

/// How much of its glow a fire shows by day, beside its glow at night.
const BY_DAY: f32 = 0.2;
/// How much a flame flickers, from 0 to 1.
const FLICKERS: f32 = 0.3;

/// Something that burns. Its place is the middle of the flame.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Flame {
    /// Whether it also burns by day.
    pub(crate) all_day: bool,
}

/// A fire at this place.
pub(crate) fn fire(at: Vec3, all_day: bool) -> impl Bundle {
    let glow = Glow {
        radius: 0.75,
        strength: 0.0,
        is_beam: false,
        hue: Hue::Fire,
        surface: Surface::Point,
    };
    (Flame { all_day }, glow, Transform::from_translation(at), Visibility::default())
}

/// This place already has its fires.
#[derive(Component)]
pub(super) struct Burns;

/// Lights the grills and the pots of those who cook beside the road.
pub(super) fn light_the_fires(
    mut commands: Commands,
    looks: Query<(Entity, &Look), Without<Burns>>,
) {
    for (entity, look) in &looks {
        let fires = look.fires();
        commands.entity(entity).insert(Burns).with_children(|place| {
            for at in fires {
                place.spawn(fire(at, false));
            }
        });
    }
}

/// How high a flame burns at this time, from `1 - FLICKERS` to 1. `own` tells two fires apart.
fn flicker(seconds: f32, own: f32) -> f32 {
    let wave = |speed: f32, start: f32| (seconds * speed + own * start).sin();
    // Three waves that never fall together look like chance.
    let sum = (wave(7.3, 1.7) + wave(11.9, 2.9) + wave(19.1, 4.3)) / 3.0;
    1.0 - FLICKERS * (0.5 + 0.5 * sum)
}

pub(super) fn burn(
    time: Res<Time>,
    light: Res<StreetLight>,
    mut flames: Query<(&Flame, &GlobalTransform, &mut Glow)>,
) {
    for (flame, place, mut glow) in &mut flames {
        let by_day = if flame.all_day { BY_DAY } else { 0.0 };
        let share = by_day + (1.0 - by_day) * light.lamps;
        let own = place.translation().x + place.translation().z;
        glow.strength = share * flicker(time.elapsed_secs_wrapped(), own);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flame_flickers_but_never_goes_out() {
        let seen: Vec<_> = (0..600u16).map(|step| flicker(f32::from(step) / 60.0, 12.0)).collect();
        let (low, high) =
            seen.iter().fold((1.0_f32, 0.0_f32), |(low, high), &it| (low.min(it), high.max(it)));
        assert!((0.7..0.8).contains(&low) && (0.9..=1.0).contains(&high), "{low} to {high}");
        for pair in seen.windows(2) {
            assert!((pair[0] - pair[1]).abs() < 0.05, "{pair:?}");
        }
    }

    #[test]
    fn every_grill_of_the_street_glows() {
        let fires: Vec<_> = Look::all().filter(|look| !look.fires().is_empty()).collect();
        assert!(fires.len() >= 3, "{fires:?}");
        for look in fires {
            let half = look.size() / 2.0;
            for at in look.fires() {
                assert!((0.1..1.0).contains(&at.y) && at.x.abs() <= half.x, "{look:?}: {at}");
            }
        }
    }
}
