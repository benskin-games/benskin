//! The scene ends before any violence: the picture turns black, and comes back once it is over.

use bevy::prelude::*;

use crate::strangers::Robbed;

/// How long the picture is black, and how long it takes to come back, in seconds.
const BLACK: f32 = 1.8;
const COMES_BACK: f32 = 1.0;
/// Over everything else that the interface shows.
const OVER_ALL: GlobalZIndex = GlobalZIndex(10);

/// The black picture. It holds the time since it came, in seconds.
#[derive(Component, Debug)]
pub struct Cut(f32);

/// Cuts away when a bandit robs the driver.
pub struct CutPlugin;

impl Plugin for CutPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Robbed>().add_systems(Update, (cut, come_back).chain());
    }
}

fn cut(mut commands: Commands, mut robbed: MessageReader<Robbed>) {
    if robbed.read().count() > 0 {
        commands.spawn((
            Name::new("Cut"),
            Cut(0.0),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            OVER_ALL,
        ));
    }
}

/// How dark the picture is, from 1 to 0.
fn darkness(since: f32) -> f32 {
    (1.0 - (since - BLACK) / COMES_BACK).clamp(0.0, 1.0)
}

fn come_back(
    mut commands: Commands,
    time: Res<Time>,
    mut cuts: Query<(Entity, &mut Cut, &mut BackgroundColor)>,
) {
    for (entity, mut cut, mut color) in &mut cuts {
        cut.0 += time.delta_secs();
        color.0.set_alpha(darkness(cut.0));
        if darkness(cut.0) <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_black_at_once_and_comes_back_slowly() {
        assert_eq!([0.0, BLACK].map(darkness), [1.0, 1.0]);
        assert!((darkness(BLACK + COMES_BACK / 2.0) - 0.5).abs() < 1e-3);
        assert_eq!(darkness(BLACK + COMES_BACK), 0.0);
    }
}
