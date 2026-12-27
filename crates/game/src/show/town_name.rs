//! The name of a town or a village, in a lower corner of the screen, for a few seconds after the
//! player rides into it. The settings page says in which corner.

use benskin_sim::region::Region;
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    bike_plate::BikePlateArea,
    dashboard::{Dashboard, NamePlace},
    focus_view,
    ground::Town,
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    mini_map::SmallMapArea,
    settings_page::{Page, TITLE_FONT, riding, side},
    stand_button,
    touch::Halves,
    travel::{CameTo, RodeInto},
    turbo_button::{bar_area, is_on_the_left},
    ui::{PLATE, TITLE},
    view::{CHARCOAL, CREAM},
};

/// How long the name takes to come, and to go, in seconds.
const FADES: f32 = 0.5;
/// How long the player has to read it between the two, in seconds.
const STAYS: f32 = 4.0;

// Sizes are in logical pixels.
/// Between the name and the edge of the screen under it.
const FROM_THE_BOTTOM: f32 = 16.0;
/// Between the name and what it lies above.
const APART: f32 = 8.0;

/// The plate with the name.
#[derive(Component)]
struct TownName;

/// The town or village that the player came to, and for how many seconds its name shows. The time only passes
/// while they ride, so nobody misses it behind a page.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
struct Arrived {
    name: &'static str,
    since: f32,
}

/// Shows the name of a town that the player comes to.
pub struct TownNamePlugin;

impl Plugin for TownNamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dashboard>()
            .init_resource::<Device>()
            .init_resource::<Learned>()
            .init_resource::<Halves>()
            .add_message::<CameTo>()
            .add_message::<RodeInto>()
            .add_systems(Startup, build)
            .add_systems(Update, (arrive, show, place).chain());
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(TITLE),
        ..default()
    };
    commands.spawn((
        TownName,
        Name::new("Name of the town"),
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(16), px(2)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(0.0)),
        Visibility::Hidden,
        children![(Text::default(), font, TextColor(CREAM.with_alpha(0.0)), TextLayout::no_wrap())],
    ));
}

/// Starts the name of the town or village that the player came to. A road has none: there, the last one
/// goes, until they ride into a village beside it.
fn arrive(
    mut commands: Commands,
    (time, page): (Res<Time>, Option<Res<Page>>),
    (mut came, mut rode): (MessageReader<CameTo>, MessageReader<RodeInto>),
    arrived: Option<ResMut<Arrived>>,
) {
    let village = rode.read().last().map(|it| it.0.name);
    if let Some(name) = village {
        came.clear();
        commands.insert_resource(Arrived { name, since: 0.0 });
    } else if let Some(CameTo(region)) = came.read().last() {
        match region.name() {
            Some(name) => commands.insert_resource(Arrived { name, since: 0.0 }),
            None => commands.remove_resource::<Arrived>(),
        }
    } else if let Some(mut arrived) = arrived
        && riding(page)
    {
        arrived.since += time.delta_secs();
        if arrived.since > STAYS + 2.0 * FADES {
            commands.remove_resource::<Arrived>();
        }
    }
}

/// How much of the name shows after so many seconds, from 0 to 1.
fn strength(since: f32) -> f32 {
    let (comes, goes) = (since / FADES, (STAYS + 2.0 * FADES - since) / FADES);
    comes.min(goes).clamp(0.0, 1.0)
}

