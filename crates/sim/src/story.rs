//! Lines spoken by the six passengers, in French and English. Those of officers, bandits and
//! runaway clients are in [`strangers`].
//!
//! Each joke comes in three versions: the team keeps one or none. French comes
//! first; the English line is written as its own joke, not as a translation.
//! A line with a word that waits for a local confirmation sets `unsure`.

pub mod strangers;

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

/// When someone says a joke.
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
    /// An officer waves the driver down.
    Hail,
    /// The driver stops, and the officer looks at the papers.
    Papers,
    /// The driver pulls over to bargain with the officer.
    Bargain,
    /// The driver rides through the check.
    Fled,
    /// A bandit says where to go.
    Destination,
    /// A bandit hears the price of the ride.
    Fare,
    /// The driver notices the bike that follows the bandit.
    SecondBike,
    /// The driver turns towards a lit crossroads, away from where the bandit wants to go.
    Rerouted,
    /// A client who will flee looks for a way off: the clue.
    LooksAround,
    /// The client jumps off without paying.
    Jumps,
    /// The driver rides after the client.
    Chased,
    /// The driver catches the client, who pays.
    Caught,
}

impl Moment {
    /// Whether the line only fills a silence. Any other line belongs to what happens now, and may
    /// cut this one short.
    #[must_use]
    pub fn is_small_talk(self) -> bool {
        matches!(self, Self::Traffic | Self::Bump | Self::Rain | Self::Street)
    }
}

/// One version of a joke, in French and English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// French line.
    pub fr: &'static str,
    /// English line, written as its own joke.
    pub en: &'static str,
    /// Whether a word of the line waits for a local confirmation.
    pub unsure: bool,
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

    /// How long the line stays on the screen, in seconds: a rider reads it between two looks at
    /// the road.
    #[must_use]
    pub fn reading_time(&self, language: Language) -> f32 {
        let letters = self.in_language(language).chars().count();
        LOOK + letters as f32 / LETTERS_PER_SECOND
    }
}

/// Time to notice a line, in seconds.
const LOOK: f32 = 1.5;
/// A slow reader, who also rides.
const LETTERS_PER_SECOND: f32 = 15.0;

