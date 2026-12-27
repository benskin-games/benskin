//! What each hint of the first rides says, on a dark plate above its mark. The hand of the player
//! comes from below, so nothing is written there.

use benskin_sim::story::Language;
use bevy::{input::touch::Touches, prelude::*, window::PrimaryWindow};

use super::{
    Finger, Learned, MARK_RADIUS, Ride, SAFE_SIDE, SwapHint, bent_wheel::BentWheelPlugin, fingers,
    hint_place,
};
use crate::{
    dashboard::Dashboard,
    look::Device,
    settings::Spoken,
    settings_page::{Page, TITLE_FONT, in_language, riding},
    speech_bubble::{self, Room},
    touch::Halves,
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM},
};

/// Room for the longest words on one line, in logical pixels, as all sizes here.
const WIDTH: f32 = 212.0;
/// The words between the two thumbs may be longer.
const WIDTH_BETWEEN: f32 = 300.0;
/// Room for two lines, on a screen that is too narrow for `WIDTH`.
const HEIGHT: f32 = 66.0;
/// The plate of words on one line, at the bottom of that room.
const LINE: f32 = 34.0;
/// Between the mark of a thumb and the words above it.
const GAP: f32 = 12.0;
/// Room at the edge of a screen that is held upright, which has no notch at its sides.
const EDGE: f32 = 8.0;

/// What the words teach.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Lesson {
    Steer,
    Accelerate,
    Brake,
    Swap,
}

/// The text of a lesson, on its plate.
#[derive(Component)]
struct Says(Lesson);

impl Lesson {
    const ALL: [Self; 4] = [Self::Steer, Self::Accelerate, Self::Brake, Self::Swap];

    fn words(self, language: Language) -> &'static str {
        // French has a space before a colon, and it does not break.
        let (french, english) = match self {
            Self::Steer => ("Glisser\u{a0}: tourner", "Slide: steer"),
            Self::Accelerate => ("Maintenir\u{a0}: accélérer", "Hold: accelerate"),
            Self::Brake => ("Glisser\u{a0}: freiner", "Slide: brake"),
            Self::Swap => ("Pincer\u{a0}: échanger les pouces", "Pinch: swap thumbs"),
        };
        in_language(language, french, english)
    }

    /// Whether the words show, beside the same mark as the hint without words.
    fn shows(self, learned: Learned, swaps: bool) -> bool {
        match self {
            Self::Steer => !learned.steer,
            Self::Accelerate => !learned.accelerate,
            Self::Brake => learned.accelerate && !learned.brake,
            Self::Swap => swaps,
        }
    }

    /// The part of the screen that holds the words, at its bottom.
    fn place(self, halves: Halves, fingers: &[Finger], screen: Vec2) -> Rect {
        let middle = screen.x / 2.0;
        let on_left = (self == Self::Steer) != halves.swapped;
        let thumb = match self {
            Self::Swap => None,
            _ => fingers.iter().find(|finger| (finger.start.x < middle) == on_left),
        };
        let mark = hint_place(thumb, on_left, screen);
        let edge = if middle >= SAFE_SIDE + WIDTH { SAFE_SIDE } else { EDGE };
        let width = match self {
            Self::Swap => WIDTH_BETWEEN.min(screen.x - 2.0 * edge),
            _ => WIDTH.min(middle - edge),
        };
        let left = match self {
            Self::Swap => middle - width / 2.0,
            _ if on_left => (mark.x - width / 2.0).clamp(edge, middle - width),
            _ => (mark.x - width / 2.0).clamp(middle, screen.x - edge - width),
        };
        let bottom = mark.y - MARK_RADIUS - GAP;
        Rect::new(left, bottom - HEIGHT, left + width, bottom)
    }
}

/// Whether a bubble with the words of a person lies over the words of a hint at this place. The hint
/// then waits: the person stops after a few seconds.
fn is_under(place: Rect, bubble: Option<Rect>) -> bool {
    let line = Rect { min: Vec2::new(place.min.x, place.max.y - LINE), ..place };
    bubble.is_some_and(|bubble| !bubble.intersect(line).is_empty())
}

/// Writes what the hints of the first rides mean, and why a bent wheel pulls the bike, in the language
/// of the settings.
pub struct HintWordsPlugin;

impl Plugin for HintWordsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(BentWheelPlugin)
            .add_systems(Startup, make_plates)
            .add_systems(Update, show);
    }
}

