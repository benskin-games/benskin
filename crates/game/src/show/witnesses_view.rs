//! What the people around the bike want after a hit: a line that says it, and the button that pays them.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{
    fallen_poles::Hands,
    money_plate::number,
    notice::{NEXT, TOP, notice},
    pay_button::{ICON, PayButtons, pay_button},
    police::Checked,
    purse::Purse,
    runaway::Prices,
    settings::Spoken,
    settings_page::{Page, Press, in_language, riding},
    witnesses::Witnesses,
};

/// How long a line about a flight stays, in seconds.
const STAYS: f32 = 6.0;

/// What shows or hides the line.
#[derive(Component)]
struct Row;

/// The text of the line.
#[derive(Component)]
struct Line;

/// What the line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// They want this much.
    Asks(i64),
    /// The player rode away from them.
    Fled,
    /// The police took this much for it.
    Fined(i64),
}

impl Says {
    fn words(self, spoken: Language) -> String {
        match (self, spoken) {
            (Self::Asks(price), Language::Fr) => {
                format!("La foule demande {}\u{a0}FCFA", number(price))
            }
            (Self::Asks(price), Language::En) => {
                format!("The crowd wants {}\u{a0}FCFA", number(price))
            }
            (Self::Fled, _) => {
                let french = "Tu as fui\u{a0}: la police te cherche";
                in_language(spoken, french, "You fled: the police look for you").to_owned()
            }
            (Self::Fined(price), Language::Fr) => {
                format!("Amende pour ta fuite\u{a0}: {}\u{a0}FCFA", number(price))
            }
            (Self::Fined(price), Language::En) => {
                format!("Fined for riding away: {}\u{a0}FCFA", number(price))
            }
        }
    }
}

/// Shows the line and the button. It needs `SettingsPagePlugin`, which reads the presses.
pub struct WitnessesButtonPlugin;

impl Plugin for WitnessesButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Checked>().add_systems(Startup, build).add_systems(Update, (offer, tell));
    }
}

fn build(mut commands: Commands, assets: Res<AssetServer>) {
    let node = Node { width: px(ICON), height: px(ICON), ..default() };
    let icon = (node, ImageNode::new(assets.load("icons/money.png")));
    commands.spawn(pay_button(Press::PayWitnesses, "Pay the people around", icon, &assets));
    // Under the line about alcohol: one check can bring both.
    commands.spawn(notice("What people want", TOP + NEXT, Row, Line, &assets));
}

fn offer(
    (witnesses, purse, prices): (Res<Witnesses>, Res<Purse>, Res<Prices>),
    hands: Hands,
    mut buttons: PayButtons,
) {
    let is_offered = witnesses.offer(&hands, &purse, &prices);
    buttons.show(Press::PayWitnesses, is_offered, prices.0.hits.crowd);
}

/// What was last said about a flight, and for how much longer.
#[derive(Default)]
struct Told {
    was_wanted: Option<bool>,
    news: Option<(Says, f32)>,
}

fn tell(
    time: Res<Time>,
    (page, spoken): (Option<Res<Page>>, Res<Spoken>),
    (witnesses, prices): (Res<Witnesses>, Res<Prices>),
    mut checked: MessageReader<Checked>,
    mut told: Local<Told>,
    mut line: Single<&mut Text, With<Line>>,
    mut look: Single<&mut Visibility, With<Row>>,
) {
    told.news = told.news.map(|(says, left)| (says, left - time.delta_secs()));
    told.news = told.news.filter(|it| it.1 > 0.0);
    // At the start, the player knows it already.
    let is_wanted = witnesses.0.is_wanted();
    if told.was_wanted.replace(is_wanted) == Some(false) && is_wanted {
        told.news = Some((Says::Fled, STAYS));
    }
    if checked.read().any(|check| check.fled) {
        told.news = Some((Says::Fined(prices.0.hits.fled), STAYS));
    }
    let asks = witnesses.0.wait_for_money().then(|| Says::Asks(prices.0.hits.crowd));
    let says = asks.or(told.news.map(|it| it.0));
    let seen =
        if says.is_some() && riding(page) { Visibility::Inherited } else { Visibility::Hidden };
    look.set_if_neq(seen);
    let Some(words) = says.map(|says| says.words(spoken.0)) else { return };
    if line.0 != words {
        line.0 = words;
    }
}
