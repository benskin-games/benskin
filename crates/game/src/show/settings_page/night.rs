//! The end of the day: where the bike sleeps, what may happen to it, and how the night went.
//!
//! The player opens it at any place, or it opens by itself when the time of the day is over. The
//! ride waits behind it.

use benskin_sim::{night::Risk, story::Language};
use bevy::prelude::*;

use super::{Page, PageInput, Press, controls::OnControls, in_language, input::drive, page::Shows};
use crate::{
    bike::Controls,
    money_plate::number,
    settings::Spoken,
    theft::night::{EndsTheDay, Here, Morning, Offer},
    weather::DaysBefore,
};

mod button;
mod layout;

use layout::{build, color, show};

/// What the player does at the end of the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NightAsk {
    /// Asks what the night would be like here.
    Open,
    /// Goes on with the day.
    Back,
    /// Pays someone to look after the bike all night.
    Guard,
    /// Leaves the bike here. In the morning, it begins the day.
    Sleep,
}

/// What the keyboard and the gamepads ask. `asks` tells whether one of these was pressed.
pub(super) fn ask_of_buttons(asks: impl Fn(&[KeyCode], &[GamepadButton]) -> bool) -> Option<Press> {
    use GamepadButton::{East, South, West};
    use KeyCode::{Enter, Escape, KeyG};

    let table: [(&[KeyCode], &[GamepadButton], NightAsk); 3] = [
        (&[Enter], &[South], NightAsk::Sleep),
        (&[KeyG], &[West], NightAsk::Guard),
        (&[Escape], &[East], NightAsk::Back),
    ];
    let asked = table.into_iter().find(|(keys, buttons, _)| asks(keys, buttons));
    asked.map(|(.., ask)| Press::Night(ask))
}

/// What the page says now.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Tells {
    /// The page is closed, or the night passes.
    #[default]
    Nothing,
    /// What the place is like, and whether the day is over, so that nobody can go on.
    Evening(Offer, bool),
    /// The number of the new day, and whether the bike was gone.
    Morning(u32, bool),
}

/// The words of the page.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Title,
    Risk,
    Advice,
    Back,
    Guard,
    Sleep,
}

impl Says {
    /// Its words. A button without words does not show.
    fn words(self, tells: Tells, language: Language) -> String {
        let say = |french, english| in_language(language, french, english).to_string();
        match (tells, self) {
            (Tells::Evening(_, true), Self::Title) => {
                say("La journée est finie", "The day is over")
            }
            (Tells::Evening(..), Self::Title) => {
                say("Finir la journée ici\u{a0}?", "End the day here?")
            }
            (Tells::Evening(offer, _), Self::Risk) => match offer.risk {
                Risk::None => say(
                    "À la maison, la moto dort en sécurité.",
                    "At home, the bike sleeps safely.",
                ),
                Risk::Small => {
                    say("Risque de vol la nuit\u{a0}: faible", "Theft at night: low risk")
                }
                Risk::Real => say("Risque de vol la nuit\u{a0}: réel", "Theft at night: real risk"),
                Risk::High => {
                    say("Risque de vol la nuit\u{a0}: élevé", "Theft at night: high risk")
                }
            },
            (Tells::Evening(offer, _), Self::Advice) if offer.lacks_a_padlock => say(
                "Un cadenas réduit le risque. À la maison, il n’y en a pas.",
                "A padlock lowers the risk. At home, there is none.",
            ),
            (Tells::Evening(offer, _), Self::Advice) if offer.risk > Risk::None => {
                say("À la maison, il n’y a pas de risque.", "At home, there is no risk.")
            }
            (Tells::Evening(_, false), Self::Back) => say("Continuer", "Ride on"),
            (Tells::Evening(offer, _), Self::Guard) if offer.risk > Risk::None => {
                let price = number(offer.guard);
                match language {
                    Language::Fr => format!("Gardien\u{a0}: {price}"),
                    Language::En => format!("Guard: {price}"),
                }
            }
            (Tells::Evening(..), Self::Sleep) => say("Dormir ici", "Sleep here"),
            (Tells::Morning(day, _), Self::Title) => match language {
                Language::Fr => format!("Jour {day}"),
                Language::En => format!("Day {day}"),
            },
            (Tells::Morning(_, true), Self::Risk) => {
                say("On a volé la moto cette nuit\u{a0}!", "Someone stole the bike last night!")
            }
            (Tells::Morning(_, false), Self::Risk) => {
                say("La moto est toujours là.", "The bike is still there.")
            }
            (Tells::Morning(_, true), Self::Advice) => say(
                "Le propriétaire prête une vieille moto. La partie est enregistrée.",
                "The owner lends you an old bike. The game is saved.",
            ),
            (Tells::Morning(..), Self::Advice) => {
                say("La partie est enregistrée.", "The game is saved.")
            }
            (Tells::Morning(..), Self::Sleep) => say("Partir", "Go"),
            _ => String::new(),
        }
    }
}

