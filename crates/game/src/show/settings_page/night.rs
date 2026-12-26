//! The end of the day: where the bike sleeps, what may happen to it, and how the night went.
//!
//! The player opens it at any place, or it opens by itself once when the working hours are over. The
//! ride waits behind it. Nobody has to sleep: the player may ride on through the night.

use benskin_sim::{
    night::{Bed, Bill, Risk},
    story::Language,
    wallet::Pays,
};
use bevy::prelude::*;

use super::{Page, PageInput, Press, controls::OnControls, in_language, input::drive, page::Shows};
use crate::{
    bike::Controls,
    counter::{self, Goods, Order, Served},
    games::OpenGame,
    money_plate::number,
    purse::{Evening, Purse},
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
    /// Pays for the safe place that is for sale here: a room, or a guard.
    Pay,
    /// Pays for the broken parts, with the money they have.
    Repair,
    /// Leaves the bike here. In the morning, it begins the day.
    Sleep,
}

/// What the keyboard and the gamepads ask. `asks` tells whether one of these was pressed.
pub(super) fn ask_of_buttons(asks: impl Fn(&[KeyCode], &[GamepadButton]) -> bool) -> Option<Press> {
    use GamepadButton::{East, North, South, West};
    use KeyCode::{Enter, Escape, KeyG, KeyR};

    let table: [(&[KeyCode], &[GamepadButton], NightAsk); 4] = [
        (&[Enter], &[South], NightAsk::Sleep),
        (&[KeyR], &[North], NightAsk::Repair),
        (&[KeyG], &[West], NightAsk::Pay),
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
    /// What the place is like, and whether the working hours are over.
    Evening(Offer, bool),
    /// The number of the new day, how the night went, and the money that is left, in FCFA. A debt
    /// is negative.
    Morning(u32, Morning, i64),
}

/// What the player paid for repairs on this page since the last night, in FCFA. They may ride on
/// and come back to it.
#[derive(Resource, Debug, Default)]
struct Repaired(i64);

/// The day whose evening has opened the page by itself already.
#[derive(Resource, Debug, Default)]
struct Asked(Option<DaysBefore>);

/// The words of the page.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Title,
    Risk,
    Advice,
    Rest,
    Bill,
    Back,
    Repair,
    Pay,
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
            (Tells::Evening(offer, _), Self::Rest) => rest(offer, language),
            (Tells::Evening(Offer { repair: Some(_), .. }, _), Self::Bill) => say(
                "La moto reste cassée tant que vous ne payez pas la réparation.",
                "The bike stays broken until you pay for the repair.",
            ),
            (Tells::Evening(Offer { repair: Some(repair), .. }, _), Self::Repair) => {
                let price = number(repair.price);
                match language {
                    Language::Fr => format!("Réparer\u{a0}: {price}"),
                    Language::En => format!("Repair: {price}"),
                }
            }
            (Tells::Evening(_, false), Self::Back) => say("Continuer", "Ride on"),
            (Tells::Evening(_, true), Self::Back) => say("Travailler la nuit", "Work all night"),
            (Tells::Evening(Offer { sells: Some(bed), price, .. }, _), Self::Pay) => {
                let what =
                    if bed == Bed::Room { say("Chambre", "Room") } else { say("Gardien", "Guard") };
                let price = number(price);
                let colon = in_language(language, "\u{a0}: ", ": ");
                format!("{what}{colon}{price}")
            }
            (Tells::Evening(offer, _), Self::Sleep) if offer.risk > Risk::None => {
                say("Dormir dehors", "Sleep outside")
            }
            (Tells::Evening(..), Self::Sleep) => say("Dormir ici", "Sleep here"),
            (Tells::Morning(day, ..), Self::Title) => match language {
                Language::Fr => format!("Jour {day}"),
                Language::En => format!("Day {day}"),
            },
            (Tells::Morning(_, Morning { robbed: true, .. }, _), Self::Risk) => {
                say("On a volé la moto cette nuit\u{a0}!", "Someone stole the bike last night!")
            }
            (Tells::Morning(..), Self::Risk) => {
                say("La moto est toujours là.", "The bike is still there.")
            }
            (Tells::Morning(_, Morning { robbed: true, .. }, _), Self::Advice) => say(
                "Le propriétaire prête une vieille moto. La partie est enregistrée.",
                "The owner lends you an old bike. The game is saved.",
            ),
            (Tells::Morning(..), Self::Advice) => {
                say("La partie est enregistrée.", "The game is saved.")
            }
            (Tells::Morning(_, Morning { bill, .. }, left), Self::Bill) => {
                words_of(bill, left, language)
            }
            (Tells::Morning(..), Self::Sleep) => say("Partir", "Go"),
            _ => String::new(),
        }
    }
}

