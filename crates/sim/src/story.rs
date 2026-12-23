//! Lines spoken by the six passengers, in French and English.
//!
//! Each joke comes in three versions: the team keeps one or none. French comes
//! first; the English line is written as its own joke, not as a translation.

/// A language the game speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// French, as spoken in Douala.
    Fr,
    /// English.
    En,
}

impl Language {
    /// Both languages, French first.
    pub const ALL: [Self; 2] = [Self::Fr, Self::En];
}

/// When a passenger says a joke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// Climbing on the bike.
    Boarding,
    /// Stuck in traffic.
    Traffic,
    /// After a bump or a pothole.
    Bump,
    /// Under the rain.
    Rain,
    /// Rolling past the street and its market.
    Street,
    /// Paying at the end of the ride.
    Paying,
}

/// One version of a joke, in French and English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// French line.
    pub fr: &'static str,
    /// English line, written as its own joke.
    pub en: &'static str,
}

impl Line {
    /// The line in one language.
    #[must_use]
    pub fn in_language(&self, language: Language) -> &'static str {
        match language {
            Language::Fr => self.fr,
            Language::En => self.en,
        }
    }
}

/// A joke offered in three versions.
#[derive(Debug, Clone, Copy)]
pub struct Joke {
    /// When the passenger says it.
    pub moment: Moment,
    /// The three versions; the team keeps one or none.
    pub versions: [Line; 3],
}

/// One of the six passengers.
#[derive(Debug, Clone, Copy)]
pub struct Passenger {
    /// Name the player sees.
    pub name: &'static str,
    /// The one trait the player recognises by the second ride.
    pub habit: &'static str,
    /// Jokes this passenger tells.
    pub jokes: &'static [Joke],
}

impl Passenger {
    /// Every version of every joke, in order.
    pub fn lines(&self) -> impl Iterator<Item = &Line> + '_ {
        self.jokes.iter().flat_map(|joke| &joke.versions)
    }
}

