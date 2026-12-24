//! What Didier says.

use super::{Joke, Line, Moment, Passenger};

pub(super) const DIDIER: Passenger = Passenger {
    name: "Didier",
    habit: "Turns every ride into an argument.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Le prix, c'est négociable ou c'est une loi ?",
                    en: "Is the price negotiable or is it a law?",
                    unsure: false,
                },
                Line {
                    fr: "Avant de monter, définissons le contrat.",
                    en: "Before I board, let's define the contract.",
                    unsure: false,
                },
                Line {
                    fr: "J'accepte, mais sous réserve de débat.",
                    en: "I accept, subject to further debate.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Traffic,
            versions: [
                Line {
                    fr: "Le bouchon est une construction sociale.",
                    en: "The traffic jam is a social construct.",
                    unsure: false,
                },
                Line {
                    fr: "On avance moins vite que ma pensée, quoi !",
                    en: "We move slower than my thoughts, honestly!",
                    unsure: false,
                },
                Line {
                    fr: "La philosophie explique les klaxons.",
                    en: "Philosophy explains the honking.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Rain,
            versions: [
                Line {
                    fr: "La pluie ne tombe pas, elle négocie.",
                    en: "Rain doesn't fall, it negotiates.",
                    unsure: false,
                },
                Line {
                    fr: "Socrate n'aurait jamais conduit ici.",
                    en: "Socrates would never drive here.",
                    unsure: false,
                },
                Line {
                    fr: "Chaque flaque est un miroir de la société.",
                    en: "Every puddle mirrors society.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Paying,
            versions: [
                Line {
                    fr: "Je paie en monnaie, pas en idées.",
                    en: "I pay in coins, not in ideas.",
                    unsure: false,
                },
                Line {
                    fr: "Garde la monnaie pour la recherche.",
                    en: "Keep the change for research.",
                    unsure: false,
                },
                Line {
                    fr: "Reçu ou pas, le débat reste ouvert, hein !",
                    en: "Receipt or not, the debate stays open, I say!",
                    unsure: false,
                },
            ],
        },
    ],
};