/// So few hours are no whole night, wherever he sleeps.
const SHORT_NIGHT: u8 = 6;

/// How well the driver sleeps here.
fn rest(offer: Offer, language: Language) -> String {
    let say = |french, english| in_language(language, french, english).to_string();
    if offer.hours < SHORT_NIGHT {
        let hours = offer.hours.max(1);
        return match language {
            Language::Fr => {
                format!("La nuit est presque finie\u{a0}: il reste {hours} h de sommeil.")
            }
            Language::En => format!("The night is nearly over: {hours} h of sleep are left."),
        };
    }
    match offer.sells {
        None => say(
            "Vous dormez bien\u{a0}: demain, votre concentration sera pleine.",
            "You sleep well: tomorrow your focus is full.",
        ),
        Some(Bed::Room) => say(
            "La chambre remplit votre concentration. Dehors, vous dormez mal.",
            "The room refills your focus. Outside you sleep badly.",
        ),
        Some(_) => say(
            "Dehors, vous dormez mal\u{a0}: votre concentration ne sera pas pleine.",
            "Outside you sleep badly: your focus will not be full.",
        ),
    }
}

/// Every cost of the night, their sum, and what is left.
fn words_of(bill: Bill, left: i64, language: Language) -> String {
    let costs = [
        ("Propriétaire", "Owner", bill.owner),
        ("Gardien", "Guard", bill.guard),
        ("Chambre", "Room", bill.room),
        ("Réparations", "Repairs", bill.repairs),
        ("Moto prêtée", "Lent bike", bill.lent_bike),
    ];
    let costs =
        costs.into_iter().filter(|(.., price)| *price > 0).map(|(french, english, price)| {
            format!("{}\u{a0}{}", in_language(language, french, english), number(price))
        });
    let costs = costs.collect::<Vec<_>>().join(" + ");
    let has = match (left < 0, language) {
        (true, Language::Fr) => "Vous devez",
        (true, Language::En) => "You owe",
        (false, Language::Fr) => "Il vous reste",
        (false, Language::En) => "You have",
    };
    let (total, left) = (number(bill.total()), number(left.abs()));
    format!("{costs} = {total}\u{a0}FCFA\n{has}\u{a0}{left}\u{a0}FCFA")
}

/// Shows the end of the day. It needs `SettingsPagePlugin`, which reads the presses, and
/// `NightPlugin`.
pub struct NightPagePlugin;

impl Plugin for NightPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tells>()
            .init_resource::<Repaired>()
            .init_resource::<Asked>()
            .add_message::<Evening>()
            .add_systems(Startup, (build, button::build))
            .add_systems(OpenGame, forget)
            .add_systems(PreUpdate, (answer, evening).chain().in_set(PageInput).after(drive))
            .add_systems(
                Update,
                (
                    work_on,
                    look_again.after(counter::serve),
                    morning,
                    write,
                    color,
                    show,
                    button::offer,
                )
                    .chain(),
            );
    }
}

/// Another game has another evening.
fn forget(mut repaired: ResMut<Repaired>, mut asked: ResMut<Asked>) {
    repaired.0 = 0;
    asked.0 = None;
}

