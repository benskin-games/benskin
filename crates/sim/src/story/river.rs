//! Lines around the fish that speaks: a former minister who swims in the rivers. He makes fun of what a
//! crook in a high office says and does. No line points to a real person, party or country.

use super::{Joke, Line, Moment};

const fn line(fr: &'static str, en: &'static str) -> Line {
    Line { fr, en, unsure: false }
}

const fn joke(moment: Moment, versions: [Line; 3]) -> Joke {
    Joke { moment, versions }
}

/// What the fish says.
pub const MINISTER: &[Joke] = &[
    joke(
        Moment::FishCalls,
        [
            line(
                "Jeune homme ! Approchez, je suis l'ami du peuple.",
                "Young man! Come closer, I'm a friend of the people.",
            ),
            line(
                "Un ancien ministre vous salue. N'ayez pas peur, venez.",
                "A former minister greets you. Don't be shy, come.",
            ),
            line(
                "Psst, champion ! J'ai un grand projet pour la jeunesse.",
                "Psst, champion! I have a grand project for the youth.",
            ),
        ],
    ),
    joke(
        Moment::FishExcuses,
        [
            line(
                "Non mais c'était pour ma famille et mes enfants !",
                "Come on, it was for my family and my children!",
            ),
            line(
                "L'argent ne fait pas le bonheur. Je vous ai soulagé.",
                "Money can't buy happiness. I took a weight off you.",
            ),
            line(
                "C'était un emprunt d'État ! Venez, je rembourse.",
                "That was a state loan! Come here, I'll pay it back.",
            ),
        ],
    ),
    joke(
        Moment::FishExcuses,
        [
            line(
                "L'enquête m'a blanchi. C'est moi qui l'ai menée.",
                "The inquiry cleared me. I led it myself.",
            ),
            line(
                "J'ai changé ! Maintenant je vole... non, je sers.",
                "I've changed! Now I steal... I mean, I serve.",
            ),
            line(
                "Votre argent est à l'étranger. Il vous salue bien.",
                "Your money lives abroad now. It sends its regards.",
            ),
        ],
    ),
    joke(
        Moment::FishPromises,
        [
            line(
                "Mes chers compatriotes ! Cet argent bâtira un pont !",
                "My dear compatriots! This money will build a bridge!",
            ),
            line(
                "Ici, un barrage ! La lumière pour tous ! Votre part ?",
                "Here, a dam! Light for everyone! And your share?",
            ),
            line(
                "Une petite avance, et demain votre route est goudronnée.",
                "A small advance, and tomorrow your road is tarred.",
            ),
        ],
    ),
    joke(
        Moment::FishLies,
        [
            line(
                "J'ai un secret pour vous. Mais revenez avec du cash.",
                "I have a secret for you. But come back with cash.",
            ),
            line(
                "Un trésor dort ici. Sans cash, le dossier n'avance pas.",
                "A treasure sleeps here. Without cash, the file is stuck.",
            ),
            line(
                "Poches vides ? Mon secret attend quelqu'un de sérieux.",
                "Empty pockets? My secret is for serious people.",
            ),
        ],
    ),
    joke(
        Moment::FishInsults,
        [
            line(
                "Merci, gros mouton ! Le budget est voté !",
                "Thank you, you big sheep! The budget is approved!",
            ),
            line(
                "Pauvre type ! Va te plaindre au ministère, c'est moi !",
                "You clown! Complain to the ministry: that's me!",
            ),
            line(
                "Imbécile ! Même les crevettes ne me croient plus !",
                "You fool! Even the shrimps don't believe me any more!",
            ),
        ],
    ),
    joke(
        Moment::FishPleads,
        [
            line(
                "Lâchez-moi ! Vous ne savez pas qui je suis !",
                "Let go of me! You don't know who I am!",
            ),
            line(
                "Attendez, on peut s'arranger ! J'ai des relations !",
                "Wait, we can arrange this! I know people!",
            ),
            line(
                "J'ai l'immunité ! On ne cuit pas une Excellence !",
                "I have immunity! You can't cook an Excellency!",
            ),
        ],
    ),
];

/// What the client says who fishes, and has a score to settle with him.
pub const FISHERMAN: &[Joke] = &[
    joke(
        Moment::Boarding,
        [
            line(
                "Toi aussi, il t'a eu ? Longe le fleuve, on va le prendre.",
                "He got you too? Follow the river, we'll catch him.",
            ),
            line(
                "Passe par le fleuve. J'ai un compte à régler là-bas.",
                "Go along the river. I have a score to settle there.",
            ),
            line(
                "Suis l'eau, mon frère. Ce soir je mange un ministre.",
                "Follow the water, my brother. Tonight I eat a minister.",
            ),
        ],
    ),
    joke(
        Moment::Bump,
        [
            line("Doucement, je ne suis pas un sac de poissons !", "Easy, I'm not a bag of fish!"),
            line("Même ma pirogue secoue moins que ça !", "Even my canoe shakes less than this!"),
            line("Tu conduis ou tu rames ?", "Are you riding this thing or rowing it?"),
        ],
    ),
    joke(
        Moment::Paying,
        [
            line(
                "Tiens. Et ne donne jamais ça à un poisson !",
                "Here. And never hand this to a fish!",
            ),
            line(
                "Moi, je paie. Je ne suis pas dans la politique.",
                "Me, I pay. I'm not in politics.",
            ),
            line(
                "Ça sent le poisson, mais c'est du vrai argent.",
                "It smells of fish, but it's real money.",
            ),
        ],
    ),
    joke(
        Moment::CatchesTheFish,
        [
            line(
                "Je te tiens ! Ce soir, Excellence, c'est le bouillon !",
                "Got you! Tonight, Excellency, you are the soup!",
            ),
            line(
                "Ton argent ? Il l'a mangé. Et moi, je mange le poisson !",
                "Your money? He ate it. And I'm eating the fish!",
            ),
            line(
                "Merci pour la course ! Toi, garde le seum.",
                "Thanks for the ride! You can keep the bitterness.",
            ),
        ],
    ),
];