fn show(
    (page, dashboard): (Option<Res<Page>>, Res<Dashboard>),
    (arrived, town): (Option<Res<Arrived>>, Res<Town>),
    plate: Single<(&mut Visibility, &mut BackgroundColor, &Children), With<TownName>>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let previews = page.as_ref().is_some_and(|page| page.previews_names());
    let (name, strength) = if dashboard.town_name == NamePlace::Hidden {
        ("", 0.0)
    } else if previews {
        // The player sees where it goes. A road has no name to show.
        (town.0.region.name().or(Region::LargeTown.name()).unwrap_or_default(), 1.0)
    } else {
        let arrived = arrived.filter(|_| riding(page));
        arrived.map_or(("", 0.0), |it| (it.name, strength(it.since)))
    };
    let (mut visibility, mut back, children) = plate.into_inner();
    let seen = if strength > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(seen);
    if strength == 0.0 {
        return;
    }
    back.set_if_neq(BackgroundColor(CHARCOAL.with_alpha(PLATE * strength)));
    for child in children {
        if let Ok((mut text, mut ink)) = texts.get_mut(*child) {
            ink.set_if_neq(TextColor(CREAM.with_alpha(strength)));
            if text.0 != name {
                text.0 = name.into();
            }
        }
    }
}

/// Where a name of this size lies on a screen: in its corner, above everything that is there already.
/// The smallest phone has no room above a large map and the speed. There it covers the last of the
/// `others` for its few seconds. `covered` is the width that the settings page takes on the left.
fn area(screen: Vec2, size: Vec2, on_the_left: bool, covered: f32, others: &[Rect]) -> Rect {
    let left =
        if on_the_left { covered + side(screen.x) } else { screen.x - side(screen.x) - size.x };
    let mut bottom = screen.y - FROM_THE_BOTTOM;
    // Above one thing, it may meet the next, so it looks as often as there are things.
    for _ in others {
        for other in others {
            let beside = other.max.x + APART <= left || left + size.x + APART <= other.min.x;
            let above = other.max.y + APART <= bottom - size.y || bottom + APART <= other.min.y;
            if !(other.is_empty() || beside || above) {
                bottom = other.min.y - APART;
            }
        }
    }
    match others.split_last() {
        Some((_, first)) if bottom < size.y => area(screen, size, on_the_left, covered, first),
        _ => Rect::new(left, bottom - size.y, left + size.x, bottom),
    }
}

