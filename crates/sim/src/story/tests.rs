use std::collections::HashSet;

use super::{
    strangers::{STRANGERS, Stranger},
    *,
};
use crate::region::Region;

mod villages;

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

/// Real towns, quarters and peoples of Cameroon, in small letters. A player from a place that the game
/// leaves out must not feel forgotten, so it names none: see `docs/reference/names.md`.
pub(super) const REAL: &str = "akwa bafoussam bamenda bamil bamoun bassa bastos bonanjo buea deido douala duala ewondo \
    foulb garoua haoussa hausa kribi limbe maroua mbouda mokolo nkongsamba sawa yaound";

#[test]
fn nobody_names_a_real_town_or_people() {
    let passengers = PASSENGERS.iter().flat_map(Passenger::lines);
    let strangers = STRANGERS.iter().flat_map(Stranger::lines);
    let lines = passengers.chain(strangers).flat_map(|line| [line.fr, line.en]);
    let towns = Region::ALL.into_iter().filter_map(Region::name);
    for words in lines.chain(towns) {
        let small = words.to_lowercase();
        for word in small.split(|letter: char| !letter.is_alphabetic()) {
            assert!(!REAL.split_whitespace().any(|real| word.starts_with(real)), "{words}");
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
                assert!(text.chars().count() <= 60, "{} ({language:?}): {text}", passenger.name);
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
    ("Mami Ngo", "1b", Moment::Boarding, "Aide-moi à monter, mon fils, on est de la famille noor."),
    ("Mami Ngo", "1c", Moment::Boarding, "Tu ne sais pas mais je t'ai vu naître hein !"),
    ("Mami Ngo", "2a", Moment::Traffic, "Look, c'est la sœur de ta voisine, non ?"),
    ("Mami Ngo", "2b", Moment::Traffic, "Bonjour madame ! ... Tu ne la connais pas ?"),
    ("Mami Ngo", "2c", Moment::Traffic, "Tout Big Wata me doit un bonjour."),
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
    ("Papa Émile", "2b", Moment::Traffic, "Big Wata était plus petite, et plus lente."),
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
    "the", "an", "you", "your", "i", "it", "is", "are", "was", "were", "be", "been", "my", "we",
    "our", "us", "he", "she", "her", "his", "they", "them", "and", "or", "but", "to", "of", "in",
    "at", "for", "with", "this", "that", "these", "those", "never", "just", "even", "when", "what",
    "who", "where", "why", "how", "not", "so", "there", "here", "don't", "doesn't", "didn't", "go",
    "get", "let", "keep", "look", "hurry", "check", "easy", "quick", "careful", "know", "said",
    "says", "think", "move", "moves", "starts", "start", "winning", "paid", "pay", "climb", "wait",
    "every", "one", "more", "less", "than", "about", "again", "already", "way", "back", "since",
    "before", "after", "over", "under", "out", "up", "down", "off", "own", "same", "other", "too",
    "very", "no", "yes", "ok", "sir", "madam", "hello", "okay", "i'm", "i'll", "i've", "we're",
    "it's", "let's",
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