/// Who works all night sees no bill in the morning. The next one is about the next day.
fn work_on(mut evenings: MessageReader<Evening>, mut repaired: ResMut<Repaired>) {
    if evenings.read().any(|evening| !evening.slept) {
        repaired.0 = 0;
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
    (mut ends, mut orders): (MessageWriter<EndsTheDay>, MessageWriter<Order>),
    repaired: Res<Repaired>,
) {
    let mut repairs = false;
    for OnControls(press) in presses.read() {
        let Press::Night(ask) = *press else { continue };
        // The night comes before the counter in a frame, and would take the money for the repair.
        if repairs {
            continue;
        }
        let pays = match (*tells, ask) {
            (_, NightAsk::Open) => {
                let Some(here) = here.as_ref().filter(|here| here.can_stop()) else { continue };
                if !page.covers_the_ride() {
                    *tells = Tells::Evening(here.offer(), here.is_late());
                    open(&mut page, &mut clock, &mut controls);
                }
                continue;
            }
            (Tells::Evening(offer, _), NightAsk::Repair) => {
                if offer.repair.is_some_and(|repair| repair.can_pay) {
                    orders.write(Order { goods: Goods::Repair, pays: Pays::Both });
                    repairs = true;
                }
                continue;
            }
            (Tells::Evening(..), NightAsk::Back) | (Tells::Morning(..), _) => None,
            (Tells::Evening(offer, _), NightAsk::Pay) if offer.can_pay && offer.sells.is_some() => {
                Some(true)
            }
            (Tells::Evening(..), NightAsk::Sleep) => Some(false),
            _ => continue,
        };
        if let Some(pays) = pays {
            ends.write(EndsTheDay { pays, repaired: repaired.0 });
        }
        *tells = Tells::Nothing;
        page.close();
        // The finger on the button does not ride.
        page.held = true;
        clock.unpause();
    }
}

/// When the working hours are over, the page opens once, as soon as the driver is free. He may ride on.
fn evening(
    here: Option<Here>,
    ends: MessageReader<EndsTheDay>,
    (days, mut asked): (Res<DaysBefore>, ResMut<Asked>),
    (mut tells, mut page): (ResMut<Tells>, ResMut<Page>),
    (mut clock, mut controls): (ResMut<Time<Virtual>>, ResMut<Controls>),
) {
    let Some(here) = here.filter(|here| here.is_late() && here.is_free()) else { return };
    // The answer of a moment ago still waits for its night.
    if asked.0 != Some(*days)
        && ends.is_empty()
        && *tells == Tells::Nothing
        && !page.covers_the_ride()
    {
        asked.0 = Some(*days);
        *tells = Tells::Evening(here.offer(), true);
        open(&mut page, &mut clock, &mut controls);
    }
}

/// A repair changes the bike and the money while the page is open.
fn look_again(
    here: Option<Here>,
    mut served: MessageReader<Served>,
    (mut tells, mut repaired): (ResMut<Tells>, ResMut<Repaired>),
) {
    let paid: i64 = served.read().filter(|it| it.goods == Goods::Repair).map(|it| it.paid).sum();
    // A repair at the shop is not a cost of the evening.
    let Tells::Evening(_, is_late) = *tells else { return };
    repaired.0 += paid;
    if let Some(here) = here {
        tells.set_if_neq(Tells::Evening(here.offer(), is_late));
    }
}

fn morning(
    mut mornings: MessageReader<Morning>,
    (days, purse): (Res<DaysBefore>, Res<Purse>),
    (mut tells, mut page, mut repaired): (ResMut<Tells>, ResMut<Page>, ResMut<Repaired>),
    (mut clock, mut controls): (ResMut<Time<Virtual>>, ResMut<Controls>),
) {
    let Some(night) = mornings.read().last() else { return };
    *tells = Tells::Morning(days.0.saturating_add(1), *night, purse.wallet().total());
    repaired.0 = 0;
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
