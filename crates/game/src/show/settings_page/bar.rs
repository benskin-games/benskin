//! What the player reads and presses at a bar: the drinks, the glass, and what alcohol does to the
//! driver. The visit is in `play/bar.rs`, and what it looks like in `show/bar_view.rs`.
//!
//! The street goes on behind it.

use benskin_sim::{
    drink::{Drink, Drunk, Refusal, Sip},
    story::Language,
    wallet::Pays,
};
use bevy::prelude::*;

use super::{Page, PageInput, Press, controls::OnControls, in_language, input::drive, page::Shows};
use crate::{
    bar::{AtTheBar, BarAsk, BarNews, Bars, Stage},
    bar_view::{Film, film},
    bike::{Bike, Controls},
    bindings::{Action, Bindings},
    busy::Busy,
    drunk::HowDrunk,
    money_plate::number,
    on_foot::{self, OnFoot, Steps},
    police::Checked,
    purse::Purse,
    runaway::Prices,
    settings::Spoken,
    settings_page::riding,
};

mod layout;
mod warning;

/// How long the news of the counter stays, in seconds.
const TOLD_FOR: f32 = 4.0;

/// What the keyboard and the gamepads ask. `asks` tells whether one of these was pressed.
pub(super) fn ask_of_buttons(asks: impl Fn(&[KeyCode], &[GamepadButton]) -> bool) -> Option<Press> {
    use GamepadButton::{DPadLeft, DPadRight, DPadUp, East, South};
    use KeyCode::{Digit1, Digit2, Digit3, Enter, Escape, Numpad1, Numpad2, Numpad3, Space};

    let table: [(&[KeyCode], &[GamepadButton], BarAsk); 5] = [
        (&[Digit1, Numpad1], &[DPadLeft], BarAsk::Order(Drink::Beer)),
        (&[Digit2, Numpad2], &[DPadUp], BarAsk::Order(Drink::Spirit)),
        (&[Digit3, Numpad3], &[DPadRight], BarAsk::Order(Drink::Juice)),
        // On the way in, `answer` makes this go on.
        (&[Space, Enter], &[South], BarAsk::Lift),
        (&[Escape], &[East], BarAsk::Leave),
    ];
    let asked = table.into_iter().find(|(keys, buttons, _)| asks(keys, buttons));
    asked.map(|(.., ask)| Press::Bar(ask))
}

/// What the page shows now.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
enum Tells {
    #[default]
    Nothing,
    /// He walks: a press goes on to the end.
    Walks,
    /// The drinks to choose from, with the money that he has.
    Drinks(i64),
    /// The glass that sways, and whether his hand is busy with it.
    Glass(Drink, bool),
}

/// The last news of the counter, and how long it still shows, in seconds.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
struct Told(Option<(BarNews, f32)>);

/// The words of the page.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// The name of a drink.
    Name(Drink),
    /// What it is.
    Kind(Drink),
    Price(Drink),
    /// The keyboard and the gamepad need no place for it.
    Leave,
    Hint,
    News,
    /// How drunk he is, and what that does.
    State,
}

/// The names on the bottles are invented: no real brand is in the game.
fn name(drink: Drink) -> (&'static str, &'static str) {
    match drink {
        Drink::Beer => ("Dos-d’âne", "Dos-d’âne"),
        Drink::Spirit => ("Sans-Phare", "Sans-Phare"),
        Drink::Juice => ("Gingembre", "Ginger"),
    }
}

fn kind(drink: Drink) -> (&'static str, &'static str) {
    match drink {
        Drink::Beer => ("Grande bière", "Large beer"),
        Drink::Spirit => ("Alcool fort", "Strong alcohol"),
        Drink::Juice => ("Jus, sans alcool", "Juice, no alcohol"),
    }
}

/// What alcohol does to him now.
fn state(drunk: Drunk) -> (&'static str, &'static str) {
    match drunk.beers() {
        beers if beers <= 0.0 => ("Sobre", "Sober"),
        _ if !drunk.smells() => (
            "Presque sobre\u{a0}: la moto répond un peu tard",
            "Almost sober: the bike answers a little late",
        ),
        beers if beers < 2.0 => (
            "Un peu ivre\u{a0}: la moto répond tard, la police le sent",
            "A little drunk: the bike answers late, the police smell it",
        ),
        beers if beers < 4.0 => (
            "Ivre\u{a0}: la moto répond très tard, la police l’arrête plus souvent",
            "Drunk: the bike answers very late, the police stop him more often",
        ),
        _ => (
            "Très ivre\u{a0}: rouler maintenant peut le tuer",
            "Very drunk: riding now can kill him",
        ),
    }
}

impl Says {
    /// Its words. A card without words does not show.
    fn words(
        self,
        language: Language,
        tells: Tells,
        told: Told,
        drunk: Drunk,
        prices: &Prices,
    ) -> String {
        let say = |(french, english)| in_language(language, french, english).to_string();
        let news = told.0.map(|(news, _)| news);
        match (self, tells) {
            (_, Tells::Nothing) => String::new(),
            (Self::Hint, Tells::Walks) => say(("Passer", "Skip")),
            (_, Tells::Walks) => String::new(),
            (Self::Name(drink), Tells::Drinks(_)) => say(name(drink)),
            (Self::Kind(drink), Tells::Drinks(_)) => say(kind(drink)),
            (Self::Price(drink), Tells::Drinks(_)) => {
                format!("{}\u{a0}FCFA", number(drink.price(&prices.0.bar)))
            }
            (Self::Hint, Tells::Glass(_, false)) => say((
                "Lève le verre quand il est devant la bouche",
                "Lift the glass when it is in front of the mouth",
            )),
            (Self::News, _) => match news {
                Some(BarNews::Refused(Refusal::TooDrunk)) => {
                    say(("Elle ne te sert plus d’alcool", "She serves you no more alcohol"))
                }
                Some(BarNews::Refused(Refusal::NotEnoughMoney)) => {
                    say(("Pas assez d’argent", "Not enough money"))
                }
                Some(BarNews::Lifted(Sip::Spills)) => {
                    say(("Renversé, et payé quand même", "Spilt, and paid all the same"))
                }
                _ => String::new(),
            },
            (Self::State, _) => say(state(drunk)),
            (Self::Leave, _) => say(("Sortir", "Leave")),
            _ => String::new(),
        }
    }
}

