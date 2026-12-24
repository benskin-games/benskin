//! Lines spoken by officers, bandits and runaway clients, in French and English.
//!
//! The words are a clue. An honest officer names a paper, a corrupt one hints, and an impostor
//! gets the job wrong. All three wear a uniform that looks right, and no line names a force, so
//! each line fits any of them.

use super::{Joke, Line, Moment};
use crate::checkpoint::Officer;

/// Who speaks on the road, besides the passengers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    /// Someone in uniform at a checkpoint.
    Officer(Officer),
    /// A bandit who poses as a client.
    Bandit,
    /// A client who leaves without paying.
    Runaway,
}

/// Someone the driver has to read.
#[derive(Debug, Clone, Copy)]
pub struct Stranger {
    /// Who speaks.
    pub who: Speaker,
    /// The one trait that gives them away.
    pub habit: &'static str,
    /// What they say.
    pub jokes: &'static [Joke],
}

impl Stranger {
    /// Every version of every joke, in order.
    pub fn lines(&self) -> impl Iterator<Item = &Line> + '_ {
        self.jokes.iter().flat_map(|joke| &joke.versions)
    }
}

impl Speaker {
    /// Everything this speaker says.
    #[must_use]
    pub fn jokes(self) -> &'static [Joke] {
        STRANGERS
            .iter()
            .find(|stranger| stranger.who == self)
            .map_or(&[], |stranger| stranger.jokes)
    }
}

