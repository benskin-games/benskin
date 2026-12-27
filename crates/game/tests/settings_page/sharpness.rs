//! The setting for fewer pixels in the street.

use benskin::smaller_picture::Sharpness;
use benskin_sim::quality::Platform;

use super::*;

/// The place of the row on the page.
const ROW: usize = 24;

fn sharpness(app: &App) -> u32 {
    app.world().resource::<Sharpness>().0
}

#[test]
fn a_computer_offers_fewer_pixels_and_a_way_back_to_all_of_them() {
    let mut app = new_computer();
    assert_eq!(sharpness(&app), 100);
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    press(&mut app, Press::Change { row: ROW, forward: false });
    assert_eq!(sharpness(&app), 85);
    press(&mut app, Press::Change { row: ROW, forward: true });
    assert_eq!(sharpness(&app), 100);
}

#[test]
fn a_game_that_draws_what_a_phone_draws_has_no_row_for_it() {
    let mut app = new_computer();
    app.world_mut().resource_mut::<QualityChoice>().platform = Platform::Phone;
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    let world = app.world_mut();
    let mut arrows = world.query::<(&Press, &ComputedNode)>();
    let wanted = Press::Change { row: ROW, forward: false };
    let arrow = arrows.iter(world).find(|(press, _)| **press == wanted);
    assert_eq!(arrow.map(|(_, node)| node.size()), Some(Vec2::ZERO));
}
