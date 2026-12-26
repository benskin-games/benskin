//! Small things that nobody makes out from far away on the screen of a phone. The light levels leave
//! them out there, because each kind of thing in a picture is a draw call.

use benskin_sim::crossing::Who;
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use crate::quality::{self, QualityChoice};

/// It goes little by little, from this share of the distance on.
const FADES: f32 = 0.75;

/// Up to where this thing shows on the light levels, in metres. There it is at most 6 of the 1,080
/// lines of a phone high.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Small(f32);

impl Small {
    /// A football, or a chick.
    const BALL: Self = Self(40.0);
    pub(crate) const HEN: Self = Self(65.0);
    /// A speed bump. It is wide, but only 6 cm high.
    pub(crate) const BUMP: Self = Self(120.0);

    /// Whether whoever crosses the street is small.
    pub(crate) fn of(who: Who) -> Option<Self> {
        match who {
            Who::Ball | Who::Chick => Some(Self::BALL),
            Who::Hen => Some(Self::HEN),
            _ => None,
        }
    }
}

/// Shows them for the small things.
pub(crate) struct SmallPlugin;

impl Plugin for SmallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, leave_out);
    }
}

fn leave_out(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    small: Query<(Entity, Ref<Small>)>,
) {
    let has_changed = choice.as_ref().is_some_and(DetectChanges::is_changed);
    let is_light = quality::now(choice).is_light();
    for (thing, small) in small.iter().filter(|(_, it)| has_changed || it.is_added()) {
        if is_light {
            commands.entity(thing).insert(VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: small.0 * FADES..small.0,
                use_aabb: false,
            });
        } else {
            commands.entity(thing).remove::<VisibilityRange>();
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};

    use super::*;

    #[test]
    fn a_ball_goes_far_away_on_a_phone_and_never_on_a_computer() {
        let mut app = App::new();
        app.add_plugins(SmallPlugin);
        let ball = app.world_mut().spawn(Small::BALL).id();
        let mut until = |platform| {
            app.insert_resource(QualityChoice { tier: Quality::Low, platform });
            app.update();
            app.world().get::<VisibilityRange>(ball).map(|it| it.end_margin.clone())
        };
        assert_eq!(until(Platform::Phone), Some(30.0..40.0));
        assert_eq!(until(Platform::Computer), None);
        assert_eq!(until(Platform::Phone), Some(30.0..40.0));
    }
}
