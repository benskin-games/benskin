//! Shows that the driver is tired: words when it starts and when it gets worse, and eyes that close by
//! themselves once he is exhausted. Who rides through the night also reads what the owner takes.

use benskin_sim::{
    fatigue::{Fatigue, Feels},
    story::Language,
};
use bevy::prelude::*;

use crate::{
    money_plate::number,
    purse::Evening,
    settings::Spoken,
    settings_page::{Page, TITLE_FONT, in_language, riding},
    theft::night::Morning,
    tired::WokeUp,
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM},
    weather::Day,
};

/// How long the words show during the ride, in seconds.
const SHOWN_SECONDS: f32 = 9.0;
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

/// From the top of the screen, in percent: under the words about a bent wheel.
const HEIGHT: f32 = 44.0;

/// The plate with the words.
#[derive(Component)]
struct Notice;

/// The words of the plate.
#[derive(Component)]
struct Says;

/// The upper or the lower lid of the eyes.
#[derive(Component)]
struct Lid;

/// Shows how tired the driver is. It needs `TiredPlugin`.
pub struct TiredViewPlugin;

impl Plugin for TiredViewPlugin {
    fn build(&self, app: &mut App) {
        // The bench has no nights.
        app.add_message::<Morning>()
            .add_systems(Startup, build)
            .add_systems(Update, (tell, close_the_eyes));
    }
}

/// The night is over, and the driver did not sleep.
fn morning(fee: i64, language: Language) -> String {
    let fee = number(fee);
    match language {
        Language::Fr => format!("Il est 7\u{a0}h. Le propriétaire a pris sa part\u{a0}: {fee}."),
        Language::En => format!("It is 7:00. The owner has taken his share: {fee}."),
    }
}

fn words(feels: Feels, language: Language) -> &'static str {
    let (french, english) = match feels {
        Feels::Fresh => ("", ""),
        // French has a space before a colon, and it does not break.
        Feels::Tired => (
            "Vous êtes fatigué\u{a0}: la moto répond en retard.\nDormez à la maison ou dans une chambre.",
            "You are tired: the bike answers late.\nSleep at home or in a room.",
        ),
        Feels::Exhausted => (
            "Vous êtes épuisé\u{a0}: vos yeux se ferment.\nArrêtez-vous et dormez dans un lieu sûr.",
            "You are exhausted: your eyes close.\nStop, and sleep in a safe place.",
        ),
    };
    in_language(language, french, english)
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    commands.spawn((
        Notice,
        Name::new("Tired"),
        Node {
            position_type: PositionType::Absolute,
            top: percent(HEIGHT),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        children![(
            Node {
                max_width: percent(94),
                padding: UiRect::axes(px(12), px(2)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(PLATE)),
            children![(Says, Text::default(), font, TextColor(CREAM))],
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

/// What the words were about a moment ago, and how long they still show.
#[derive(Default)]
struct Shown {
    feels: Option<Feels>,
    left: f32,
    words: String,
}

/// The words come when it gets worse, not when he wakes up a little better.
fn tell(
    (time, spoken): (Res<Time>, Option<Res<Spoken>>),
    page: Option<Res<Page>>,
    (woke_up, day): (Res<WokeUp>, Res<Day>),
    (mut evenings, mut mornings): (MessageReader<Evening>, MessageReader<Morning>),
    mut shown: Local<Shown>,
    mut notice: Single<&mut Visibility, With<Notice>>,
    mut text: Single<&mut Text, With<Says>>,
) {
    let language = spoken.map_or_else(|| Spoken::default().0, |spoken| spoken.0);
    let feels = woke_up.now(&day).feels();
    let before = shown.feels.replace(feels).unwrap_or(Feels::Fresh);
    // After a night of sleep, the page tells the bill.
    let slept = mornings.read().count() > 0;
    let paid = evenings.read().last().filter(|_| !slept);
    if let Some(Evening { fee }) = paid {
        *shown = Shown { left: SHOWN_SECONDS, words: morning(*fee, language), ..*shown };
    } else if feels > before {
        shown.left = SHOWN_SECONDS;
        shown.words = words(feels, language).into();
    } else if feels == Feels::Fresh {
        shown.left = 0.0;
    }
    let shows = riding(page) && shown.left > 0.0;
    if shows {
        shown.left -= time.delta_secs();
        if text.0 != shown.words {
            text.0.clone_from(&shown.words);
        }
    }
    notice.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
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
    (woke_up, day): (Res<WokeUp>, Res<Day>),
    mut passed: Local<f32>,
    mut lids: Query<(&mut Node, &mut Visibility), With<Lid>>,
) {
    let seconds = if riding(page) { time.delta_secs() } else { 0.0 };
    let (now, closed) = blink(woke_up.now(&day), *passed, seconds);
    *passed = now;
    let seen = if closed > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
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
    fn both_languages_say_where_to_sleep() {
        for feels in [Feels::Tired, Feels::Exhausted] {
            assert!(words(feels, Language::Fr).to_lowercase().contains("dormez"));
            assert!(words(feels, Language::En).to_lowercase().contains("sleep"));
        }
    }
}
