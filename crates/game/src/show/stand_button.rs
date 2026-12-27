//! The button that makes the driver stand on the footrests, for the thumb that accelerates. It lies above
//! the bar of the speed. A keyboard and a gamepad have their own, so only a touchscreen shows it. It
//! waits for the hints of the thumbs, which need the same corner: a new player learns to ride first.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{
    dashboard::Dashboard,
    flight::Stance,
    focus_view,
    hud::{Learned, thumbs_need_the_corners},
    look::Device,
    on_foot::OnFoot,
    settings::Spoken,
    settings_page::{Page, Press, THUMB, TITLE_FONT, riding},
    touch::Halves,
    turbo_button::{bar_area, is_on_the_left},
    ui::{PLATE, SMALL},
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN},
};

// Sizes are in logical pixels.
/// Between the button and what lies under it.
const APART: f32 = 8.0;
/// The yellow line around it while the driver stands.
const LINE: f32 = 3.0;
/// Wide enough for its word in both languages.
const WIDTH: f32 = 76.0;

#[derive(Component)]
struct StandButton;
/// What is written on it.
#[derive(Component)]
struct Word;

/// Shows the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct StandButtonPlugin;

impl Plugin for StandButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(
            Update,
            (
                show,
                place,
                light.run_if(resource_changed::<Stance>),
                write.run_if(resource_exists_and_changed::<Spoken>),
            ),
        );
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let font = TextFont {
        font: assets.load(TITLE_FONT).into(),
        font_size: FontSize::Px(SMALL),
        ..default()
    };
    commands.spawn((
        StandButton,
        Press::Stand,
        Name::new("Stand button"),
        Node {
            position_type: PositionType::Absolute,
            width: px(WIDTH),
            height: px(THUMB),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(LINE)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(CHARCOAL.with_alpha(PLATE)),
        BorderColor::all(Color::NONE),
        Visibility::Hidden,
        children![(Word, Text::default(), font, TextColor(CREAM), TextLayout::no_wrap())],
    ));
}

fn word(language: Language) -> &'static str {
    match language {
        Language::Fr => "Debout",
        Language::En => "Stand",
    }
}

fn write(spoken: Res<Spoken>, mut words: Single<&mut Text, With<Word>>) {
    words.0 = word(spoken.0).into();
}

fn shows(device: Device, learned: Learned, rides: bool) -> bool {
    device == Device::Touch && learned == Learned::ALL && rides
}

fn show(
    (page, device, learned): (Option<Res<Page>>, Res<Device>, Res<Learned>),
    walkers: Query<(), With<OnFoot>>,
    mut button: Single<&mut Visibility, With<StandButton>>,
) {
    let seen = shows(*device, *learned, riding(page) && walkers.is_empty());
    button.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
}

/// The part of the screen that the button takes on this device, for whatever must stay clear of it.
pub(crate) fn area(device: Device, screen: Vec2, on_the_left: bool) -> Rect {
    if !shows(device, Learned::ALL, true) {
        return Rect::default();
    }
    let bar = bar_area(screen, on_the_left);
    let under = [bar, focus_view::area(screen)].into_iter().filter(|it| !it.is_empty());
    let bottom = under.map(|it| it.min.y).fold(screen.y, f32::min) - APART;
    let left = if on_the_left { bar.min.x } else { bar.max.x - WIDTH };
    Rect::new(left, bottom - THUMB, left + WIDTH, bottom)
}

fn place(
    window: Single<&Window>,
    (device, learned): (Res<Device>, Res<Learned>),
    (halves, dashboard): (Res<Halves>, Res<Dashboard>),
    mut button: Single<&mut Node, With<StandButton>>,
) {
    let thumbs = thumbs_need_the_corners(*device, *learned);
    let at = area(*device, window.size(), is_on_the_left(thumbs, *halves, &dashboard)).min;
    let (left, top) = (px(at.x), px(at.y));
    if (button.left, button.top) != (left, top) {
        (button.left, button.top) = (left, top);
    }
}

fn light(stance: Res<Stance>, mut button: Single<&mut BorderColor, With<StandButton>>) {
    let color = if stance.stands() { RIPE_PLANTAIN } else { Color::NONE };
    button.set_if_neq(BorderColor::all(color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_on_every_phone_beside_the_thumb_and_covers_nothing() {
        for screen in [(568.0, 320.0), (844.0, 390.0), (360.0, 740.0)].map(Vec2::from) {
            for on_the_left in [false, true] {
                let button = area(Device::Touch, screen, on_the_left);
                assert!(button.min.min_element() >= 0.0 && button.max.cmple(screen).all());
                for other in [bar_area(screen, on_the_left), focus_view::area(screen)] {
                    assert!(button.intersect(other).is_empty(), "{button:?} on {screen}");
                }
            }
        }
    }

    #[test]
    fn only_a_touchscreen_has_it() {
        for device in [Device::Keys, Device::Gamepad] {
            assert!(area(device, Vec2::new(1280.0, 720.0), false).is_empty());
            assert!(!shows(device, Learned::ALL, true));
        }
        assert!(shows(Device::Touch, Learned::ALL, true));
        assert!(!shows(Device::Touch, Learned::ALL, false));
    }

    #[test]
    fn it_waits_until_the_hints_of_the_thumbs_are_gone() {
        assert!(!shows(Device::Touch, Learned::default(), true));
    }
}