/// Shows the end of the day. It needs `SettingsPagePlugin`, which reads the presses, and
/// `NightPlugin`.
pub struct NightPagePlugin;

impl Plugin for NightPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tells>()
            .add_systems(Startup, (build, button::build))
            .add_systems(PreUpdate, (answer, evening).chain().in_set(PageInput).after(drive))
            .add_systems(Update, (morning, write, color, show, button::offer).chain());
    }
}

/// The page takes the hands off the bike.
fn open(page: &mut Page, clock: &mut Time<Virtual>, controls: &mut Controls) {
    page.shows = Shows::Night;
    *controls = Controls::default();
    clock.pause();
}

fn answer(
    mut presses: MessageReader<OnControls>,
    here: Option<Here>,
    (mut tells, mut page): (ResMut<Tells>, ResMut<Page>),
    (mut clock, mut controls): (ResMut<Time<Virtual>>, ResMut<Controls>),
    mut ends: MessageWriter<EndsTheDay>,
) {
    for OnControls(press) in presses.read() {
        let Press::Night(ask) = *press else { continue };
        let guarded = match (*tells, ask) {
            (_, NightAsk::Open) => {
                let Some(here) = here.as_ref().filter(|here| here.can_stop()) else { continue };
                if !page.covers_the_ride() {
                    *tells = Tells::Evening(here.offer(), here.is_late());
                    open(&mut page, &mut clock, &mut controls);
                }
                continue;
            }
            (Tells::Evening(_, false), NightAsk::Back) | (Tells::Morning(..), _) => None,
            (Tells::Evening(offer, _), NightAsk::Guard)
                if offer.can_pay && offer.risk > Risk::None =>
            {
                Some(true)
            }
            (Tells::Evening(..), NightAsk::Sleep) => Some(false),
            _ => continue,
        };
        if let Some(guarded) = guarded {
            ends.write(EndsTheDay { guarded });
        }
        *tells = Tells::Nothing;
        page.close();
        // The finger on the button does not ride.
        page.held = true;
        clock.unpause();
    }
}

/// When the time is over, the day ends as soon as the driver is free.
fn evening(
    here: Option<Here>,
    ends: MessageReader<EndsTheDay>,
    (mut tells, mut page): (ResMut<Tells>, ResMut<Page>),
    (mut clock, mut controls): (ResMut<Time<Virtual>>, ResMut<Controls>),
) {
    let Some(here) = here.filter(|here| here.is_late() && here.is_free()) else { return };
    // The answer of a moment ago still waits for its night.
    if ends.is_empty() && *tells == Tells::Nothing && !page.covers_the_ride() {
        *tells = Tells::Evening(here.offer(), true);
        open(&mut page, &mut clock, &mut controls);
    }
}

fn morning(
    mut mornings: MessageReader<Morning>,
    days: Res<DaysBefore>,
    (mut tells, mut page): (ResMut<Tells>, ResMut<Page>),
    (mut clock, mut controls): (ResMut<Time<Virtual>>, ResMut<Controls>),
) {
    let Some(Morning { robbed }) = mornings.read().last() else { return };
    *tells = Tells::Morning(days.0.saturating_add(1), *robbed);
    open(&mut page, &mut clock, &mut controls);
}

fn write(spoken: Res<Spoken>, tells: Res<Tells>, mut texts: Query<(&Says, &mut Text)>) {
    if *tells == Tells::Nothing {
        return;
    }
    for (says, mut text) in &mut texts {
        let words = says.words(*tells, spoken.0);
        if text.0 != words {
            text.0 = words;
        }
    }
}

#[cfg(test)]
mod tests;
