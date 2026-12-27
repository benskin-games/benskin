//! The settings page, in four tabs: the game, the graphics, the dashboard and the sound. It is a rail
//! on the left, so that the player sees each camera as they choose it, or the whole screen when
//! the game fills the screen.
//!
//! It opens at any time, with a finger, the mouse, the keyboard or a gamepad. The ride goes on
//! behind it without the player's hands: whoever reads the settings in the traffic pays for it.

use bevy::{input::InputSystems, prelude::*};

use crate::{
    bindings::Bindings,
    counter_page::Chosen,
    dashboard::Dashboard,
    finish::ModelDetail,
    gearbox::ManualGears,
    headlamp::Flip,
    photo::PhotoAsk,
    shake::Shakes,
    smaller_picture::Sharpness,
    theft::Guard,
    touch::OnButtons,
    view::{CREAM, RIPE_PLANTAIN},
};

mod bar;
mod beside_the_bike;
mod controls;
mod corner;
mod held;
mod input;
mod layout;
mod night;
mod overview;
mod page;
mod rows;
mod title;

pub(crate) use crate::speech::in_language;
pub use bar::BarPagePlugin;
pub(crate) use corner::Corner;
pub use input::Press;
use input::drive;
pub(crate) use input::{Pressable, pressed_at};
use layout::{Line, Opener, Panel, Words, build_page, fit};
pub(crate) use layout::{button_node, side};
pub use night::{NightAsk, NightPagePlugin};
pub(crate) use overview::KeyLetter;
pub use page::{Page, Sheet, Tab};
use rows::Choices;
pub(crate) use rows::quality_name;
pub use title::{GameAsk, TitlePlugin};

pub(crate) const TEXT_FONT: &str = "fonts/Baloo2-Medium.ttf";
pub(crate) const TITLE_FONT: &str = "fonts/Baloo2-Bold.ttf";
// Sizes are in logical pixels.
/// A thumb needs this much to hit a button.
pub(crate) const THUMB: f32 = 44.0;
/// Room at the side of any other screen.
pub(crate) const SIDE: f32 = 12.0;

/// Whether the player's hands ride the bike: not on the page, nor without one.
pub(crate) fn riding(page: Option<Res<Page>>) -> bool {
    page.is_none_or(|page| !page.covers_the_ride() && !page.held)
}

/// Reads the input for the page. The bike reads it afterwards, so that a press on a button never
/// makes it ride.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PageInput;

/// Shows the settings page and the button that opens it, and changes the settings.
pub struct SettingsPagePlugin;

impl Plugin for SettingsPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Page>()
            .init_resource::<Bindings>()
            .init_resource::<Dashboard>()
            .init_resource::<ModelDetail>()
            .init_resource::<Shakes>()
            .init_resource::<Sharpness>()
            .add_message::<PhotoAsk>()
            .init_resource::<OnButtons>()
            .init_resource::<ManualGears>()
            .add_message::<Flip>()
            .add_message::<Guard>()
            .init_resource::<Chosen>()
            .add_systems(Startup, build_page)
            .add_systems(PreUpdate, drive.in_set(PageInput).after(InputSystems))
            .add_systems(Update, (fit, corner::arrange, (show, write, mark).run_if(page_shown)));
        controls::add(app);
        overview::add(app);
    }
}

fn page_shown(page: Res<Page>) -> bool {
    page.is_open() || page.is_changed()
}

/// Shows the page, or the button that opens it. The start of the game has its own.
fn show(
    page: Res<Page>,
    mut panel: Single<&mut Visibility, With<Panel>>,
    mut opener: Single<&mut Visibility, (With<Opener>, Without<Panel>)>,
) {
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    panel.set_if_neq(seen(page.is_open() && !page.shows_overview() && !page.changes_controls()));
    opener.set_if_neq(seen(!page.is_open() && !page.takes_pictures() && !page.covers_everything()));
}

/// Writes the words in the language of the player, with the value of each setting.
fn write(page: Res<Page>, choices: Choices, mut texts: Query<(&Words, &mut Text)>) {
    let language = choices.language.0;
    for (words, mut text) in &mut texts {
        let now = match *words {
            Words::Tab(tab) => tab.name(language, page.narrow).into(),
            Words::Play if page.asks_first() => in_language(language, "Retour", "Back").into(),
            Words::Play => in_language(language, "Jouer", "Play").into(),
            Words::Label(row) => row.label(language).into(),
            Words::Value(row) => choices.value(row),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Marks the row that the arrows change, and the part of the settings that shows.
fn mark(
    page: Res<Page>,
    mut lines: Query<(&Line, &mut BackgroundColor)>,
    mut tabs: Query<(&Press, &mut BorderColor)>,
) {
    for (press, mut line) in &mut tabs {
        if let Press::Turn(tab) = press {
            let color = if *tab == page.tab { RIPE_PLANTAIN } else { Color::NONE };
            line.set_if_neq(BorderColor::all(color));
        }
    }
    for (line, mut color) in &mut lines {
        let marked = if line.0 == page.chosen { CREAM.with_alpha(0.05) } else { Color::NONE };
        color.set_if_neq(BackgroundColor(marked));
    }
}

#[cfg(test)]
mod tests;
