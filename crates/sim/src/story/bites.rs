//! What each passenger shouts when an animal bites the driver. A dog or a goat did it, so no line says
//! which one.

use super::{Joke, Line, Moment};

/// The angry joke of each passenger, by their name.
const BITES: [(&str, [Joke; 1]); 7] = [
    (
        "Mami Ngo",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "Même les bêtes de ta famille sont mal élevées !",
                    en: "Even your family's animals have no manners!",
                    unsure: false,
                },
                Line {
                    fr: "Je vais le dire à ton père, pour cette bête !",
                    en: "I'm telling your father about that beast!",
                    unsure: false,
                },
                Line {
                    fr: "Mon fils, on ne présente pas sa tante à ça !",
                    en: "My son, you don't introduce your auntie to that!",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Didier",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "Je n'ai pas signé pour la morsure, moi !",
                    en: "There was no biting clause in my contract!",
                    unsure: false,
                },
                Line {
                    fr: "Cette bête a de meilleurs arguments que toi !",
                    en: "That beast argues better than you ride!",
                    unsure: false,
                },
                Line {
                    fr: "Je conteste ! Ma jambe n'est pas un débat !",
                    en: "Objection! My leg is not up for debate!",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Mme Eboa",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "Mon panier n'est pas la cantine des bêtes !",
                    en: "My basket is not a canteen for animals!",
                    unsure: false,
                },
                Line {
                    fr: "Tu nourris les bêtes avec tes clients ou quoi ?",
                    en: "Do you feed your clients to the animals or what?",
                    unsure: false,
                },
                Line {
                    fr: "Elle a mordu ! Et c'est moi qui vais payer ?",
                    en: "It bit us! And I'm the one who pays?",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Papa Émile",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "De mon temps, les bêtes respectaient les vieux !",
                    en: "In my day, animals respected their elders!",
                    unsure: false,
                },
                Line {
                    fr: "Mon cœur est vieux, ne le fais pas courir !",
                    en: "My heart is old, don't make it run!",
                    unsure: false,
                },
                Line {
                    fr: "À pied, je fuyais plus vite que ta moto !",
                    en: "I used to run away faster than this on foot!",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Jojo",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "Mordre, c'est carton rouge ! Et toi, tu dors ?",
                    en: "Biting is a red card! And you, are you asleep?",
                    unsure: false,
                },
                Line {
                    fr: "L'arbitre n'a encore rien vu, ou quoi ?",
                    en: "The referee missed that one too, or what?",
                    unsure: false,
                },
                Line {
                    fr: "Même la bête marque contre nous ! Accélère !",
                    en: "Even that beast scores against us! Speed up!",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Sandra",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "J'ai une réunion, pas un rendez-vous chez le véto !",
                    en: "I have a meeting, not an appointment with the vet!",
                    unsure: false,
                },
                Line {
                    fr: "Mon tailleur n'est pas un goûter, hein !",
                    en: "My suit is not a snack, okay!",
                    unsure: false,
                },
                Line {
                    fr: "Comment j'explique ça à mon boss, moi ?",
                    en: "How do I explain this to my boss?",
                    unsure: false,
                },
            ],
        }],
    ),
    (
        "Rosine",
        [Joke {
            moment: Moment::Bitten,
            versions: [
                Line {
                    fr: "Pas la jambe ! Je dois encore marcher, moi !",
                    en: "Not the leg! I still have to walk in there!",
                    unsure: false,
                },
                Line {
                    fr: "Même les bêtes veulent voir le bébé avant l'heure !",
                    en: "Even the animals want to see the baby early!",
                    unsure: false,
                },
                Line {
                    fr: "Cours ! Je ne vais pas accoucher chez le véto !",
                    en: "Go! I am not having this baby at the vet's!",
                    unsure: false,
                },
            ],
        }],
    ),
];

/// What the passenger with this name shouts after a bite.
#[must_use]
pub fn jokes_of(name: &str) -> &'static [Joke] {
    BITES.iter().find(|(who, _)| *who == name).map_or(&[], |(_, jokes)| jokes)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::story::{
        Language, PASSENGERS, Passenger,
        strangers::{STRANGERS, Stranger},
        tests::{ENGLISH_MARKERS, FRENCH_MARKERS, marker_score},
    };

    fn lines() -> impl Iterator<Item = &'static Line> {
        BITES.iter().flat_map(|(_, jokes)| jokes).flat_map(|joke| &joke.versions)
    }

    #[test]
    fn each_passenger_is_angry_in_three_ways() {
        for passenger in &PASSENGERS {
            let [joke] = jokes_of(passenger.name) else { panic!("{} is silent", passenger.name) };
            assert_eq!(joke.moment, Moment::Bitten);
        }
        assert!(jokes_of("Nobody").is_empty());
    }

    #[test]
    fn each_line_is_new_and_quick_to_read() {
        let others: Vec<_> = PASSENGERS
            .iter()
            .flat_map(Passenger::lines)
            .chain(STRANGERS.iter().flat_map(Stranger::lines))
            .collect();
        for language in Language::ALL {
            let mut seen: HashSet<_> =
                others.iter().map(|line| line.in_language(language)).collect();
            for line in lines() {
                let text = line.in_language(language);
                assert!(seen.insert(text), "duplicate line: {text}");
                assert!(text.chars().count() <= 60, "{text}");
                assert!((2.0..=5.5).contains(&line.reading_time(language)), "{text}");
            }
        }
    }

    #[test]
    fn no_line_has_its_two_languages_swapped() {
        for line in lines() {
            let score = |french, english| {
                marker_score(french, FRENCH_MARKERS) + marker_score(english, ENGLISH_MARKERS)
            };
            assert!(score(line.fr, line.en) > score(line.en, line.fr), "{}", line.fr);
        }
    }
}
