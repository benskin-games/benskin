//! The state of the bike at a glance, as the dashboard of a truck shows it: a small drawing of the
//! bike beside the small map, where each broken part lights up. A yellow part is one that the
//! driver mends himself, and a red one needs the repair shop. A part that has just broken blinks.
//! A whole bike shows nothing.

use benskin_sim::parts::{Broken, Part};
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    bike::Bike,
    dashboard::{Dashboard, MapPlace, Size},
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    mini_map::{SmallMapArea, corner, fitting},
    parts::{Damage, PartBroke},
    settings_page::{Page, SIDE, THUMB, riding, side},
    ui::ALARM,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// The whole bike in the first cell, then one part in each cell: see `docs/reference/layout.md`.
const DRAWINGS: &str = "icons/bike-parts.png";
/// The side of a cell, in pixels of the file, and the rows of it that hold the bike.
const CELL: f32 = 128.0;
const ROWS: (f32, f32) = (4.0, 112.0);

// Sizes are in logical pixels.
const PLATE_SIZE: Vec2 = Vec2::new(80.0, 68.0);
const EDGE: f32 = 2.0;
/// Between the plate and what is beside it.
const APART: f32 = 8.0;

/// How much of its colour a whole part keeps, so that a broken one stands out.
const QUIET: f32 = 0.45;
/// How long a part blinks after it broke, in seconds.
const BLINKS_FOR: f32 = 4.0;
/// How many times it blinks in a second: more than three could hurt some players.
const BLINKS: f32 = 1.5;

/// Where the plate lies on the screen, for whatever must stay beside it. It is empty without one.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct BikePlateArea(pub Rect);

/// The plate with the drawing.
#[derive(Component)]
pub struct BikePlate;

/// The drawing of a broken part, on top of the whole bike.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lights(pub Part);

/// Shows the state of the player's bike.
pub struct BikePlatePlugin;

impl Plugin for BikePlatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dashboard>()
            .init_resource::<Device>()
            .init_resource::<Learned>()
            .init_resource::<SmallMapArea>()
            .init_resource::<BikePlateArea>()
            .add_message::<PartBroke>()
            .add_systems(Startup, build)
            .add_systems(Update, (fit, show, light));
    }
}

/// The cell of a part in the file of the drawings.
fn cell(part: Part) -> u8 {
    match part {
        Part::Headlamp => 1,
        Part::Wheel => 2,
        Part::Mudguard => 3,
        Part::Seat => 4,
        Part::Mirror => 5,
        Part::Engine => 6,
        Part::Chain => 7,
        Part::Brakes => 8,
        Part::Shocks => 9,
        Part::TailLamp => 10,
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let drawing = |cell: u8, color: Color| {
        let left = f32::from(cell) * CELL;
        let image = ImageNode {
            image: assets.load(DRAWINGS),
            rect: Some(Rect::new(left, ROWS.0, left + CELL, ROWS.1)),
            color,
            ..default()
        };
        let whole = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        };
        (image, whole)
    };
    commands
        .spawn((
            BikePlate,
            Name::new("State of the bike"),
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(px(EDGE)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CHARCOAL),
            BorderColor::all(Color::NONE),
            Visibility::Hidden,
        ))
        .with_children(|plate| {
            plate.spawn(drawing(0, CREAM.with_alpha(QUIET)));
            for part in Part::ALL {
                plate.spawn((Lights(part), drawing(cell(part), color(part)), Visibility::Hidden));
            }
        });
}

/// Yellow for what the driver mends himself, and red for what needs the repair shop.
fn color(part: Part) -> Color {
    if part.is_small() { RIPE_PLANTAIN } else { ALARM }
}

/// The colour of the edge: that of the worst broken part.
fn edge(broken: Broken) -> Color {
    let worst = broken.parts().find(|part| !part.is_small()).or_else(|| broken.parts().next());
    worst.map_or(Color::NONE, color)
}

/// Where the plate lies: beside the small map, on the side of the middle of the screen. Without
/// room there, it lies above or below the map. Without a map, it takes its corner.
fn area(screen: Vec2, map: Rect, place: Option<MapPlace>, size: Size) -> Rect {
    let plate = PLATE_SIZE * fitting(screen) * size.share();
    if map.is_empty() {
        return corner(screen, place, plate);
    }
    let on_top = map.center().y < screen.y / 2.0;
    let on_the_left = map.center().x < screen.x / 2.0;
    // The button of the settings is in the upper right corner.
    let buttons = if on_top { side(screen.x) + THUMB + APART } else { SIDE };
    let beside = if on_the_left { map.max.x + APART } else { map.min.x - APART - plate.x };
    let has_room = beside >= SIDE && beside + plate.x <= screen.x - buttons;
    let (left, top) = match (has_room, on_top) {
        (true, true) => (beside, map.min.y),
        (true, false) => (beside, map.max.y - plate.y),
        (false, true) => (map.min.x, map.max.y + APART),
        (false, false) => (map.min.x, map.min.y - APART - plate.y),
    };
    Rect::from_corners(Vec2::new(left, top), Vec2::new(left, top) + plate)
}

