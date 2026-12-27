//! The line that someone says, in a bubble beside their head. It stays off the road ahead of the
//! bike. Someone who is out of the picture speaks from a box at the top right.

use benskin_sim::story::Moment;
use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    client,
    mirror::Eye,
    settings::Spoken,
    settings_page::{Page, TEXT_FONT, riding, side},
    speech::{Speech, Voice},
    ui::SMALL,
    view::{CHARCOAL, CREAM},
};

// Sizes are in logical pixels.
/// The widest and the narrowest room for a bubble. Most lines take two lines of text.
const WIDTH: f32 = 250.0;
const NARROWEST: f32 = 190.0;
/// Room for three lines of text.
const HEIGHT: f32 = 100.0;
/// Between the head and the bubble.
const GAP: f32 = 44.0;
/// Between the head and a bubble above it: the face of a client who is not calm goes there.
const GAP_ABOVE: f32 = 76.0;
const EDGE: f32 = 8.0;
/// Under the button that opens the settings, and lower on a screen where the money is under the map.
const TOP: f32 = 72.0;
const TOP_NARROW: f32 = 212.0;
const NARROW: f32 = 500.0;
const TAIL: f32 = 14.0;
/// Whoever is this far to the right of the middle is not on the bike.
const BESIDE_THE_BIKE: f32 = 20.0;
/// A bubble goes to the other side in the middle of a line only when its speaker is this far over
/// the middle: a runner, and never a client whose bike leans.
const OVER_THE_MIDDLE: f32 = 80.0;

/// The room that holds the bubble.
#[derive(Component)]
pub(crate) struct Room;
/// The bubble itself.
#[derive(Component)]
struct Bubble;
/// The tip that shows who speaks.
#[derive(Component)]
struct Tail;
/// The words.
#[derive(Component)]
struct Words;

/// The part of the screen that a bubble takes now, if someone speaks.
pub(crate) fn taken(node: &Node, visibility: Visibility) -> Option<Rect> {
    match (node.left, node.top, node.width) {
        (Val::Px(left), Val::Px(top), Val::Px(width)) if visibility != Visibility::Hidden => {
            Some(Rect::new(left, top, left + width, top + HEIGHT))
        }
        _ => None,
    }
}

/// Which side of the speaker the bubble is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Above,
    /// The speaker is out of the picture.
    Nowhere,
}

/// Shows what people say.
pub struct SpeechBubblePlugin;

impl Plugin for SpeechBubblePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build)
            .add_systems(Update, (show, write).run_if(resource_exists::<Speech>));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TEXT_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let tail = Node {
        position_type: PositionType::Absolute,
        width: px(TAIL),
        height: px(TAIL),
        ..default()
    };
    commands.spawn((
        Room,
        Name::new("Speech"),
        Node {
            position_type: PositionType::Absolute,
            height: px(HEIGHT),
            align_items: AlignItems::End,
            ..default()
        },
        Visibility::Hidden,
        children![(
            Bubble,
            Node {
                padding: UiRect::axes(px(12), px(4)),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            // The opposite of a plate of the interface: here a person speaks, and not the game.
            BackgroundColor(CREAM),
            children![
                (
                    Tail,
                    tail,
                    BackgroundColor(CREAM),
                    UiTransform::from_rotation(Rot2::degrees(45.0))
                ),
                (Words, Text::default(), font, TextColor(CHARCOAL)),
            ],
        )],
    ));
}

/// The side of a head that leaves the road free, from the side where the bubble of this line
/// already is. The fare of a client on the bike shows on their right, so their bubble goes to the
/// left.
fn away_from_the_road(before: Option<Side>, head: Option<Vec2>, screen: Vec2) -> Side {
    let over = head.map_or(0.0, |head| head.x - screen.x / 2.0);
    let from = match before {
        None => BESIDE_THE_BIKE,
        Some(Side::Right) => -OVER_THE_MIDDLE,
        Some(_) => OVER_THE_MIDDLE,
    };
    if over > from { Side::Right } else { Side::Left }
}

/// Where a bubble goes for a head at this place of the screen: on the `wanted` side when it has
/// room there.
fn place(head: Option<Vec2>, wanted: Side, screen: Vec2) -> (Side, Rect) {
    let edge = side(screen.x);
    let inside = Rect::new(edge, EDGE, screen.x - edge, screen.y - EDGE);
    let Some(head) = head.filter(|head| inside.contains(*head)) else {
        let top = if screen.x < NARROW { TOP_NARROW } else { TOP };
        let from = inside.max.x - WIDTH.min(inside.width());
        return (Side::Nowhere, Rect::new(from, top, inside.max.x, top + HEIGHT));
    };
    let left = head.x - GAP - inside.min.x;
    let right = inside.max.x - head.x - GAP;
    let (on_the_left, on_the_right) = (left >= NARROWEST, right >= NARROWEST);
    let room = |from, width, bottom: f32| {
        let bottom = bottom.max(inside.min.y + HEIGHT);
        Rect::new(from, bottom - HEIGHT, from + width, bottom)
    };
    if on_the_left && (wanted == Side::Left || !on_the_right) {
        let width = WIDTH.min(left);
        (Side::Left, room(head.x - GAP - width, width, head.y))
    } else if on_the_right {
        (Side::Right, room(head.x + GAP, WIDTH.min(right), head.y))
    } else {
        let width = WIDTH.min(inside.width());
        let from = (head.x - width / 2.0).clamp(inside.min.x, inside.max.x - width);
        (Side::Above, room(from, width, head.y - GAP_ABOVE))
    }
}

