//! What Papa Émile says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const PAPA_EMILE: Passenger = Passenger {
    name: "Papa Émile",
    habit: "Asks to slow down, then tells a story of the old days.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Je monte, mais doucement, mon fils.",
                    en: "I'm climbing on, but gently, my son.",
                    unsure: false,
                },
                Line {
                    fr: "De mon temps, les motos avaient des freins.",
                    en: "In my day, bikes had brakes.",
                    unsure: false,
                },
                Line {
                    fr: "Je m'assois, tu roules doucement, d'accord ?",
                    en: "I sit, you ride gently, agreed?",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Traffic,
            versions: [
                Line {
                    fr: "À mon époque, le bouchon était une ligne.",
                    en: "In my time, a jam was just a line.",
                    unsure: false,
                },
                Line {
                    fr: "Big Wata était plus petite, et plus lente.",
                    en: "Big Wata was smaller, and slower.",
                    unsure: false,
                },
                Line {
                    fr: "On arrivait tranquille, même en retard.",
                    en: "We got there easy, even when late.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Doucement ! J'ai des souvenirs fragiles.",
                    en: "Easy! My memories are fragile.",
                    unsure: false,
                },
                Line {
                    fr: "Ce trou m'a rappelé ma jeunesse.",
                    en: "That hole reminded me of my youth.",
                    unsure: false,
                },
                Line {
                    fr: "Ma colonne a déjà payé sa route.",
                    en: "My spine has already paid its fare.",
                    unsure: false,
                },
            ],
        },
    ],
};
