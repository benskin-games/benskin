//! Tells the player why the bike pulls to the right: its wheel is bent. The words show when the wheel
//! bends, and at the start of a ride on a bike that came back with a bent wheel.

use benskin_sim::{parts::Part, story::Language};
use bevy::prelude::*;

use crate::{
    bike::Bike,
    parts::Damage,
    settings::Spoken,
    settings_page::{Page, TITLE_FONT, in_language, riding},
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM},
};

/// How long the words show during the ride, in seconds.
const SHOWN_SECONDS: f32 = 8.0;

// Sizes are in logical pixels.
/// From the top of the screen, in percent, less `RAISED`: under the money and the button of the
/// controls on an upright phone, and above the hints of the thumbs on a low one.
const HEIGHT: f32 = 32.0;
const RAISED: f32 = 20.0;
const ICON: f32 = 36.0;

/// The plate with the words.
#[derive(Component)]
struct Notice;

/// The words of the plate.
#[derive(Component)]
struct Says;

/// Says that the wheel is bent, what it does and where to repair it.
pub(super) struct BentWheelPlugin;

impl Plugin for BentWheelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (show, write));
    }
}

fn words(language: Language) -> &'static str {
    in_language(
        language,
        // French has a space before a colon, and it does not break.
        "Roue voilée\u{a0}: la moto tire à droite.\nÀ réparer au garage.",
        "Bent wheel: the bike pulls to the right.\nFix it at the repair shop.",
    )
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    let icon = Node { width: px(ICON), height: px(ICON), flex_shrink: 0.0, ..default() };
    commands.spawn((
        Notice,
        Name::new("Bent wheel"),
        Node {
            position_type: PositionType::Absolute,
            top: percent(HEIGHT),
            margin: UiRect::top(px(-RAISED)),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        children![(
            Node {
                max_width: percent(94),
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::axes(px(12), px(2)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(CHARCOAL.with_alpha(PLATE)),
            children![
                // The same sign as on the map.
                (icon, ImageNode::new(assets.load("icons/map-repair-shop.png"))),
                (Says, Text::default(), font, TextColor(CREAM)),
            ],
        )],
    ));
}

/// Whether the wheel was bent a moment ago, and how long the words still show.
#[derive(Default)]
struct Shown {
    bent: bool,
    left: f32,
}

fn show(
    time: Res<Time>,
    page: Option<Res<Page>>,
    bike: Single<&Damage, With<Bike>>,
    mut shown: Local<Shown>,
    mut notice: Single<&mut Visibility, With<Notice>>,
) {
    let bent = bike.0.has(Part::Wheel);
    if bent != shown.bent {
        *shown = Shown { bent, left: if bent { SHOWN_SECONDS } else { 0.0 } };
    }
    let shows = riding(page) && shown.left > 0.0;
    if shows {
        shown.left -= time.delta_secs();
    }
    notice.set_if_neq(if shows { Visibility::Inherited } else { Visibility::Hidden });
}

fn write(spoken: Res<Spoken>, mut text: Single<&mut Text, With<Says>>) {
    let words = words(spoken.0);
    if text.0 != words {
        text.0 = words.into();
    }
}
