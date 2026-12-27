//! The setting for fewer pixels in the street.

use benskin::smaller_picture::Sharpness;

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
