//! What is left of the driver's attention: a bar beside an eye that closes as it goes down. Once he is
//! exhausted, his own eyes close by themselves too.

use benskin_sim::{
    fatigue::{Fatigue, Feels},
    reaction::Reaction,
};
use bevy::prelude::*;

use crate::{
    reaction::Reactions,
    settings_page::{Page, SIDE, riding},
    ui::PLATE,
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
const FROM_THE_BOTTOM: f32 = 28.0;
const BAR: Vec2 = Vec2::new(62.0, 5.0);
/// On a narrower screen, the bar of the speed takes the middle, so this one lies above it.
const NARROW: f32 = 680.0;
const ABOVE_THE_SPEED: f32 = 76.0;
/// How high the plate is.
const HEIGHT: f32 = EYE + 4.0;
/// The eye is a square with two round corners, and stands on a pointed one.
const EYE: f32 = 20.0;
/// How wide that is.
const EYE_WIDTH: f32 = EYE * std::f32::consts::SQRT_2;
/// The eye never closes further than to this share, or nobody knows it for an eye.
const NARROWEST: f32 = 0.3;
const PUPIL: f32 = 8.0;
/// How much of the bar fills or empties in one second, so that the player sees a drink or a bite work.
const RUNS: f32 = 0.4;
/// He is fresh above this share, and the player sees nothing of it.
const FRESH: f32 = 0.7;
/// Below this the bar is red: his eyes close soon.
const LITTLE: f32 = 0.4;
/// From one time that his eyes close to the next, in seconds: when it starts, and at the worst.
const EVERY: (f32, f32) = (16.0, 7.0);
/// How long they take to close and to open again, in seconds: when it starts, and at the worst.
const CLOSED_FOR: (f32, f32) = (0.6, 1.1);
/// How far each lid comes at most, as a share of half the screen. The player always sees a strip of
/// the road.
const LOWEST: f32 = 0.85;
/// The edge of a lid is soft over this share of it.
const SOFT: f32 = 35.0;
/// Under the pages and the buttons, over the street.
const UNDER_THE_BUTTONS: GlobalZIndex = GlobalZIndex(-1);

/// The plate with the eye and the bar.
#[derive(Component)]
struct Plate;

/// The eye. It gets lower as it closes.
#[derive(Component)]
struct Eye;

/// The part of the bar that is full.
#[derive(Component)]
struct Left;

/// The upper or the lower lid of the eyes.
#[derive(Component)]
struct Lid;

/// Shows how attentive the driver is. It needs `TiredPlugin`.
pub struct FocusViewPlugin;

impl Plugin for FocusViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (show, fill, close_the_eyes));
    }
}

