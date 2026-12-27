//! The name of a town on the screen, as the player reads it.

use benskin::{dashboard::NamePlace, town_name::TownNamePlugin, travel::CameTo};
use benskin_sim::region::Region;

use super::*;

/// The game, in which the player just came to this map.
fn came_to(region: Region) -> App {
    let mut app = App::new();
    app.add_plugins(TownNamePlugin);
    let mut app = fill(app, MemoryStore::default(), MemoryStore::default(), false);
    app.world_mut().write_message(CameTo(region));
    frames(&mut app, 60);
    app
}

/// Where the words of the name lie on the screen. They have no size without `just font`.
fn name(app: &mut App) -> Rect {
    let world = app.world_mut();
    let mut texts = world.query::<(&Text, &UiGlobalTransform, &ComputedNode)>();
    let names: Vec<_> = Region::ALL.into_iter().filter_map(Region::name).collect();
    let name = texts.iter(world).find(|(text, ..)| names.contains(&text.0.as_str()));
    name.map_or(Rect::default(), |(_, at, node)| {
        Rect::from_center_size(at.translation, node.size())
    })
}

#[test]
fn the_name_of_a_town_is_on_the_right_until_the_player_moves_it_to_the_left() {
    let mut app = came_to(Region::SlopeTown);
    let right = name(&mut app);
    assert!(right.min.x > SCREEN.x / 2.0 && right.min.y > SCREEN.y / 2.0, "{right:?}");
    app.world_mut().resource_mut::<Dashboard>().town_name = NamePlace::BottomLeft;
    frames(&mut app, 2);
    let left = name(&mut app);
    assert!(left.max.x < SCREEN.x / 2.0 && left.min.y > SCREEN.y / 2.0, "{left:?}");
    assert!(left.min.x > 0.0, "{left:?}");
}