/// The five strangers.
pub const STRANGERS: [Stranger; 5] = [
    Stranger {
        who: Speaker::Officer(Officer::Honest),
        habit: "Asks for each paper by name, and never for money.",
        jokes: &[
            Joke {
                moment: Moment::Hail,
                versions: [
                    Line {
                        fr: "Coupez le moteur, s'il vous plaît. Merci bien.",
                        en: "Engine off, please. My ears thank you.",
                        unsure: false,
                    },
                    Line {
                        fr: "Garez-vous au bord. Ce ne sera pas long.",
                        en: "Pull over, please. It won't take long, I promise.",
                        unsure: false,
                    },
                    Line {
                        fr: "On s'arrête, chef. Les freins marchent ? Bon début.",
                        en: "Stop there, boss. The brakes work? A good start.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Papers,
                versions: [
                    Line {
                        fr: "Permis, carte grise, assurance. Dans cet ordre.",
                        en: "Licence, registration, insurance. In that order.",
                        unsure: false,
                    },
                    Line {
                        fr: "Je lis tout, même le verso. Patience.",
                        en: "I read it all, even the back. Bear with me.",
                        unsure: false,
                    },
                    Line {
                        fr: "La photo du permis, c'est vous ? Courage.",
                        en: "Is that you in the photo? You have my sympathy.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bargain,
                versions: [
                    Line {
                        fr: "Rangez l'argent. Je cherche un permis, pas un pourboire.",
                        en: "Put that away. I asked for papers, not a tip.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ça, c'est un billet. J'ai demandé l'assurance.",
                        en: "That is a banknote. I asked for the insurance.",
                        unsure: false,
                    },
                    Line {
                        fr: "Plus vous discutez, plus j'écris.",
                        en: "The more you talk, the more I write.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Fled,
                versions: [
                    Line {
                        fr: "Il fuit avec sa plaque bien visible. Merci !",
                        en: "He runs, and he shows me his plate. How kind!",
                        unsure: false,
                    },
                    Line {
                        fr: "Courez, courez. L'amende marche, mais elle arrive.",
                        en: "Go on, run. The fine walks, but it gets there.",
                        unsure: false,
                    },
                    Line {
                        fr: "J'ai noté le numéro. On se revoit bientôt !",
                        en: "I have your number. See you very soon!",
                        unsure: false,
                    },
                ],
            },
        ],
    },
    Stranger {
        who: Speaker::Officer(Officer::Corrupt),
        habit: "Always finds a fault, and never says the word money.",
        jokes: &[
            Joke {
                moment: Moment::Hail,
                versions: [
                    Line {
                        fr: "Champion ! Viens, on va causer un peu.",
                        en: "Champion! Come here, let's have a little chat.",
                        unsure: false,
                    },
                    Line {
                        fr: "Viens sous mon parasol. On n'est pas pressés.",
                        en: "Come under my parasol. There is no rush at all.",
                        unsure: false,
                    },
                    Line {
                        fr: "Toi, je t'attendais. Enfin, toi ou un autre.",
                        en: "I was waiting for you. Well, for anyone.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Papers,
                versions: [
                    Line {
                        fr: "Tout est en règle ? C'est ça qui m'inquiète.",
                        en: "All in order? That is what worries me.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ton rétroviseur m'a mal regardé. C'est grave.",
                        en: "Your mirror gave me a bad look. This is serious.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ton dossier est complet, mais il est un peu mince.",
                        en: "Your file is complete. It just feels a bit thin.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bargain,
                versions: [
                    Line {
                        fr: "Tu vois ? Quand on se parle, la route s'ouvre.",
                        en: "You see? We talk, and the road opens.",
                        unsure: false,
                    },
                    Line {
                        fr: "Moi, demander ? Jamais. Mais mon carnet est ouvert.",
                        en: "Me, ask? Never. But my notebook is open.",
                        unsure: false,
                    },
                    Line {
                        fr: "Mets le gombo dans la sauce et roule, champion.",
                        en: "Add a little something to the soup, and off you go.",
                        unsure: true,
                    },
                ],
            },
            Joke {
                moment: Moment::Fled,
                versions: [
                    Line {
                        fr: "Reviens ! On était presque amis !",
                        en: "Come back! We were nearly friends!",
                        unsure: false,
                    },
                    Line {
                        fr: "Et mon café ? Il part avec mon café !",
                        en: "My coffee! He is riding off with my coffee!",
                        unsure: false,
                    },
                    Line {
                        fr: "Fuis ! Demain, je suis encore au même endroit.",
                        en: "Run! Tomorrow I sit in the very same spot.",
                        unsure: false,
                    },
                ],
            },
        ],
    },
    Stranger {
        who: Speaker::Officer(Officer::Impostor),
        habit: "Gets the job wrong, and wants the wallet before the papers.",
        jokes: &[
            Joke {
                moment: Moment::Hail,
                versions: [
                    Line {
                        fr: "Halte ! Contrôle de... de tout ce que tu as !",
                        en: "Halt! This is a check of... of all you have!",
                        unsure: false,
                    },
                    Line {
                        fr: "Stop ! Éteins le phare et approche vite.",
                        en: "Stop! Lights off, and get over here, quick.",
                        unsure: false,
                    },
                    Line {
                        fr: "Arrête-toi ! C'est l'uniforme qui parle.",
                        en: "Stop! It's the uniform talking, not me.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Papers,
                versions: [
                    Line {
                        fr: "Pas le permis. Montre plutôt le portefeuille.",
                        en: "Not the licence. Let me see the wallet instead.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ce papier est à l'envers. Ah non, c'est moi.",
                        en: "This paper is upside down. Ah no, I am.",
                        unsure: false,
                    },
                    Line {
                        fr: "La carte grise est blanche ? Donc elle est fausse.",
                        en: "It expires in the future? Very suspicious.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Bargain,
                versions: [
                    Line {
                        fr: "La recette ne se négocie pas. Elle se donne.",
                        en: "We don't bargain here. You give, I take.",
                        unsure: false,
                    },
                    Line {
                        fr: "Un reçu ? Mon carnet est au lavage.",
                        en: "A receipt? My receipt book is in the wash.",
                        unsure: false,
                    },
                    Line {
                        fr: "Combien ? Tout. C'est le tarif du jour.",
                        en: "How much? All of it. It's today's special.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Fled,
                versions: [
                    Line {
                        fr: "Attends ! J'ai mis l'uniforme pour rien, alors ?",
                        en: "Wait! Did I get all dressed up for nothing?",
                        unsure: false,
                    },
                    Line {
                        fr: "Reviens ! Je dois rendre l'uniforme demain !",
                        en: "Come back! I have to return this uniform tomorrow!",
                        unsure: false,
                    },
                    Line {
                        fr: "Appelez la police ! La vraie, cette fois !",
                        en: "Call the police! The real ones, this time!",
                        unsure: false,
                    },
                ],
            },
        ],
    },
    Stranger {
        who: Speaker::Bandit,
        habit: "Cannot say where the ride goes, and never argues about the price.",
        jokes: &[
            Joke {
                moment: Moment::Destination,
                versions: [
                    Line {
                        fr: "Dépose-moi là-bas. Après le là-bas, un peu plus loin.",
                        en: "Just over there. Then a bit more over there.",
                        unsure: false,
                    },
                    Line {
                        fr: "Roule seulement. Je te dirai quand on y est.",
                        en: "Just ride. I'll tell you when we get there.",
                        unsure: false,
                    },
                    Line {
                        fr: "Le nom du quartier ? Il va me revenir.",
                        en: "The name of the place? It will come back to me.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Fare,
                versions: [
                    Line {
                        fr: "Ton prix est mon prix. Démarre seulement.",
                        en: "Your price is my price. Just start the bike.",
                        unsure: false,
                    },
                    Line {
                        fr: "Trop cher ? Non, non. J'aurais même dit plus.",
                        en: "Too much? No, no. I would have said more.",
                        unsure: false,
                    },
                    Line {
                        fr: "Entre frères, on ne discute pas. On y va.",
                        en: "Brothers never bargain. Let's go.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::SecondBike,
                versions: [
                    Line {
                        fr: "La moto derrière ? Moi, je ne vois rien.",
                        en: "What bike behind us? I see no bike.",
                        unsure: false,
                    },
                    Line {
                        fr: "C'est mon cousin. Il ne connaît pas la route.",
                        en: "That is my cousin. He always gets lost.",
                        unsure: false,
                    },
                    Line {
                        fr: "Ne te retourne pas, c'est mauvais pour le cou.",
                        en: "Don't look back, it's bad for the neck.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Rerouted,
                versions: [
                    Line {
                        fr: "Pas par là ! Il y a trop de... de lampadaires.",
                        en: "Not that way! There are too many... street lamps.",
                        unsure: false,
                    },
                    Line {
                        fr: "Tout ce monde ! Laisse-moi ici, ça va aller.",
                        en: "So many people! Drop me here, I'm fine.",
                        unsure: false,
                    },
                    Line {
                        fr: "La lumière me fatigue les yeux. Je descends.",
                        en: "The light is too much for my eyes. I get off here.",
                        unsure: false,
                    },
                ],
            },
        ],
    },
    Stranger {
        who: Speaker::Runaway,
        habit: "Talks about everything except the fare.",
        jokes: &[
            Joke {
                moment: Moment::LooksAround,
                versions: [
                    Line {
                        fr: "Dis, cette ruelle-là, elle sort où ?",
                        en: "Say, that alley there, where does it go?",
                        unsure: false,
                    },
                    Line {
                        fr: "Tu cours vite, toi ? Je demande comme ça.",
                        en: "Are you a fast runner? No reason, I'm just curious.",
                        unsure: false,
                    },
                    Line {
                        fr: "J'attache bien mes lacets. Comme ça, pour rien.",
                        en: "I'm tying my laces. It means nothing at all.",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Jumps,
                versions: [
                    Line {
                        fr: "Merci pour le njoh ! Tu conduis très bien !",
                        en: "Thanks for the free ride! You drive so well!",
                        unsure: true,
                    },
                    Line {
                        fr: "Je reviens ! Garde-moi la place !",
                        en: "I'll be right back! Keep my seat warm!",
                        unsure: false,
                    },
                    Line {
                        fr: "Mets ça sur le compte de mon oncle !",
                        en: "Put it on my uncle's account! He'll be delighted!",
                        unsure: false,
                    },
                ],
            },
            Joke {
                moment: Moment::Chased,
                versions: [
                    Line {
                        fr: "Pourquoi tu me suis ? Je fais mon sport !",
                        en: "Why follow me? I'm out for a jog!",
                        unsure: false,
                    },
                    Line {
                        fr: "Laisse-moi ! Ton prochain client t'attend !",
                        en: "Let me go! Your next client is waiting!",
                        unsure: false,
                    },
                    Line {
                        fr: "Je wanda ! Tout ce sport pour une petite course ?",
                        en: "All this running, and just for one fare?",
                        unsure: true,
                    },
                ],
            },
            Joke {
                moment: Moment::Caught,
                versions: [
                    Line {
                        fr: "Ah, te voilà ! Je te cherchais pour payer.",
                        en: "There you are! I looked everywhere to pay you.",
                        unsure: false,
                    },
                    Line {
                        fr: "J'ai payé en sueur, non ? Bon, voilà l'argent.",
                        en: "I paid you in sweat, no? Fine, here is the money.",
                        unsure: false,
                    },
                    Line {
                        fr: "D'accord, tu gagnes. La revanche demain ?",
                        en: "Okay, you win. Same time tomorrow?",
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
    use crate::story::{
        Language, PASSENGERS, Passenger,
        tests::{ENGLISH_MARKERS, FRENCH_MARKERS, marker_score},
    };

    fn lines() -> impl Iterator<Item = &'static Line> {
        STRANGERS.iter().flat_map(Stranger::lines)
    }

    #[test]
    fn each_speaker_finds_their_own_jokes() {
        for stranger in &STRANGERS {
            let first = |jokes: &[Joke]| jokes.first().map(|joke| joke.versions[0]);
            assert_eq!(first(stranger.who.jokes()), first(stranger.jokes), "{:?}", stranger.who);
        }
    }

    #[test]
    fn sixty_lines_in_each_language() {
        assert_eq!(lines().count(), 60);
    }

    #[test]
    fn each_stranger_speaks_at_each_moment_of_the_encounter() {
        let check = [Moment::Hail, Moment::Papers, Moment::Bargain, Moment::Fled];
        let expected = [
            (Speaker::Officer(Officer::Honest), check),
            (Speaker::Officer(Officer::Corrupt), check),
            (Speaker::Officer(Officer::Impostor), check),
            (
                Speaker::Bandit,
                [Moment::Destination, Moment::Fare, Moment::SecondBike, Moment::Rerouted],
            ),
            (
                Speaker::Runaway,
                [Moment::LooksAround, Moment::Jumps, Moment::Chased, Moment::Caught],
            ),
        ];
        for (stranger, (who, moments)) in STRANGERS.iter().zip(expected) {
            assert_eq!(stranger.who, who);
            let actual: Vec<Moment> = stranger.jokes.iter().map(|joke| joke.moment).collect();
            assert_eq!(actual, moments, "{who:?}");
        }
    }

    #[test]
    fn lines_fit_on_a_ride() {
        for line in lines() {
            for language in Language::ALL {
                let text = line.in_language(language);
                assert!(!text.trim().is_empty());
                assert!(text.chars().count() <= 60, "{text}");
            }
        }
    }

    #[test]
    fn no_line_is_used_twice_even_by_a_passenger() {
        let mut seen = HashSet::new();
        for line in PASSENGERS.iter().flat_map(Passenger::lines).chain(lines()) {
            for language in Language::ALL {
                let text = line.in_language(language);
                assert!(seen.insert(text), "duplicate line: {text}");
            }
        }
    }

    /// Compares the two fields of a line, so a short line without a marker still passes.
    #[test]
    fn no_line_has_its_two_languages_swapped() {
        for line in lines() {
            let right =
                marker_score(line.fr, FRENCH_MARKERS) + marker_score(line.en, ENGLISH_MARKERS);
            let swapped =
                marker_score(line.en, FRENCH_MARKERS) + marker_score(line.fr, ENGLISH_MARKERS);
            assert!(right > swapped, "{} / {}", line.fr, line.en);
        }
    }

    #[test]
    fn only_the_words_waiting_for_confirmation_are_unsure() {
        for line in lines() {
            let waits = ["gombo", "njoh", "wanda"].iter().any(|word| line.fr.contains(word));
            assert_eq!(line.unsure, waits, "{}", line.fr);
        }
    }

    /// Officers come from several forces, and a line must fit them all.
    #[test]
    fn no_line_names_a_force() {
        const FORCES: [&str; 6] = ["gendarme", "municipal", "commissariat", "esir", "gmi", "bir"];
        for line in lines() {
            for language in Language::ALL {
                let text = line.in_language(language).to_lowercase();
                let mut words = text.split(|c: char| !c.is_alphabetic());
                assert!(!words.any(|word| FORCES.iter().any(|f| word.starts_with(f))), "{text}");
            }
        }
    }

    /// Every amount is in `data/tariffs.toml`, so no line may state one.
    #[test]
    fn no_line_states_an_amount() {
        for line in lines() {
            for language in Language::ALL {
                let text = line.in_language(language);
                assert!(!text.contains(|c: char| c.is_ascii_digit()), "{text}");
            }
        }
    }
}