fn build(mut commands: Commands) {
    let round = |size: Vec2| Node {
        width: px(size.x),
        height: px(size.y),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let left = Node { width: percent(100), ..round(BAR) };
    let white = Node {
        position_type: PositionType::Absolute,
        border_radius: BorderRadius {
            top_left: Val::ZERO.into(),
            bottom_right: Val::ZERO.into(),
            ..BorderRadius::all(px(EYE))
        },
        ..round(Vec2::splat(EYE))
    };
    let turned = UiTransform::from_rotation(Rot2::degrees(-45.0));
    commands.spawn((
        Plate,
        Name::new("Focus"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(FROM_THE_BOTTOM),
            width: percent(100),
            padding: UiRect::horizontal(px(SIDE)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        children![(
            Node {
                height: px(HEIGHT),
                align_items: AlignItems::Center,
                column_gap: px(8),
                padding: UiRect::horizontal(px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(PLATE)),
            children![
                (
                    Eye,
                    UiTransform::default(),
                    round(Vec2::new(EYE_WIDTH, EYE)),
                    children![
                        (white, turned, BackgroundColor(CREAM)),
                        (round(Vec2::splat(PUPIL)), BackgroundColor(CHARCOAL))
                    ]
                ),
                (
                    Node { justify_content: JustifyContent::Start, ..round(BAR) },
                    BackgroundColor(CREAM.with_alpha(0.25)),
                    children![(Left, left, BackgroundColor(CREAM))]
                ),
            ],
        )],
    ));
    for is_upper in [true, false] {
        let mut stops = vec![
            ColorStop::percent(Color::BLACK, 0.0),
            ColorStop::percent(Color::BLACK, 100.0 - SOFT),
            ColorStop::percent(Color::BLACK.with_alpha(0.0), 100.0),
        ];
        let mut node = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(0),
            ..default()
        };
        let shade = if is_upper {
            node.top = px(0);
            LinearGradient::to_bottom(std::mem::take(&mut stops))
        } else {
            node.bottom = px(0);
            LinearGradient::to_top(std::mem::take(&mut stops))
        };
        commands.spawn((
            Lid,
            Name::new("Eyelid"),
            node,
            BackgroundGradient::from(shade),
            UNDER_THE_BUTTONS,
            Visibility::Hidden,
        ));
    }
}

/// Whether the player needs to see it: the bike answers late, or soon will.
fn matters(focus: f32, reaction: Reaction) -> bool {
    reaction != Reaction::SHARP || focus < FRESH
}

/// The drinks stand at the bottom of the screen in a bar, and the way out at the top left. So the bar
/// of his focus moves to the top right.
fn show(
    page: Option<Res<Page>>,
    reactions: Res<Reactions>,
    window: Option<Single<&Window>>,
    plate: Single<(&mut Visibility, &mut Node), With<Plate>>,
) {
    let (mut visibility, mut node) = plate.into_inner();
    let drinks = page.as_ref().is_some_and(|page| page.shows_bar());
    let (top, bottom, side) = if drinks {
        (px(SIDE), auto(), JustifyContent::End)
    } else {
        let is_narrow = window.is_some_and(|window| window.width() < NARROW);
        let bottom = if is_narrow { ABOVE_THE_SPEED } else { FROM_THE_BOTTOM };
        (auto(), px(bottom), JustifyContent::Center)
    };
    if (node.top, node.bottom, node.justify_content) != (top, bottom, side) {
        (node.top, node.bottom, node.justify_content) = (top, bottom, side);
    }
    let seen = drinks || (riding(page) && matters(reactions.focus(), reactions.now()));
    visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
}

/// The part of a narrow screen that the bar takes, from side to side. A wider one has room beside it.
pub(crate) fn area(screen: Vec2) -> Rect {
    if screen.x >= NARROW {
        return Rect::default();
    }
    let bottom = screen.y - ABOVE_THE_SPEED;
    Rect::new(0.0, bottom - HEIGHT, screen.x, bottom)
}

/// Yellow says that the bike answers late, and red that little is left.
fn color(focus: f32, reaction: Reaction) -> Color {
    match reaction == Reaction::SHARP {
        true => CREAM,
        false if focus > LITTLE => RIPE_PLANTAIN,
        false => BIKE_RED,
    }
}

/// The bar runs to its new length. At the start it is there at once.
fn fill(
    (time, reactions): (Res<Time>, Res<Reactions>),
    mut shown: Local<Option<f32>>,
    mut eye: Single<&mut UiTransform, With<Eye>>,
    mut left: Single<(&mut Node, &mut BackgroundColor), With<Left>>,
) {
    let focus = reactions.focus();
    let before = shown.unwrap_or(focus);
    let step = RUNS * time.delta_secs();
    let now = before + (focus - before).clamp(-step, step);
    if *shown != Some(now) {
        *shown = Some(now);
        eye.scale.y = NARROWEST + (1.0 - NARROWEST) * now;
        left.0.width = percent(100.0 * now);
    }
    left.1.set_if_neq(BackgroundColor(color(focus, reactions.now())));
}

/// How far the lids have come after so many seconds of riding, from 0 to 1. `before` counts on from
/// one time that they close to the next, from 0 to 1.
fn blink(fatigue: Fatigue, before: f32, seconds: f32) -> (f32, f32) {
    if fatigue.feels() < Feels::Exhausted {
        return (0.0, 0.0);
    }
    let between = |(from, to): (f32, f32)| from + (to - from) * fatigue.share();
    let (every, lasts) = (between(EVERY), between(CLOSED_FOR));
    let now = (before + seconds / every).fract();
    let share = ((now - 1.0) * every / lasts + 1.0).max(0.0);
    (now, (share * std::f32::consts::PI).sin().max(0.0) * LOWEST)
}

fn close_the_eyes(
    time: Res<Time>,
    page: Option<Res<Page>>,
    reactions: Res<Reactions>,
    mut passed: Local<f32>,
    mut lids: Query<(&mut Node, &mut Visibility), With<Lid>>,
) {
    let is_riding = riding(page);
    let seconds = if is_riding { time.delta_secs() } else { 0.0 };
    let (now, closed) = blink(reactions.feels(), *passed, seconds);
    *passed = now;
    // Over a page, they would stay where they are.
    let seen = if closed > 0.0 && is_riding { Visibility::Inherited } else { Visibility::Hidden };
    for (mut lid, mut visibility) in &mut lids {
        visibility.set_if_neq(seen);
        if closed > 0.0 {
            // The soft edge lies over the strip that stays open.
            lid.height = percent(50.0 * closed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far the lids are at each frame of so many seconds.
    fn lids(hours: f32, seconds: u16) -> Vec<f32> {
        let (fatigue, mut before) = (Fatigue::default().after(hours), 0.0);
        let mut frame = |_| {
            let (now, closed) = blink(fatigue, before, 1.0 / 60.0);
            before = now;
            closed
        };
        (0..seconds * 60).map(&mut frame).collect()
    }

    #[test]
    fn a_fresh_driver_sees_no_bar_and_a_tired_one_does() {
        assert!(!matters(1.0, Reaction::SHARP) && matters(0.5, Reaction::SHARP));
    }

    #[test]
    fn only_an_exhausted_driver_closes_his_eyes_and_never_quite() {
        assert!(lids(21.0, 60).iter().all(|closed| *closed == 0.0));
        for hours in [23.0, 30.0, 60.0] {
            let lids = lids(hours, 60);
            let furthest = lids.iter().copied().fold(0.0, f32::max);
            assert!((0.8..=LOWEST).contains(&furthest), "{furthest} after {hours} hours");
            // They come and go without a jump.
            assert!(lids.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.12));
        }
    }

    #[test]
    fn he_sees_the_road_most_of_the_time_and_less_the_longer_he_is_awake() {
        let shut = |hours| lids(hours, 240).iter().filter(|closed| **closed > 0.0).count();
        let (first, last) = (shut(23.0), shut(60.0));
        assert!(first < last);
        assert!(last < 240 * 60 / 5, "{last} frames");
    }

    #[test]
    fn the_color_warns_before_his_eyes_close() {
        let of = |hours| {
            let mut reactions = Reactions::default();
            reactions.pass_time(Fatigue::default().after(hours), 0.0);
            color(reactions.focus(), reactions.now())
        };
        assert_eq!([0.0, 14.0, 17.0, 23.0].map(of), [CREAM, CREAM, RIPE_PLANTAIN, BIKE_RED]);
    }
}