/// Shows the visits. It needs `SettingsPagePlugin`, which reads the presses, and `BarViewPlugin`.
pub struct BarPagePlugin;

impl Plugin for BarPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tells>()
            .init_resource::<Told>()
            .add_message::<Checked>()
            .add_systems(Startup, (layout::build, warning::build))
            .add_systems(
                PreUpdate,
                (answer, go_in, open_and_close).chain().in_set(PageInput).after(drive),
            )
            .add_systems(
                Update,
                (look, write, layout::show, layout::sway, layout::offer, warning::warn).chain(),
            );
    }
}

/// Passes on what the player asks, at the moment when it makes sense.
fn answer(
    mut presses: MessageReader<OnControls>,
    visit: Option<Single<&AtTheBar>>,
    mut asks: MessageWriter<BarAsk>,
) {
    for OnControls(press) in presses.read() {
        let Press::Bar(ask) = *press else { continue };
        let walks = visit.as_ref().is_some_and(|visit| !visit.is_inside());
        asks.write(if walks { BarAsk::Skip } else { ask });
    }
}

type Free = (With<OnFoot>, Without<Busy>, Without<AtTheBar>);

/// The key that gets him off the bike and back on also opens the door, away from the bike.
fn go_in(
    (keys, pads, bindings): (Res<ButtonInput<KeyCode>>, Query<&Gamepad>, Res<Bindings>),
    page: Option<Res<Page>>,
    bars: Bars,
    walker: Option<Single<&Transform, Free>>,
    bike: Single<&Transform, (With<Bike>, Without<OnFoot>)>,
    mut asks: MessageWriter<BarAsk>,
) {
    let Some(walker) = walker.filter(|_| riding(page)) else { return };
    let wants = bindings.asks(Action::ChangeSeat, &keys, &pads);
    if wants && !on_foot::is_beside(&bike, &walker) && bars.beside(&walker).is_some() {
        asks.write(BarAsk::Enter);
    }
}

/// The page is there as long as the visit.
fn open_and_close(
    visits: Query<(), With<AtTheBar>>,
    mut page: ResMut<Page>,
    (mut controls, mut steps): (ResMut<Controls>, ResMut<Steps>),
) {
    let visits = !visits.is_empty();
    if visits && !page.covers_the_ride() {
        page.shows = Shows::Bar;
        (*controls, *steps) = default();
    } else if !visits && page.shows_bar() {
        page.close();
    }
}

/// Finds out what the page shows.
fn look(
    time: Res<Time>,
    (visit, filmed): (Option<Single<&AtTheBar>>, Res<Film>),
    purse: Res<Purse>,
    mut news: MessageReader<BarNews>,
    (mut tells, mut told): (ResMut<Tells>, ResMut<Told>),
) {
    told.0 = told.0.map(|(news, left)| (news, left - time.delta_secs())).filter(|it| it.1 > 0.0);
    if let Some(news) = news.read().last() {
        told.0 = Some((*news, TOLD_FOR));
    }
    let now = match visit.as_deref() {
        None => Tells::Nothing,
        Some(visit) => match (&visit.stage, visit.glass) {
            (Stage::Enters(_) | Stage::Leaves, _) => Tells::Walks,
            (Stage::Inside, Some(glass)) => Tells::Glass(glass.drink(), visit.lifts.is_some()),
            // The camera is still on its way.
            (Stage::Inside, None) if !film::has_arrived(filmed.since) => Tells::Nothing,
            (Stage::Inside, None) => Tells::Drinks(purse.wallet().holds(Pays::Both)),
        },
    };
    tells.set_if_neq(now);
}

fn write(
    spoken: Res<Spoken>,
    (tells, told, drunk): (Res<Tells>, Res<Told>, Res<HowDrunk>),
    prices: Res<Prices>,
    mut texts: Query<(&Says, &mut Text)>,
) {
    for (says, mut text) in &mut texts {
        let words = says.words(spoken.0, *tells, *told, drunk.0, &prices);
        if text.0 != words {
            text.0 = words;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing that the player reads may make alcohol look good.
    #[test]
    fn whoever_drank_reads_what_it_costs_him() {
        for beers in [0.6, 1.5, 3.0, 5.0] {
            let (french, english) = state(Drunk::after(beers));
            assert!(french.contains("moto") || french.contains("rouler"), "{french}");
            assert!(english.contains("late") || english.contains("kill"), "{english}");
        }
    }

    #[test]
    fn the_same_key_drinks_and_the_way_out_has_its_own() {
        let press = |key| ask_of_buttons(move |keys: &[KeyCode], _: &[_]| keys.contains(&key));
        assert_eq!(press(KeyCode::Space), Some(Press::Bar(BarAsk::Lift)));
        assert_eq!(press(KeyCode::Escape), Some(Press::Bar(BarAsk::Leave)));
        assert_eq!(press(KeyCode::KeyW), None);
    }
}