fn make_plates(mut commands: Commands, assets: Res<AssetServer>) {
    for lesson in Lesson::ALL {
        let font = TextFont {
            font: assets.load(TITLE_FONT).into(),
            font_size: FontSize::Px(SMALL),
            ..default()
        };
        commands.spawn((
            lesson,
            Name::new("Words of a hint"),
            Node {
                position_type: PositionType::Absolute,
                height: px(HEIGHT),
                align_items: AlignItems::End,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            children![(
                Node {
                    padding: UiRect::axes(px(12), px(2)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(CHARCOAL.with_alpha(PLATE)),
                children![(
                    Says(lesson),
                    Text::default(),
                    font,
                    TextColor(CREAM),
                    TextLayout::justify(Justify::Center)
                )],
            )],
        ));
    }
}

/// The place of the speech bubble, and whether it shows.
type Bubble<'w, 's> = Query<'w, 's, (&'static Node, &'static Visibility), With<Room>>;

/// Only a thumb on a touchscreen slides, holds and pinches.
fn show(
    (page, device, spoken): (Option<Res<Page>>, Res<Device>, Res<Spoken>),
    (dashboard, touches): (Res<Dashboard>, Res<Touches>),
    (learned, hint, halves): (Res<Learned>, Res<SwapHint>, Res<Halves>),
    (bike, walkers): Ride,
    (window, bubble): (Single<&Window, With<PrimaryWindow>>, Bubble),
    mut plates: Query<(&Lesson, &mut Node, &mut Visibility), Without<Room>>,
    mut texts: Query<(&Says, &mut Text)>,
) {
    let rides = riding(page) && walkers.is_empty();
    let teaches = dashboard.hints && rides && *device == Device::Touch;
    let swaps = hint.shows(*learned, bike.length());
    let fingers = fingers(&touches);
    let bubble = bubble.iter().find_map(|(node, shown)| speech_bubble::taken(node, *shown));
    for (lesson, mut node, mut visibility) in &mut plates {
        if !teaches || !lesson.shows(*learned, swaps) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let place = lesson.place(*halves, &fingers, window.size());
        if is_under(place, bubble) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let now = (px(place.min.x), px(place.min.y), px(place.width()));
        if (node.left, node.top, node.width) != now {
            (node.left, node.top, node.width) = now;
        }
    }
    for (says, mut text) in &mut texts {
        let words = says.0.words(spoken.0);
        if text.0 != words {
            text.0 = words.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the smallest phone to the largest one, held sideways, and one held upright.
    const SCREENS: [Vec2; 5] = [
        Vec2::new(568.0, 320.0),
        Vec2::new(667.0, 375.0),
        Vec2::new(844.0, 390.0),
        Vec2::new(956.0, 440.0),
        Vec2::new(360.0, 740.0),
    ];
    const SWAPPED: [Halves; 2] = [Halves { swapped: false }, Halves { swapped: true }];

    fn thumb_at(x: f32, y: f32) -> Finger {
        Finger { start: Vec2::new(x, y), position: Vec2::new(x, y) }
    }

    #[test]
    fn the_words_come_and_go_with_their_hint() {
        let shown = |learned, swaps| Lesson::ALL.map(|lesson| lesson.shows(learned, swaps));
        let new = Learned { steer: false, accelerate: false, brake: false };
        assert_eq!(shown(new, false), [true, true, false, false]);
        assert_eq!(shown(Learned { accelerate: true, ..new }, false), [true, false, true, false]);
        assert_eq!(shown(Learned::ALL, false), [false; 4]);
        assert_eq!(shown(Learned::ALL, true), [false, false, false, true]);
    }

    #[test]
    fn the_words_stay_on_the_half_of_their_gesture_and_away_from_a_notch() {
        for screen in SCREENS {
            let corners = [thumb_at(0.0, screen.y), thumb_at(screen.x, screen.y)];
            let inner = [thumb_at(screen.x / 2.0 - 1.0, 200.0), thumb_at(screen.x / 2.0, 200.0)];
            let edge = if screen.x > screen.y { SAFE_SIDE } else { EDGE };
            for (halves, fingers) in
                SWAPPED.into_iter().flat_map(|it| [(it, &[][..]), (it, &corners), (it, &inner)])
            {
                for lesson in [Lesson::Steer, Lesson::Accelerate, Lesson::Brake] {
                    let place = lesson.place(halves, fingers, screen);
                    let half = if (lesson == Lesson::Steer) != halves.swapped {
                        (edge, screen.x / 2.0)
                    } else {
                        (screen.x / 2.0, screen.x - edge)
                    };
                    let inside = place.min.x >= half.0 && place.max.x <= half.1;
                    assert!(inside, "{lesson:?} at {place:?} on {screen}");
                }
            }
        }
    }

    #[test]
    fn a_hint_waits_while_a_bubble_lies_over_it() {
        let hint = Rect::new(60.0, 200.0, 272.0, 266.0);
        let bubble = |left: f32, top: f32| Some(Rect::new(left, top, left + 250.0, top + 100.0));
        assert!(is_under(hint, bubble(100.0, 180.0)));
        assert!(!is_under(hint, bubble(300.0, 180.0)) && !is_under(hint, bubble(100.0, 100.0)));
        assert!(!is_under(hint, None));
    }

    #[test]
    fn the_hand_never_hides_the_words() {
        let thumb = thumb_at(640.0, 250.0);
        let place = Lesson::Brake.place(Halves::default(), &[thumb], SCREENS[2]);
        assert!(place.max.y < thumb.start.y - MARK_RADIUS, "{place:?}");
        assert!((place.center().x - thumb.start.x).abs() < 1.0, "{place:?}");
    }

    #[test]
    fn the_french_words_use_a_space_that_the_font_has() {
        // Baloo 2 has the space U+00A0, and not U+202F.
        for words in Lesson::ALL.map(|lesson| lesson.words(Language::Fr)) {
            assert!(words.contains("\u{a0}:") && !words.contains('\u{202f}'), "{words}");
        }
    }
}
