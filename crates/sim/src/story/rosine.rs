//! What Rosine says, on the way to the hospital. She is no everyday passenger, so she is not one of the
//! six in [`super::PASSENGERS`].

use super::{Joke, Line, Moment, Passenger};

/// She is about to have a baby.
pub const ROSINE: Passenger = Passenger {
    name: "Rosine",
    habit: "Speaks for two.",
    jokes: &[
        Joke {
            moment: Moment::Boarding,
            versions: [
                Line {
                    fr: "Aux urgences ! Le bébé n'attend pas son tour, lui.",
                    en: "Emergency entrance! This baby is not going to queue.",
                    unsure: false,
                },
                Line {
                    fr: "Vite, mais doucement. Oui, les deux à la fois !",
                    en: "Fast, but gently. Yes, both of them at once!",
                    unsure: false,
                },
                Line {
                    fr: "À l'hôpital ! Mon mari cherche encore ses clés.",
                    en: "To the hospital! My husband is still looking for his keys.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Bump,
            versions: [
                Line {
                    fr: "Encore un trou et il naît ici, sur ta moto !",
                    en: "One more hole and he is born here, on your bike!",
                    unsure: false,
                },
                Line {
                    fr: "Doucement ! On est deux derrière, hein !",
                    en: "Easy! There are two of us back here!",
                    unsure: false,
                },
                Line {
                    fr: "Si c'est un garçon, je l'appelle Nid-de-Poule.",
                    en: "If it's a boy, I'm calling him Pothole.",
                    unsure: false,
                },
            ],
        },
        Joke {
            moment: Moment::Paying,
            versions: [
                Line {
                    fr: "Je paie pour un, même si on est deux.",
                    en: "I pay for one, even if there are two of us.",
                    unsure: false,
                },
                Line {
                    fr: "Merci ! Le bébé se souviendra de toi.",
                    en: "Thank you! The baby will remember you.",
                    unsure: false,
                },
                Line {
                    fr: "Toi, tu peux respirer. Moi, je commence.",
                    en: "You can breathe now. I am only getting started.",
                    unsure: false,
                },
            ],
        },
    ],
};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::story::{
        Language, PASSENGERS,
        strangers::{STRANGERS, Stranger},
        tests::{ENGLISH_MARKERS, FRENCH_MARKERS, marker_score},
    };

    #[test]
    fn her_lines_are_new_quick_to_read_and_in_the_right_language() {
        let passengers = PASSENGERS.iter().flat_map(Passenger::lines);
        let others: Vec<_> = passengers.chain(STRANGERS.iter().flat_map(Stranger::lines)).collect();
        for language in Language::ALL {
            let mut seen: HashSet<_> = others.iter().map(|it| it.in_language(language)).collect();
            for line in ROSINE.lines() {
                let text = line.in_language(language);
                assert!(seen.insert(text), "duplicate line: {text}");
                assert!(text.chars().count() <= 60, "{text}");
                assert!((2.0..=5.5).contains(&line.reading_time(language)), "{text}");
            }
        }
        for line in ROSINE.lines() {
            let score = |french, english| {
                marker_score(french, FRENCH_MARKERS) + marker_score(english, ENGLISH_MARKERS)
            };
            assert!(score(line.fr, line.en) > score(line.en, line.fr), "{}", line.fr);
        }
    }
}
