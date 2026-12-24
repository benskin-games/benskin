//! What Jojo says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const JOJO: Passenger = Passenger {
    name: "Jojo",
    habit: "Blames the referee for everything.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Dépêche-toi, le match commence à 15h !",
                    en: "Hurry up, the match starts at 3!",
                    unsure: false,
                },
                Line {
                    fr: "Vas-y, ce match-là on va gagner !",
                    en: "Come on, this match is ours!",
                    unsure: false,
                },
                Line {
                    fr: "Je monte, mais l'arbitre est déjà fautif.",
                    en: "I'm boarding, but the referee is already at fault.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Traffic,
            versions: [
                Line {
                    fr: "Ce bouchon-là, c'est un carton rouge !",
                    en: "That jam there? Straight red card!",
                    unsure: false,
                },
                Line {
                    fr: "L'arbitre a sifflé l'heure de pointe.",
                    en: "The referee whistled rush hour.",
                    unsure: false,
                },
                Line {
                    fr: "On waka comme notre équipe : par chance, quoi !",
                    en: "We move like our team: by luck, what else!",
                    unsure: true,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Faute ! Ce trou-là a fait faute !",
                    en: "Foul! That hole there fouled us!",
                    unsure: false,
                },
                Line {
                    fr: "VAR ! Look ce caillou-là, non ?",
                    en: "VAR! Look at that stone, ref!",
                    unsure: false,
                },
                Line {
                    fr: "Même la route joue contre nous, hein !",
                    en: "Even the road plays against us, I swear!",
                    unsure: false,
                },
            ],
        },
    ],
};
