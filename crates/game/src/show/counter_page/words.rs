//! The words of the counter, in French and English.

use benskin_sim::{bike_kind::BikeKind, parts::Part, shop::Item, story::Language, wallet::Pays};
use bevy::prelude::*;

use super::till::{Account, Chosen};
use crate::{counter::Goods, money_plate::number, settings_page::in_language};

/// The words of the counter.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Says {
    Title,
    Money,
    Name(Goods),
    Price(Goods),
    Effect(Item),
    Pay(Pays),
    Holds(Pays),
    Leave,
}

/// What it costs to swap two bikes.
const FREE: (&str, &str) = ("Gratuit", "Free");

fn fcfa(amount: i64) -> String {
    format!("{}\u{a0}FCFA", number(amount))
}

fn part_name(part: Part, language: Language) -> &'static str {
    let (french, english) = match part {
        Part::Headlamp => ("phare", "headlamp"),
        Part::Wheel => ("roue", "wheel"),
        Part::Mudguard => ("garde-boue", "mudguard"),
        Part::Seat => ("selle", "seat"),
        Part::Mirror => ("rétroviseur", "mirror"),
        Part::Engine => ("moteur", "engine"),
        Part::Chain => ("chaîne", "chain"),
        Part::Brakes => ("freins", "brakes"),
        Part::Shocks => ("amortisseurs", "springs"),
        Part::TailLamp => ("feu arrière", "tail lamp"),
    };
    in_language(language, french, english)
}

impl Says {
    pub(super) fn words(self, language: Language, chosen: Chosen, account: &Account) -> String {
        let (french, english) = match self {
            Self::Title => ("Comptoir du garage", "Repair shop counter"),
            Self::Money => return fcfa(account.purse.wallet().total()),
            Self::Name(Goods::Repair) => {
                let parts: Vec<_> =
                    account.bike().broken.parts().map(|part| part_name(part, language)).collect();
                let repair = in_language(language, "Réparer\u{a0}: ", "Repair: ");
                return repair.to_owned() + &parts.join(", ");
            }
            Self::Name(Goods::OwnBike) => {
                ("Ramener votre moto de la casse", "Your own bike, from the scrapyard")
            }
            Self::Name(Goods::Object(item)) => match item {
                Item::Umbrella => ("Parapluie", "Umbrella"),
                Item::Padlock => ("Cadenas", "Padlock"),
                Item::Finish => ("Finition de luxe", "Luxury finish"),
                Item::TrailBike => ("Moto tout-terrain", "Trail bike"),
                Item::Scooter => ("Scooter", "Scooter"),
                Item::Giant => ("Moto géante", "Giant bike"),
                Item::Keke => ("Kéké", "Tricycle"),
                Item::Cargo => ("Tricycle de charge", "Cargo tricycle"),
            },
            Self::Price(goods) if account.is_done(goods) => ("Déjà acheté", "Already bought"),
            Self::Price(goods) if account.swaps_to(goods).is_some() => FREE,
            Self::Price(goods) => return fcfa(account.price(goods)),
            Self::Effect(Item::Umbrella) => {
                ("Abrite le client. Moins stable à vitesse.", "Shelters clients. Less stable fast.")
            }
            Self::Effect(Item::Padlock) => (
                "Retient les voleurs quand la moto est garée.",
                "Holds up thieves while the bike is parked.",
            ),
            Self::Effect(Item::Finish) => {
                ("Selle rouge et petites lampes.", "A red seat and small lights.")
            }
            Self::Effect(Item::TrailBike) => (
                "Forte hors de la route, moins rapide dessus.",
                "Strong off the road, slower on it.",
            ),
            Self::Effect(Item::Scooter) => {
                ("Vif en ville, faible dans les trous.", "Quick in town, weak on holes.")
            }
            Self::Effect(Item::Giant) => {
                ("Six clients à la fois. Lente et lourde.", "Six clients at once. Slow and heavy.")
            }
            Self::Effect(Item::Keke) => {
                ("Trois clients au sec. Lent et large.", "Three dry clients. Slow and wide.")
            }
            Self::Effect(Item::Cargo) => {
                ("Porte sacs et frigos. Très lent.", "Takes sacks and fridges. Very slow.")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Cargo) => {
                ("Prendre le tricycle", "Take the cargo tricycle")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Keke) => {
                ("Prendre le kéké", "Take the tricycle")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Giant) => {
                ("Prendre la géante", "Take the giant bike")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Scooter) => {
                ("Prendre le scooter", "Take the scooter")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Trail) => {
                ("Prendre la tout-terrain", "Take the trail bike")
            }
            Self::Pay(_) if account.swaps_to(chosen.goods) == Some(BikeKind::Taxi) => {
                ("Prendre le taxi", "Take the taxi")
            }
            Self::Pay(Pays::Phone) => ("Payer par téléphone", "Pay by phone"),
            Self::Pay(_) => ("Payer en espèces", "Pay in cash"),
            Self::Holds(pays) if account.lacks_seats(chosen.goods, pays) => {
                ("Trop de clients à bord", "Too many clients on board")
            }
            Self::Holds(_) if account.swaps_to(chosen.goods).is_some() => FREE,
            Self::Holds(pays) => {
                // Not enough for every broken part: the player reads what they would pay.
                let now = account.price_now(chosen.goods, pays);
                if let Some(now) = now.filter(|&now| now < account.price(chosen.goods)) {
                    let repairs = in_language(language, "Répare pour ", "Repairs for ");
                    return repairs.to_owned() + &fcfa(now);
                }
                let wallet = account.purse.wallet();
                let (held, french, english) = match pays {
                    Pays::Phone => (wallet.mobile, " au téléphone", " on the phone"),
                    _ => (wallet.cash, " en poche", " in pocket"),
                };
                return fcfa(held) + in_language(language, french, english);
            }
            Self::Leave => ("Partir", "Leave"),
        };
        in_language(language, french, english).into()
    }
}