/// The line of this turn at this moment, or `None` when nobody has one. The versions follow each
/// other, so that a joke comes back as late as possible. A line that waits for a local confirmation
/// is never said.
#[must_use]
pub fn said_at(jokes: &'static [Joke], moment: Moment, turn: usize) -> Option<&'static Line> {
    let sure = || {
        let now = jokes.iter().filter(move |joke| joke.moment == moment);
        now.flat_map(|joke| &joke.versions).filter(|line| !line.unsure)
    };
    sure().nth(turn.checked_rem(sure().count())?)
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
                        unsure: false,
                    },
                    Line {
                        fr: "Aide-moi à monter, mon fils, on est de la famille noor.",
                        en: "Help me up, my son — we're family, you know!",
                        unsure: false,
                    },
                    Line {
                        fr: "Tu ne sais pas mais je t'ai vu naître hein !",
                        en: "You don't know it, but I saw you born, hey!",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Look, c'est la sœur de ta voisine, non ?",
                        en: "Look, that's your neighbor's sister, no?",
                        unsure: false,
                    },
                    Line {
                        fr: "Bonjour madame ! ... Tu ne la connais pas ?",
                        en: "Hello madam! ... You don't know her?",
                        unsure: false,
                    },
                    Line {
                        fr: "Tout Douala me doit un bonjour.",
                        en: "All of Douala owes me a hello.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Doucement ! J'ai connu ton père avant ta moto.",
                        en: "Easy! I knew your father before this bike.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ce trou-là, je le connais depuis longtemps.",
                        en: "That hole there and I go way back, I tell you.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ma fille habite juste après ce trou.",
                        en: "My daughter lives just past that hole.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Paying,
                versions: [
                    Line {
                        fr: "L'argent, c'est pour ta maman, pas pour toi.",
                        en: "This money is for your mother, not you.",
                        unsure: false,
                    },
                    Line {
                        fr: "Prends, et salue ta femme de ma part.",
                        en: "Take it, and greet your wife for me.",
                        unsure: false,
                    },
                    Line {
                        fr: "Je paie avec les nouvelles de la maison.",
                        en: "I pay you with news from home.",
                        unsure: false,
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
                        unsure: false,
                    },
                    Line {
                        fr: "Aide-moi à monter, mon fils, le marché m'attend.",
                        en: "Help me up, my son, the market waits for me.",
                        unsure: false,
                    },
                    Line {
                        fr: "Je porte trois paniers et une opinion.",
                        en: "I carry three baskets and one opinion.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Street,
                versions: [
                    Line {
                        fr: "Tomates fraîches ! Même en kéké, je vends.",
                        en: "Fresh tomatoes! I sell even on a bike.",
                        unsure: true,
                    },
                    Line {
                        fr: "Le prix du piment a grimpé encore.",
                        en: "The price of pepper climbed again.",
                        unsure: false,
                    },
                    Line {
                        fr: "Regarde ces poissons, ils sont du matin.",
                        en: "Look at those fish, they're from this morning.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Doucement hein, les œufs voyagent avec nous !",
                        en: "Easy now, the eggs are riding with us!",
                        unsure: false,
                    },
                    Line {
                        fr: "Un caillou de plus, un œuf de moins.",
                        en: "One more stone, one less egg.",
                        unsure: false,
                    },
                    Line {
                        fr: "Si ça casse, c'est toi qui achètes.",
                        en: "If it breaks, you're buying it.",
                        unsure: false,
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
                        fr: "Douala était plus petite, et plus lente.",
                        en: "Douala was smaller, and slower.",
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
    },
    Passenger {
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
    },
    Passenger {
        name: "Sandra",
        habit: "Says she is late even when she is early.",
        jokes: &[
            Joke {
                moment: Moment::Boarding,
                versions: [
                    Line {
                        fr: "Vite, je suis déjà en retard !",
                        en: "Quick, I'm late already!",
                        unsure: false,
                    },
                    Line {
                        fr: "Vas-y, vas-y, je te raconte après !",
                        en: "Go, go, I'll tell you after!",
                        unsure: false,
                    },
                    Line {
                        fr: "L'heure, c'est une opinion.",
                        en: "Time is just an opinion.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Traffic,
                versions: [
                    Line {
                        fr: "Même à l'arrêt, je suis déjà en retard !",
                        en: "Even stopped, I'm late already!",
                        unsure: false,
                    },
                    Line {
                        fr: "Mon boss m'attend depuis hier, hein !",
                        en: "My boss has waited since yesterday, hey!",
                        unsure: false,
                    },
                    Line {
                        fr: "Klaxonne, ça fait gagner du temps !",
                        en: "Honk, it saves time!",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bump,
                versions: [
                    Line {
                        fr: "Ce trou-là m'a fait perdre un message !",
                        en: "That hole made me miss a message!",
                        unsure: false,
                    },
                    Line {
                        fr: "Mon téléphone a sauté plus haut que moi.",
                        en: "My phone jumped higher than me.",
                        unsure: false,
                    },
                    Line {
                        fr: "Doucement, j'ai une réunion en ligne !",
                        en: "Careful, I have a meeting online!",
                        unsure: false,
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
    fn the_versions_of_a_joke_follow_each_other() {
        let jokes = PASSENGERS[0].jokes;
        let said = |turn| said_at(jokes, Moment::Bump, turn);
        assert_ne!(said(0), said(1));
        assert_ne!(said(1), said(2));
        assert_ne!(said(2), said(0));
        assert_eq!(said(3), said(0));
    }

    #[test]
    fn nobody_says_a_line_that_waits_for_a_confirmation() {
        for passenger in &PASSENGERS {
            for joke in passenger.jokes {
                let said = (0..6).filter_map(|turn| said_at(passenger.jokes, joke.moment, turn));
                assert!(said.clone().count() == 6 && said.clone().all(|line| !line.unsure));
            }
        }
    }

    #[test]
    fn a_passenger_without_a_joke_for_the_moment_stays_silent() {
        assert_eq!(said_at(PASSENGERS[0].jokes, Moment::Rain, 0), None);
        assert_eq!(said_at(&[], Moment::Bump, 0), None);
    }

    #[test]
    fn every_line_stays_long_enough_to_read_and_never_long() {
        for line in PASSENGERS.iter().flat_map(Passenger::lines) {
            for language in Language::ALL {
                assert!((2.0..=5.5).contains(&line.reading_time(language)), "{}", line.en);
            }
        }
    }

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

    /// The 60 French lines of version 3 of the revision proposal on pull
    /// request #66, in riding order: passenger, version, moment, French.
    const VERSION_3: [(&str, &str, Moment, &str); 60] = [
        ("Mami Ngo", "1a", Moment::Boarding, "Ah, c'est toi ! Ton père vendait du poisson ici."),
        (
            "Mami Ngo",
            "1b",
            Moment::Boarding,
            "Aide-moi à monter, mon fils, on est de la famille noor.",
        ),
        ("Mami Ngo", "1c", Moment::Boarding, "Tu ne sais pas mais je t'ai vu naître hein !"),
        ("Mami Ngo", "2a", Moment::Traffic, "Look, c'est la sœur de ta voisine, non ?"),
        ("Mami Ngo", "2b", Moment::Traffic, "Bonjour madame ! ... Tu ne la connais pas ?"),
        ("Mami Ngo", "2c", Moment::Traffic, "Tout Douala me doit un bonjour."),
        ("Mami Ngo", "3a", Moment::Bump, "Doucement ! J'ai connu ton père avant ta moto."),
        ("Mami Ngo", "3b", Moment::Bump, "Ce trou-là, je le connais depuis longtemps."),
        ("Mami Ngo", "3c", Moment::Bump, "Ma fille habite juste après ce trou."),
        ("Mami Ngo", "4a", Moment::Paying, "L'argent, c'est pour ta maman, pas pour toi."),
        ("Mami Ngo", "4b", Moment::Paying, "Prends, et salue ta femme de ma part."),
        ("Mami Ngo", "4c", Moment::Paying, "Je paie avec les nouvelles de la maison."),
        ("Didier", "1a", Moment::Boarding, "Le prix, c'est négociable ou c'est une loi ?"),
        ("Didier", "1b", Moment::Boarding, "Avant de monter, définissons le contrat."),
        ("Didier", "1c", Moment::Boarding, "J'accepte, mais sous réserve de débat."),
        ("Didier", "2a", Moment::Traffic, "Le bouchon est une construction sociale."),
        ("Didier", "2b", Moment::Traffic, "On avance moins vite que ma pensée, quoi !"),
        ("Didier", "2c", Moment::Traffic, "La philosophie explique les klaxons."),
        ("Didier", "3a", Moment::Rain, "La pluie ne tombe pas, elle négocie."),
        ("Didier", "3b", Moment::Rain, "Socrate n'aurait jamais conduit ici."),
        ("Didier", "3c", Moment::Rain, "Chaque flaque est un miroir de la société."),
        ("Didier", "4a", Moment::Paying, "Je paie en monnaie, pas en idées."),
        ("Didier", "4b", Moment::Paying, "Garde la monnaie pour la recherche."),
        ("Didier", "4c", Moment::Paying, "Reçu ou pas, le débat reste ouvert, hein !"),
        ("Mme Eboa", "1a", Moment::Boarding, "Tu as de la place pour mon panier ?"),
        ("Mme Eboa", "1b", Moment::Boarding, "Aide-moi à monter, mon fils, le marché m'attend."),
        ("Mme Eboa", "1c", Moment::Boarding, "Je porte trois paniers et une opinion."),
        ("Mme Eboa", "2a", Moment::Street, "Tomates fraîches ! Même en kéké, je vends."),
        ("Mme Eboa", "2b", Moment::Street, "Le prix du piment a grimpé encore."),
        ("Mme Eboa", "2c", Moment::Street, "Regarde ces poissons, ils sont du matin."),
        ("Mme Eboa", "3a", Moment::Bump, "Doucement hein, les œufs voyagent avec nous !"),
        ("Mme Eboa", "3b", Moment::Bump, "Un caillou de plus, un œuf de moins."),
        ("Mme Eboa", "3c", Moment::Bump, "Si ça casse, c'est toi qui achètes."),
        ("Papa Émile", "1a", Moment::Boarding, "Je monte, mais doucement, mon fils."),
        ("Papa Émile", "1b", Moment::Boarding, "De mon temps, les motos avaient des freins."),
        ("Papa Émile", "1c", Moment::Boarding, "Je m'assois, tu roules doucement, d'accord ?"),
        ("Papa Émile", "2a", Moment::Traffic, "À mon époque, le bouchon était une ligne."),
        ("Papa Émile", "2b", Moment::Traffic, "Douala était plus petite, et plus lente."),
        ("Papa Émile", "2c", Moment::Traffic, "On arrivait tranquille, même en retard."),
        ("Papa Émile", "3a", Moment::Bump, "Doucement ! J'ai des souvenirs fragiles."),
        ("Papa Émile", "3b", Moment::Bump, "Ce trou m'a rappelé ma jeunesse."),
        ("Papa Émile", "3c", Moment::Bump, "Ma colonne a déjà payé sa route."),
        ("Jojo", "1a", Moment::Boarding, "Dépêche-toi, le match commence à 15h !"),
        ("Jojo", "1b", Moment::Boarding, "Vas-y, ce match-là on va gagner !"),
        ("Jojo", "1c", Moment::Boarding, "Je monte, mais l'arbitre est déjà fautif."),
        ("Jojo", "2a", Moment::Traffic, "Ce bouchon-là, c'est un carton rouge !"),
        ("Jojo", "2b", Moment::Traffic, "L'arbitre a sifflé l'heure de pointe."),
        ("Jojo", "2c", Moment::Traffic, "On waka comme notre équipe : par chance, quoi !"),
        ("Jojo", "3a", Moment::Bump, "Faute ! Ce trou-là a fait faute !"),
        ("Jojo", "3b", Moment::Bump, "VAR ! Look ce caillou-là, non ?"),
        ("Jojo", "3c", Moment::Bump, "Même la route joue contre nous, hein !"),
        ("Sandra", "1a", Moment::Boarding, "Vite, je suis déjà en retard !"),
        ("Sandra", "1b", Moment::Boarding, "Vas-y, vas-y, je te raconte après !"),
        ("Sandra", "1c", Moment::Boarding, "L'heure, c'est une opinion."),
        ("Sandra", "2a", Moment::Traffic, "Même à l'arrêt, je suis déjà en retard !"),
        ("Sandra", "2b", Moment::Traffic, "Mon boss m'attend depuis hier, hein !"),
        ("Sandra", "2c", Moment::Traffic, "Klaxonne, ça fait gagner du temps !"),
        ("Sandra", "3a", Moment::Bump, "Ce trou-là m'a fait perdre un message !"),
        ("Sandra", "3b", Moment::Bump, "Mon téléphone a sauté plus haut que moi."),
        ("Sandra", "3c", Moment::Bump, "Doucement, j'ai une réunion en ligne !"),
    ];

    #[test]
    fn every_line_of_version_3_is_here() {
        let mut expected = VERSION_3.iter();
        for passenger in &PASSENGERS {
            for (joke_index, joke) in passenger.jokes.iter().enumerate() {
                for (version_index, line) in joke.versions.iter().enumerate() {
                    let (name, version, moment, french) =
                        expected.next().expect("version 3 has fewer lines than story.rs");
                    let position =
                        format!("{}{}", joke_index + 1, (b'a' + version_index as u8) as char);
                    assert_eq!(*name, passenger.name);
                    assert_eq!(*version, position);
                    assert_eq!(*moment, joke.moment, "{} {position}", passenger.name);
                    assert_eq!(*french, line.fr, "{} {position}", passenger.name);
                }
            }
        }
        assert!(expected.next().is_none(), "version 3 has more lines than story.rs");
    }

    #[test]
    fn only_the_words_waiting_for_confirmation_are_unsure() {
        for passenger in &PASSENGERS {
            for line in passenger.lines() {
                let waits = [line.fr, line.en]
                    .iter()
                    .any(|text| text.contains("kéké") || text.contains("waka"));
                assert_eq!(line.unsure, waits, "{}: {}", passenger.name, line.fr);
            }
        }
    }

    /// Words that mark French. This is not a language detector: it is only
    /// sharp enough to see a French and an English line traded places.
    pub(super) const FRENCH_MARKERS: &[&str] = &[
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
    pub(super) const ENGLISH_MARKERS: &[&str] = &[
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

    pub(super) fn marker_score(text: &str, markers: &[&str]) -> usize {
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
