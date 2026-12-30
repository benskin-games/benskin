//! Small things that nobody makes out from far away on the screen of a phone. The light levels leave
//! them out there, because each kind of thing in a picture is a draw call.

use benskin_sim::{crossing::Who, quality::Level};
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use crate::quality::{self, QualityChoice};

/// It goes little by little, from this share of the distance on.
const FADES: f32 = 0.75;

/// This many metres away, something one metre high is 6 of the 1,080 lines of a phone high.
const SIX_LINES: f32 = 160.0;

/// Up to where this thing shows on the light levels, in metres. There it is at most 6 of the 1,080
/// lines of a phone high.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Small {
    until: f32,
    /// The best level that leaves it out.
    up_to: Level,
}

impl Small {
    /// A football, or a chick.
    const BALL: Self = Self::until(40.0);
    pub(crate) const HEN: Self = Self::until(65.0);
    /// A speed bump. It is wide, but only 6 cm high.
    pub(crate) const BUMP: Self = Self::until(120.0);

    const fn until(until: f32) -> Self {
        Self { until, up_to: Level::Light }
    }

    /// An animal of this height, in metres.
    pub(crate) const fn animal(height: f32) -> Self {
        Self::until(height * SIX_LINES)
    }

    /// Luggage of this length, in metres. It has so many triangles that the Medium level leaves it out too.
    pub(crate) const fn luggage(length: f32) -> Self {
        Self { up_to: Level::Medium, ..Self::animal(length) }
    }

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
    let level = quality::now(choice);
    for (thing, small) in small.iter().filter(|(_, it)| has_changed || it.is_added()) {
        if level <= small.up_to {
            commands.entity(thing).insert(VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: small.until * FADES..small.until,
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

    #[test]
    fn a_suitcase_goes_far_away_on_the_lowest_tier_of_a_computer_too() {
        let mut app = App::new();
        app.add_plugins(SmallPlugin);
        let case = app.world_mut().spawn(Small::luggage(0.5)).id();
        let mut goes = |tier| {
            app.insert_resource(QualityChoice { tier, platform: Platform::Computer });
            app.update();
            app.world().get::<VisibilityRange>(case).map(|it| it.end_margin.end)
        };
        assert_eq!(goes(Quality::Low), Some(80.0));
        assert_eq!(goes(Quality::High), None);
    }
}