/// A line, by who says it and when, and the side of its bubble.
type SideOfALine = ((Voice, Moment), Side);

type TailOnly = (With<Tail>, Without<Room>);

fn show(
    (speech, page): (Res<Speech>, Option<Res<Page>>),
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), Eye>,
    people: Query<&GlobalTransform, Without<Camera3d>>,
    mut room: Single<(&mut Node, &mut Visibility), With<Room>>,
    mut tail: Single<(&mut Node, &mut Visibility), TailOnly>,
    (mut last, mut side_before): (Local<Vec3>, Local<Option<SideOfALine>>),
) {
    let (node, visibility) = &mut *room;
    let Some(said) = speech.now().filter(|_| riding(page)) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    match said.voice {
        Voice::Place(mouth) => *last = mouth,
        // Whoever is gone still ends their line where they were.
        Voice::Person(person) => {
            if let Ok(body) = people.get(person) {
                *last = body.translation() + Vec3::Y * client::SIZE.y / 2.0;
            }
        }
    }
    let seen = camera.iter().next();
    let head = seen.and_then(|(camera, from)| camera.world_to_viewport(from, *last).ok());
    let line = (said.voice, said.moment);
    let before = side_before.filter(|(before, _)| *before == line).map(|(_, side)| side);
    let wanted = away_from_the_road(before, head, window.size());
    *side_before = Some((line, wanted));
    let (side, rect) = place(head, wanted, window.size());
    node.set_if_neq(Node {
        left: px(rect.min.x),
        top: px(rect.min.y),
        width: px(rect.width()),
        justify_content: match side {
            Side::Left | Side::Nowhere => JustifyContent::End,
            Side::Right => JustifyContent::Start,
            Side::Above => JustifyContent::Center,
        },
        align_items: if side == Side::Nowhere { AlignItems::Start } else { AlignItems::End },
        ..node.clone()
    });

    let (node, visibility) = &mut *tail;
    let shown = if side == Side::Nowhere { Visibility::Hidden } else { Visibility::Inherited };
    visibility.set_if_neq(shown);
    let (out, up) = (px(-TAIL / 3.0), px(12));
    let (left, right, bottom) = match side {
        Side::Left => (auto(), out, up),
        Side::Right => (out, auto(), up),
        Side::Above | Side::Nowhere => (percent(48), auto(), out),
    };
    node.set_if_neq(Node { left, right, bottom, ..node.clone() });
}

fn write(speech: Res<Speech>, spoken: Res<Spoken>, mut words: Single<&mut Text, With<Words>>) {
    let Some(said) = speech.now() else { return };
    let now = said.line.in_language(spoken.0);
    if words.0 != now {
        words.0 = now.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the smallest phone to a computer, and one phone held upright.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(956.0, 440.0),
        Vec2::new(1920.0, 1080.0),
        Vec2::new(360.0, 740.0),
    ];

    #[test]
    fn a_bubble_stays_on_the_screen_wherever_the_head_is() {
        for screen in SCREENS {
            let heads = (0..=20).flat_map(|x| (0..=20).map(move |y| Vec2::new(x as f32, y as f32)));
            for head in heads.map(|share| Some(share / 20.0 * screen)).chain([None]) {
                for wanted in [Side::Left, Side::Right] {
                    let (side, room) = place(head, wanted, screen);
                    let all = Rect::from_corners(Vec2::ZERO, screen);
                    assert!(all.contains(room.min) && all.contains(room.max), "{side:?} {room:?}");
                    assert!(room.width() >= NARROWEST, "{room:?} on {screen}");
                }
            }
        }
    }

    /// The bike is in the middle of the picture, with its road above it.
    #[test]
    fn nobody_hides_the_road_ahead_on_a_wide_screen() {
        for screen in &SCREENS[1..4] {
            let middle = screen.x / 2.0;
            for (x, expected) in [(middle, Side::Left), (middle + 40.0, Side::Right)] {
                let head = Some(Vec2::new(x, screen.y * 0.5));
                let (side, room) = place(head, away_from_the_road(None, head, *screen), *screen);
                assert_eq!(side, expected);
                assert!(room.max.x <= middle || room.min.x >= middle, "{room:?} on {screen}");
            }
        }
    }

    #[test]
    fn a_bubble_changes_sides_for_a_runner_and_not_for_a_bike_that_leans() {
        let screen = SCREENS[1];
        let side = |before, over| {
            away_from_the_road(Some(before), Some(screen / 2.0 + Vec2::X * over), screen)
        };
        assert_eq!(side(Side::Left, 40.0), Side::Left);
        assert_eq!(side(Side::Right, -40.0), Side::Right);
        assert_eq!(side(Side::Left, 100.0), Side::Right);
        assert_eq!(side(Side::Right, -100.0), Side::Left);
    }

    #[test]
    fn a_bubble_above_a_head_leaves_room_for_the_worried_face() {
        let head = Vec2::new(180.0, 400.0);
        let (side, room) = place(Some(head), Side::Left, SCREENS[4]);
        assert_eq!(side, Side::Above);
        assert!(room.max.y <= head.y - GAP_ABOVE);
    }
}