fn place(
    window: Single<&Window, With<PrimaryWindow>>,
    (page, dashboard): (Option<Res<Page>>, Res<Dashboard>),
    (device, learned, halves): (Res<Device>, Res<Learned>, Res<Halves>),
    (map, bike): (Option<Res<SmallMapArea>>, Option<Res<BikePlateArea>>),
    plate: Single<(&mut Node, &ComputedNode, &Visibility), With<TownName>>,
) {
    let (mut node, computed, visibility) = plate.into_inner();
    if visibility == Visibility::Hidden {
        return;
    }
    let screen = window.size();
    let thumbs = thumbs_need_the_corners(*device, *learned);
    let bar_on_the_left = is_on_the_left(thumbs, *halves, &dashboard);
    let others = [
        map.map_or(Rect::default(), |map| map.0),
        bike.map_or(Rect::default(), |bike| bike.0),
        stand_button::area(*device, screen, bar_on_the_left),
        bar_area(screen, bar_on_the_left),
        focus_view::area(screen),
    ];
    let previews = page.as_ref().is_some_and(|page| page.previews_names());
    let covered = page.filter(|_| previews).map_or(0.0, |page| page.covers()) * screen.x;
    let size = computed.size() * computed.inverse_scale_factor();
    let on_the_left = dashboard.town_name == NamePlace::BottomLeft;
    let at = area(screen, size, on_the_left, covered, &others).min;
    let (left, top) = (px(at.x), px(at.y));
    if (node.left, node.top) != (left, top) {
        (node.left, node.top) = (left, top);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dashboard::{MapPlace, Size},
        mini_map::small_map,
    };

    /// The longest name takes about this much.
    const NAME: Vec2 = Vec2::new(260.0, 56.0);

    #[test]
    fn the_name_comes_stays_and_goes() {
        assert_eq!([0.0, FADES, FADES + STAYS, 9.0].map(strength), [0.0, 1.0, 1.0, 0.0]);
        assert!((strength(FADES / 2.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_name_is_on_the_screen_on_its_side_and_covers_neither_the_map_nor_the_speed() {
        let screens = [(568.0, 320.0), (844.0, 390.0), (360.0, 740.0), (1280.0, 720.0)];
        let places = [
            None,
            Some(MapPlace::BottomLeft),
            Some(MapPlace::BottomRight),
            Some(MapPlace::TopLeft),
        ];
        for screen in screens.map(Vec2::from) {
            for (place, size) in places.into_iter().flat_map(|it| [75, 200].map(|size| (it, size)))
            {
                let map = small_map(screen, place, Size::new(size));
                for (left, bar) in [(false, false), (false, true), (true, false), (true, true)] {
                    let others = [map, bar_area(screen, bar), focus_view::area(screen)];
                    let name = area(screen, NAME, left, 0.0, &others);
                    let at = format!("{name:?} on {screen}, map {map:?}");
                    let whole = Rect::from_corners(Vec2::ZERO, screen);
                    assert!(whole.contains(name.min) && whole.contains(name.max), "{at}");
                    assert_eq!(name.center().x < screen.x / 2.0, left, "{at}");
                    // Only the smallest phone with the largest map has no room.
                    let clear = if screen.y < 375.0 && size > 100 { 1 } else { others.len() };
                    let mut clear = others[..clear].iter();
                    assert!(clear.all(|it| name.intersect(*it).is_empty()), "{at}");
                }
            }
        }
    }

    #[test]
    fn a_name_beside_the_open_settings_leaves_the_page_free() {
        let screen = Vec2::new(1280.0, 720.0);
        assert!(area(screen, NAME, true, 486.0, &[]).min.x > 486.0);
    }

    /// Only what the name needs, without a window that draws.
    fn game() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .insert_resource(Town(crate::street::map()))
            .add_plugins(TownNamePlugin);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let step = std::time::Duration::from_millis(100);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
        app.update();
        app
    }

    /// The name on the screen after so many tenths of a second.
    fn seen(app: &mut App, tenths: u32) -> Option<String> {
        (0..tenths).for_each(|_| app.update());
        let world = app.world_mut();
        let mut plates = world.query_filtered::<(&Visibility, &Children), With<TownName>>();
        let (visibility, children) = plates.single(world).unwrap();
        let shows = *visibility != Visibility::Hidden;
        shows.then(|| world.get::<Text>(children[0]).unwrap().0.clone())
    }

    #[test]
    fn a_town_shows_its_name_for_a_moment_and_a_road_ends_it() {
        let mut app = game();
        assert_eq!(seen(&mut app, 5), None, "nobody came to a town yet");
        app.world_mut().write_message(CameTo(Region::ForestVillage));
        assert_eq!(seen(&mut app, 10).as_deref(), Some("Fond Brousse"));
        assert_eq!(seen(&mut app, 60), None);
        app.world_mut().write_message(CameTo(Region::MarketTown));
        assert_eq!(seen(&mut app, 10).as_deref(), Some("Grand Tchop"));
        app.world_mut().write_message(CameTo(Region::SecondRoad));
        assert_eq!(seen(&mut app, 2), None);
    }

    #[test]
    fn a_village_beside_the_road_shows_its_name_too() {
        let mut app = game();
        app.world_mut().write_message(CameTo(Region::SecondRoad));
        assert_eq!(seen(&mut app, 10), None);
        app.world_mut().write_message(RodeInto(Region::SecondRoad.villages()[0]));
        assert_eq!(seen(&mut app, 10).as_deref(), Some("Grandes Cornes"));
        assert_eq!(seen(&mut app, 60), None);
    }

    #[test]
    fn a_player_who_hides_the_names_sees_none() {
        let mut app = game();
        app.world_mut().resource_mut::<Dashboard>().town_name = NamePlace::Hidden;
        app.world_mut().write_message(CameTo(Region::MarketTown));
        assert_eq!(seen(&mut app, 10), None);
    }
}