/// Puts the plate at its place, when the map or the screen changes.
fn fit(
    window: Single<&Window, With<PrimaryWindow>>,
    (map, dashboard): (Res<SmallMapArea>, Res<Dashboard>),
    (device, learned): (Res<Device>, Res<Learned>),
    (page, damage): (Option<Res<Page>>, Single<&Damage, With<Bike>>),
    mut now: ResMut<BikePlateArea>,
    mut plate: Single<&mut Node, With<BikePlate>>,
) {
    let place = (!thumbs_need_the_corners(*device, *learned)).then_some(dashboard.map_place);
    // While the player changes the dashboard, the plate lies beside the page.
    let previews = page.as_ref().is_some_and(|page| page.previews());
    let covered = page.filter(|_| previews).map_or(0.0, |page| page.covers());
    let moved = Vec2::X * covered * window.width();
    let map = Rect::from_corners(map.0.min - moved, map.0.max - moved);
    let next = area(window.size() - moved, map, place, dashboard.bike_size);
    let next = Rect::from_corners(next.min + moved, next.max + moved);
    now.set_if_neq(BikePlateArea(if has_a_place(&dashboard, previews, damage.0) {
        next
    } else {
        Rect::default()
    }));
    let sides = (px(next.min.x), px(next.min.y), px(next.width()), px(next.height()));
    if (plate.left, plate.top, plate.width, plate.height) != sides {
        (plate.left, plate.top, plate.width, plate.height) = sides;
    }
}

/// Whether the plate takes room on the screen: only for a broken bike, or while the player chooses
/// its size.
fn has_a_place(dashboard: &Dashboard, previews: bool, broken: Broken) -> bool {
    dashboard.bike && (previews || !broken.is_empty())
}

fn seen(yes: bool) -> Visibility {
    if yes { Visibility::Inherited } else { Visibility::Hidden }
}

fn show(
    (page, dashboard): (Option<Res<Page>>, Res<Dashboard>),
    damage: Single<&Damage, With<Bike>>,
    mut plate: Single<&mut Visibility, With<BikePlate>>,
) {
    let previews = page.as_ref().is_some_and(|page| page.previews());
    let has_a_place = has_a_place(&dashboard, previews, damage.0);
    plate.set_if_neq(seen(has_a_place && (previews || riding(page))));
}

/// Lights the broken parts. One that has just broken blinks.
fn light(
    time: Res<Time>,
    mut broke: MessageReader<PartBroke>,
    damage: Single<&Damage, With<Bike>>,
    mut blinking: Local<Vec<(Part, f32)>>,
    mut plate: Single<&mut BorderColor, With<BikePlate>>,
    mut lights: Query<(&Lights, &mut Visibility)>,
) {
    blinking.iter_mut().for_each(|(_, since)| *since += time.delta_secs());
    blinking.extend(broke.read().map(|broke| (broke.0, 0.0)));
    blinking.retain(|(_, since)| *since < BLINKS_FOR);
    let broken = damage.0;
    for (lights, mut visibility) in &mut lights {
        let since = blinking.iter().rev().find(|(part, _)| *part == lights.0).map(|it| it.1);
        visibility.set_if_neq(seen(broken.has(lights.0) && since.is_none_or(is_lit)));
    }
    plate.set_if_neq(BorderColor::all(edge(broken)));
}

/// Whether a blinking part shows its colour, this long after it broke. It starts lit.
fn is_lit(since: f32) -> bool {
    (since * BLINKS).fract() < 0.5
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::mini_map::small_map;

    /// From the smallest phone to a computer, and a phone held upright.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(667.0, 375.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(360.0, 740.0),
        Vec2::new(1280.0, 720.0),
    ];
    const PLACES: [Option<MapPlace>; 4] =
        [None, Some(MapPlace::BottomLeft), Some(MapPlace::BottomRight), Some(MapPlace::TopLeft)];

    #[test]
    fn each_part_has_its_own_drawing() {
        let cells: BTreeSet<_> = Part::ALL.map(cell).into();
        assert_eq!(cells.len(), Part::ALL.len());
        assert!(!cells.contains(&0), "the whole bike is there");
    }

    #[test]
    fn the_edge_has_the_colour_of_the_worst_part() {
        let small = Broken::default().with(Part::Mirror);
        assert_eq!(edge(Broken::default()), Color::NONE);
        assert_eq!(edge(small), RIPE_PLANTAIN);
        assert_eq!(edge(small.with(Part::Wheel)), ALARM);
    }

    #[test]
    fn the_plate_is_on_the_screen_and_never_over_the_map_or_the_settings_button() {
        let sizes = [75, 100, 200].map(Size::new);
        for (screen, place) in SCREENS.into_iter().flat_map(|at| PLACES.map(|place| (at, place))) {
            for (of_map, size) in sizes.into_iter().flat_map(|map| sizes.map(|size| (map, size))) {
                let map = small_map(screen, place, of_map);
                let button = Rect::from_corners(
                    Vec2::new(screen.x - side(screen.x) - THUMB, SIDE),
                    Vec2::new(screen.x - side(screen.x), SIDE + THUMB),
                );
                for map in [map, Rect::default()] {
                    let plate = area(screen, map, place, size);
                    let whole = Rect::from_corners(Vec2::ZERO, screen);
                    let at = format!("{plate:?} on {screen}, map {map:?}");
                    assert!(whole.contains(plate.min) && whole.contains(plate.max), "{at}");
                    assert!(plate.intersect(map).is_empty(), "{at}");
                    assert!(plate.intersect(button).is_empty(), "{at}");
                }
            }
        }
    }

    #[test]
    fn a_part_that_just_broke_starts_lit_and_goes_dark_in_turn() {
        assert!(is_lit(0.0) && !is_lit(0.4) && is_lit(0.7));
    }
}