/// What people tell who fish on the banks.
pub const ANGLER: &[Joke] = &[
    joke(
        Moment::TellsOfTheFish,
        [
            line(
                "Ici, un poisson parle bien. Trop bien. Garde ton cash.",
                "A fish here talks well. Too well. Mind your cash.",
            ),
            line(
                "Il m'a promis un port. J'attends encore, avec ma ligne.",
                "He promised me a harbour. I'm still here with my line.",
            ),
            line(
                "Plus tu longes l'eau, plus il te remarque.",
                "The more you follow the water, the more he notices you.",
            ),
        ],
    ),
    joke(
        Moment::TellsOfTheFish,
        [
            line(
                "Viens avec un pêcheur, et il fera moins le malin.",
                "Come with a fisherman, and he won't act so smart.",
            ),
            line(
                "Mets ton argent sur le téléphone avant de longer l'eau.",
                "Put your money on the phone before you ride down here.",
            ),
            line("Ce poisson-là ne mord pas. Il signe.", "That fish doesn't bite. He signs."),
        ],
    ),
    SOUP,
];

/// What other riders tell.
pub const RIDER: &[Joke] = &[
    joke(
        Moment::TellsOfTheFish,
        [
            line(
                "Mon frère, un poisson m'a parlé au fleuve. Je te jure !",
                "My brother, a fish talked to me at the river. I swear!",
            ),
            line(
                "Le gars du fleuve porte une veste. C'est un poisson !",
                "The guy in the river wears a suit. He's a fish!",
            ),
            line(
                "Longe souvent le fleuve, tu verras un grand type nager.",
                "Ride by the river often, you'll see a big man swim.",
            ),
        ],
    ),
    SOUP,
];

/// What clients tell on the way.
pub const CLIENT: &[Joke] = &[
    joke(
        Moment::TellsOfTheFish,
        [
            line(
                "On dit qu'un ancien ministre nage dans le fleuve.",
                "They say a former minister swims in the river.",
            ),
            line(
                "Ma voisine a prêté de l'argent à un poisson. Adieu !",
                "My neighbour lent money to a fish. Goodbye, money!",
            ),
            line(
                "On m'a parlé d'un poisson en cravate. Et tu ris ?",
                "They told me of a fish in a tie. And you laugh?",
            ),
        ],
    ),
    SOUP,
];

/// What everyone tells once he is cooked.
const SOUP: Joke = joke(
    Moment::TellsOfTheSoup,
    [
        line(
            "Le poisson ministre ? Fini en bouillon, paraît-il.",
            "The minister fish? He ended up as soup, they say.",
        ),
        line(
            "Depuis qu'on l'a cuit, le fleuve est bien calme.",
            "Since they cooked him, the river is so quiet.",
        ),
        line(
            "Il promettait la lune. Il était bon avec du piment.",
            "He promised the moon. He was good with hot pepper.",
        ),
    ],
);

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::story::{
        Language, PASSENGERS, Passenger, bites,
        strangers::{STRANGERS, Stranger},
        tests::{ENGLISH_MARKERS, FRENCH_MARKERS, REAL, marker_score},
    };

    /// Everything around the fish, once.
    fn lines() -> impl Iterator<Item = &'static Line> {
        let own = [MINISTER, FISHERMAN, ANGLER, &RIDER[..1], &CLIENT[..1]].into_iter().flatten();
        own.flat_map(|joke| &joke.versions)
    }

    #[test]
    fn everyone_has_a_line_for_each_of_their_moments() {
        let has = |jokes: &[Joke], moment| jokes.iter().any(|joke| joke.moment == moment);
        for moment in [
            Moment::FishCalls,
            Moment::FishExcuses,
            Moment::FishPromises,
            Moment::FishLies,
            Moment::FishInsults,
            Moment::FishPleads,
        ] {
            assert!(has(MINISTER, moment), "{moment:?}");
        }
        for jokes in [ANGLER, RIDER, CLIENT] {
            assert!(has(jokes, Moment::TellsOfTheFish) && has(jokes, Moment::TellsOfTheSoup));
        }
    }

    #[test]
    fn each_line_is_new_and_quick_to_read() {
        let passengers = PASSENGERS.iter().flat_map(Passenger::lines);
        let bitten = PASSENGERS.iter().flat_map(|it| bites::jokes_of(it.name));
        let others: Vec<_> = passengers
            .chain(STRANGERS.iter().flat_map(Stranger::lines))
            .chain(bitten.flat_map(|joke| &joke.versions))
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

    /// The satire is about what crooks do, and never about one of them.
    #[test]
    fn no_line_names_a_real_place_or_an_amount() {
        for words in lines().flat_map(|line| [line.fr, line.en]) {
            assert!(!words.contains(|letter: char| letter.is_numeric()), "{words}");
            let small = words.to_lowercase();
            for word in small.split(|letter: char| !letter.is_alphabetic()) {
                assert!(!REAL.split_whitespace().any(|real| word.starts_with(real)), "{words}");
                assert!(!word.starts_with("camer"), "{words}");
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