/// The six passengers, in riding order.
pub const PASSENGERS: [Passenger; 6] = [
    Passenger {
        name: "Mami Ngo",
        habit: "Greets strangers as if they were relatives.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Ah, c'est toi ! Ton père vendait du poisson ici.",
                        en: "Ah, it's you! Your father sold fish right here.",
                    },
                    Line {
                        fr: "Monte, mon fils, on est presque de la famille.",
                        en: "Hop on, boy, we're practically family.",
                    },
                    Line {
                        fr: "Je te connais depuis ta naissance, moi.",
                        en: "I've known you since the day you were born.",
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Regarde, c'est la sœur de ta voisine !",
                        en: "Look, that's your neighbor's sister!",
                    },
                    Line {
                        fr: "Bonjour madame ! ... Tu ne la connais pas ?",
                        en: "Hello madam! ... You don't know her?",
                    },
                    Line {
                        fr: "Tout Douala me doit un bonjour.",
                        en: "All of Douala owes me a hello.",
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Doucement ! J'ai connu ton père avant ta moto.",
                        en: "Easy! I knew your father before this bike.",
                    },
                    Line {
                        fr: "Ce trou, je le connais depuis longtemps.",
                        en: "That pothole and I go way back.",
                    },
                    Line {
                        fr: "Ma fille habite juste après ce trou.",
                        en: "My daughter lives just past that hole.",
                    },
                ],
            },
            Joke {
                moment: Moment::Paying,
                versions: [
                    Line {
                        fr: "L'argent, c'est pour ta maman, pas pour toi.",
                        en: "This money is for your mother, not you.",
                    },
                    Line {
                        fr: "Prends, et salue ta femme de ma part.",
                        en: "Take it, and greet your wife for me.",
                    },
                    Line {
                        fr: "Je paie en nouvelles de ta famille.",
                        en: "I'll pay you in news about your family.",
                    },
                ],
            },
        ],
    },
    Passenger {
        name: "Didier",
        habit: "Turns every ride into an argument.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Le prix, c'est négociable ou c'est une loi ?",
                        en: "Is the price negotiable or is it a law?",
                    },
                    Line {
                        fr: "Avant de monter, définissons le contrat.",
                        en: "Before I board, let's define the contract.",
                    },
                    Line {
                        fr: "J'accepte, mais sous réserve de débat.",
                        en: "I accept, subject to further debate.",
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Le bouchon est une construction sociale.",
                        en: "The traffic jam is a social construct.",
                    },
                    Line {
                        fr: "On avance moins vite que ma pensée.",
                        en: "We move slower than my thoughts.",
                    },
                    Line {
                        fr: "La philosophie explique les klaxons.",
                        en: "Philosophy explains the honking.",
                    },
                ],
            },
            Joke {
                moment: Moment::Rain,
                versions: [
                    Line {
                        fr: "La pluie ne tombe pas, elle négocie.",
                        en: "Rain doesn't fall, it negotiates.",
                    },
                    Line {
                        fr: "Socrate n'aurait jamais conduit ici.",
                        en: "Socrates would never drive here.",
                    },
                    Line {
                        fr: "Chaque flaque est un miroir de la société.",
                        en: "Every puddle mirrors society.",
                    },
                ],
            },
            Joke {
                moment: Moment::Paying,
                versions: [
                    Line {
                        fr: "Je paie en monnaie, pas en idées.",
                        en: "I pay in coins, not in ideas.",
                    },
                    Line {
                        fr: "Garde la monnaie pour la recherche.",
                        en: "Keep the change for research.",
                    },
                    Line {
                        fr: "Reçu ou pas, le débat reste ouvert.",
                        en: "Receipt or not, the debate stays open.",
                    },
                ],
            },
        ],
    },
    Passenger {
        name: "Mme Eboa",
        habit: "Her basket grows with every stop.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Tu as de la place pour mon panier ?",
                        en: "Do you have room for my basket?",
                    },
                    Line {
                        fr: "Monte, mon fils, le marché m'attend.",
                        en: "Let's go, boy, the market waits for me.",
                    },
                    Line {
                        fr: "Je porte trois paniers et une opinion.",
                        en: "I carry three baskets and one opinion.",
                    },
                ],
            },
            Joke {
                moment: Moment::Street,
                versions: [
                    Line {
                        fr: "Tomates fraîches ! Même en moto, je vends.",
                        en: "Fresh tomatoes! I sell even on a bike.",
                    },
                    Line {
                        fr: "Le prix du piment a grimpé encore.",
                        en: "The price of pepper climbed again.",
                    },
                    Line {
                        fr: "Regarde ces poissons, ils sont du matin.",
                        en: "Look at those fish, they're from this morning.",
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Doucement, les œufs voyagent avec nous !",
                        en: "Careful, the eggs are riding with us!",
                    },
                    Line {
                        fr: "Un caillou de plus, un œuf de moins.",
                        en: "One more stone, one less egg.",
                    },
                    Line {
                        fr: "Si ça casse, c'est toi qui achètes.",
                        en: "If it breaks, you're buying it.",
                    },
                ],
            },
        ],
    },
    Passenger {
        name: "Papa Émile",
        habit: "Asks to slow down, then tells a story of the old days.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Monte, mais doucement, mon fils.",
                        en: "I'll climb on, but gently, my boy.",
                    },
                    Line {
                        fr: "De mon temps, les motos avaient des freins.",
                        en: "In my day, bikes had brakes.",
                    },
                    Line {
                        fr: "Je m'assois, tu roules doucement, d'accord ?",
                        en: "I sit, you ride gently, agreed?",
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "À mon époque, le bouchon était une ligne.",
                        en: "In my time, a jam was just a line.",
                    },
                    Line {
                        fr: "Douala était plus petite, et plus lente.",
                        en: "Douala was smaller, and slower.",
                    },
                    Line {
                        fr: "On arrivait calme, même en retard.",
                        en: "We arrived calm, even when late.",
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Doucement ! J'ai des souvenirs fragiles.",
                        en: "Easy! My memories are fragile.",
                    },
                    Line {
                        fr: "Ce trou m'a rappelé ma jeunesse.",
                        en: "That hole reminded me of my youth.",
                    },
                    Line {
                        fr: "Ma colonne a déjà payé sa route.",
                        en: "My spine has already paid its fare.",
                    },
                ],
            },
        ],
    },
    Passenger {
        name: "Jojo",
        habit: "Blames the referee for everything.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Dépêche, le match commence à 15h !",
                        en: "Hurry, the match starts at 3!",
                    },
                    Line {
                        fr: "Monte, on va gagner aujourd'hui.",
                        en: "Get on, we're winning today.",
                    },
                    Line {
                        fr: "Je monte, mais l'arbitre est déjà fautif.",
                        en: "I'm boarding, but the referee is already at fault.",
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Ce bouchon, c'est un carton rouge.",
                        en: "This jam deserves a red card.",
                    },
                    Line {
                        fr: "L'arbitre a sifflé l'heure de pointe.",
                        en: "The referee whistled rush hour.",
                    },
                    Line {
                        fr: "On avance comme notre équipe : par chance.",
                        en: "We move like our team: by luck.",
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Faute ! Ce trou a fait faute !",
                        en: "Foul! That pothole fouled us!",
                    },
                    Line { fr: "VAR ! Regardez ce caillou !", en: "VAR! Check that stone!" },
                    Line {
                        fr: "Même la route a un maillot contre nous.",
                        en: "Even the road wears a jersey against us.",
                    },
                ],
            },
        ],
    },
    Passenger {
        name: "Sandra",
        habit: "Says she is late even when she is early.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line { fr: "Vite, je suis en retard !", en: "Quick, I'm late!" },
                    Line {
                        fr: "Monte, monte, je te raconte après.",
                        en: "Go, go, I'll tell you later.",
                    },
                    Line { fr: "L'heure, c'est une opinion.", en: "Time is just an opinion." },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Je suis en retard même à l'arrêt.",
                        en: "I'm late even when stopped.",
                    },
                    Line {
                        fr: "Mon patron m'attend depuis hier.",
                        en: "My boss has waited since yesterday.",
                    },
                    Line { fr: "Klaxonne, ça gagne des minutes.", en: "Honk, it gains minutes." },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Ce trou m'a fait perdre un message.",
                        en: "That hole lost me a message.",
                    },
                    Line {
                        fr: "Mon téléphone a sauté plus haut que moi.",
                        en: "My phone jumped higher than me.",
                    },
                    Line {
                        fr: "Doucement, j'ai une réunion en ligne !",
                        en: "Careful, I have a meeting online!",
                    },
                ],
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn six_passengers_ride() {
        assert_eq!(PASSENGERS.len(), 6);
    }

    #[test]
    fn every_passenger_has_a_habit_and_jokes() {
        for passenger in &PASSENGERS {
            assert!(!passenger.name.is_empty());
            assert!(!passenger.habit.is_empty());
            assert!(!passenger.jokes.is_empty(), "{} has no joke", passenger.name);
        }
    }

    #[test]
    fn sixty_lines_in_each_language() {
        let count = PASSENGERS.iter().flat_map(Passenger::lines).count();
        assert_eq!(count, 60);
    }

    #[test]
    fn three_versions_for_each_joke() {
        for passenger in &PASSENGERS {
            for joke in passenger.jokes {
                let french: HashSet<_> = joke.versions.iter().map(|line| line.fr).collect();
                let english: HashSet<_> = joke.versions.iter().map(|line| line.en).collect();
                assert_eq!(french.len(), 3, "{} repeats a French version", passenger.name);
                assert_eq!(english.len(), 3, "{} repeats an English version", passenger.name);
            }
        }
    }

    #[test]
    fn every_line_exists_in_both_languages() {
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                assert!(!line.fr.trim().is_empty(), "{}: empty French", passenger.name);
                assert!(!line.en.trim().is_empty(), "{}: empty English", passenger.name);
            }
        }
    }

    #[test]
    fn lines_fit_on_a_ride() {
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                for language in Language::ALL {
                    let text = line.in_language(language);
                    assert!(
                        text.chars().count() <= 60,
                        "{} ({language:?}): {text}",
                        passenger.name
                    );
                }
            }
        }
    }

    #[test]
    fn no_line_is_used_twice() {
        let mut seen = HashSet::new();
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                for language in Language::ALL {
                    let text = line.in_language(language);
                    assert!(seen.insert(text), "duplicate line: {text}");
                }
            }
        }
    }

    /// The joke count of each passenger, in riding order: 20 jokes split
    /// 4/4/3/3/3/3 because 20 does not divide by 6.
    const JOKES_PER_PASSENGER: [usize; 6] = [4, 4, 3, 3, 3, 3];

    #[test]
    fn jokes_split_four_four_three_three_three_three() {
        let jokes: Vec<usize> = PASSENGERS.iter().map(|p| p.jokes.len()).collect();
        assert_eq!(jokes, JOKES_PER_PASSENGER);
        let lines: Vec<usize> = PASSENGERS.iter().map(|p| p.lines().count()).collect();
        assert_eq!(lines, [12, 12, 9, 9, 9, 9]);
    }

    #[test]
    fn each_joke_keeps_its_moment() {
        let expected: [(&str, &[Moment]); 6] = [
            ("Mami Ngo", &[Moment::Boarding, Moment::Traffic, Moment::Bump, Moment::Paying]),
            ("Didier", &[Moment::Boarding, Moment::Traffic, Moment::Rain, Moment::Paying]),
            ("Mme Eboa", &[Moment::Boarding, Moment::Street, Moment::Bump]),
            ("Papa Émile", &[Moment::Boarding, Moment::Traffic, Moment::Bump]),
            ("Jojo", &[Moment::Boarding, Moment::Traffic, Moment::Bump]),
            ("Sandra", &[Moment::Boarding, Moment::Traffic, Moment::Bump]),
        ];
        for (passenger, (name, moments)) in PASSENGERS.iter().zip(expected) {
            assert_eq!(passenger.name, name);
            let actual: Vec<Moment> = passenger.jokes.iter().map(|joke| joke.moment).collect();
            assert_eq!(actual, moments, "{} tells a joke at the wrong moment", passenger.name);
        }
    }

    #[test]
    fn passenger_names_are_unique() {
        let names: HashSet<_> = PASSENGERS.iter().map(|passenger| passenger.name).collect();
        assert_eq!(names.len(), PASSENGERS.len(), "two passengers share a name");
    }

    /// Words that mark French. This is not a language detector: it is only
    /// sharp enough to see a French and an English line traded places.
    const FRENCH_MARKERS: &[&str] = &[
        "le",
        "la",
        "les",
        "un",
        "une",
        "des",
        "du",
        "de",
        "je",
        "tu",
        "il",
        "elle",
        "nous",
        "vous",
        "ils",
        "elles",
        "mon",
        "ma",
        "mes",
        "ton",
        "ta",
        "tes",
        "son",
        "sa",
        "ses",
        "ce",
        "cet",
        "cette",
        "ces",
        "est",
        "pas",
        "pour",
        "avec",
        "dans",
        "sur",
        "sous",
        "qui",
        "que",
        "quoi",
        "dont",
        "ou",
        "et",
        "mais",
        "si",
        "ne",
        "au",
        "aux",
        "se",
        "te",
        "lui",
        "leur",
        "moi",
        "toi",
        "tout",
        "tous",
        "toute",
        "bien",
        "très",
        "déjà",
        "encore",
        "aussi",
        "même",
        "toujours",
        "jamais",
        "rien",
        "oui",
        "non",
        "voilà",
        "vite",
        "doucement",
        "monte",
        "prends",
        "garde",
        "regarde",
        "regardez",
        "arrive",
        "arrivait",
        "avance",
        "roule",
        "paie",
        "paye",
    ];

    /// Words that mark English, as opposed to [`FRENCH_MARKERS`].
    const ENGLISH_MARKERS: &[&str] = &[
        "the", "an", "you", "your", "i", "it", "is", "are", "was", "were", "be", "been", "my",
        "we", "our", "us", "he", "she", "her", "his", "they", "them", "and", "or", "but", "to",
        "of", "in", "at", "for", "with", "this", "that", "these", "those", "never", "just", "even",
        "when", "what", "who", "where", "why", "how", "not", "so", "there", "here", "don't",
        "doesn't", "didn't", "go", "get", "let", "keep", "look", "hurry", "check", "easy", "quick",
        "careful", "know", "said", "says", "think", "move", "moves", "starts", "start", "winning",
        "paid", "pay", "climb", "wait", "every", "one", "more", "less", "than", "about", "again",
        "already", "way", "back", "since", "before", "after", "over", "under", "out", "up", "down",
        "off", "own", "same", "other", "too", "very", "no", "yes", "ok", "sir", "madam", "hello",
        "okay", "i'm", "i'll", "i've", "we're", "it's", "let's",
    ];

    fn marker_score(text: &str, markers: &[&str]) -> usize {
        text.split(|c: char| !(c.is_alphabetic() || c == '\''))
            .map(|word| word.trim_matches('\'').to_lowercase())
            .filter(|word| markers.contains(&word.as_str()))
            .count()
    }

    #[test]
    fn each_language_reads_its_own_field() {
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                assert_eq!(line.in_language(Language::Fr), line.fr, "{}", passenger.name);
                assert_eq!(line.in_language(Language::En), line.en, "{}", passenger.name);
            }
        }
    }

    #[test]
    fn french_field_reads_french_and_english_field_reads_english() {
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                assert!(
                    marker_score(line.fr, FRENCH_MARKERS) > marker_score(line.fr, ENGLISH_MARKERS),
                    "{}: the French field does not read as French: {}",
                    passenger.name,
                    line.fr
                );
                assert!(
                    marker_score(line.en, ENGLISH_MARKERS) > marker_score(line.en, FRENCH_MARKERS),
                    "{}: the English field does not read as English: {}",
                    passenger.name,
                    line.en
                );
            }
        }
    }
}
