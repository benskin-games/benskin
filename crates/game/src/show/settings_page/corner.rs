//! Where the round buttons of the upper right corner lie. On a wide screen they fill two rows, and on
//! a narrow one a single column, so that they stay clear of the money.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{SIDE, THUMB, side};
use crate::view::CHARCOAL;

/// Between two buttons, in logical pixels.
const GAP: f32 = 8.0;
/// A screen narrower than this has a single column.
const WIDE: f32 = 680.0;
/// Light enough to see the street through it.
const PLATE: f32 = 0.7;

/// A button of the corner.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Corner {
    Settings,
    Picture,
    Controls,
    Lamp,
    Seat,
}

impl Corner {
    /// From the right side and from the top of the screen to the button.
    fn place(self, width: f32) -> (f32, f32) {
        let (column, row) = match (self, width >= WIDE) {
            (Self::Settings, _) => (0.0, 0.0),
            (Self::Lamp, _) => (0.0, 1.0),
            (Self::Picture, true) => (1.0, 0.0),
            (Self::Controls, true) => (2.0, 0.0),
            (Self::Seat, true) => (1.0, 1.0),
            (Self::Picture, false) => (0.0, 2.0),
            (Self::Controls, false) => (0.0, 3.0),
            (Self::Seat, false) => (0.0, 4.0),
        };
        let one = THUMB + GAP;
        (side(width) + column * one, SIDE + row * one)
    }

    /// The round button, without its sign.
    pub(crate) fn button(self) -> impl Bundle {
        let node = Node {
            position_type: PositionType::Absolute,
            width: px(THUMB),
            height: px(THUMB),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        };
        (self, node, BackgroundColor(CHARCOAL.with_alpha(PLATE)))
    }
}

/// Puts every button at its place.
pub(super) fn arrange(
    window: Single<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(&Corner, &mut Node)>,
) {
    for (corner, mut node) in &mut buttons {
        let (right, top) = corner.place(window.width());
        let (right, top) = (px(right), px(top));
        if (node.right, node.top) != (right, top) {
            (node.right, node.top) = (right, top);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_buttons_share_a_place() {
        use Corner::{Controls, Lamp, Picture, Seat, Settings};
        for width in [360.0, 844.0] {
            let mut places = [Settings, Picture, Controls, Lamp, Seat].map(|it| it.place(width));
            places.sort_by(|one, other| one.partial_cmp(other).unwrap());
            assert!(places.windows(2).all(|two| two[0] != two[1]), "{places:?}");
        }
    }
}
