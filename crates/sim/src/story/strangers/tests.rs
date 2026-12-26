use std::collections::HashSet;

use super::*;
use crate::story::{
    Language, Moment, PASSENGERS, Passenger,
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
fn a_hundred_and_fifty_lines_in_each_language() {
    assert_eq!(lines().count(), 150);
}

#[test]
fn each_stranger_speaks_at_each_moment_of_the_encounter() {
    let check = [Moment::Hail, Moment::Papers, Moment::Bargain, Moment::Fled];
    let riders = [
        Moment::TakesTheClient,
        Moment::Undercuts,
        Moment::Slanders,
        Moment::QueueJumped,
        Moment::GreetsColleague,
        Moment::InsultsRival,
        Moment::WarnsOfCheck,
    ];
    let moves = [
        Moment::MovesHouse,
        Moment::LoadLeans,
        Moment::LoadFalls,
        Moment::LoadPickedUp,
        Moment::BringsAnAnimal,
        Moment::AnimalStruggles,
        Moment::AnimalFalls,
        Moment::AnimalPickedUp,
    ];
    let expected: [(Speaker, &[Moment]); 8] = [
        (Speaker::Officer(Officer::Honest), &check),
        (Speaker::Officer(Officer::Corrupt), &check),
        (Speaker::Officer(Officer::Impostor), &check),
        (
            Speaker::Bandit,
            &[Moment::Destination, Moment::Fare, Moment::SecondBike, Moment::Rerouted],
        ),
        (Speaker::Runaway, &[Moment::LooksAround, Moment::Jumps, Moment::Chased, Moment::Caught]),
        (Speaker::OtherRider, &riders),
        (
            Speaker::Owner,
            &[Moment::Trespasses, Moment::KnocksOver, Moment::LastWarning, Moment::WayClosed],
        ),
        (Speaker::Mover, &moves),
    ];
    for (stranger, (who, moments)) in STRANGERS.iter().zip(expected) {
        assert_eq!(stranger.who, who);
        let mut actual: Vec<Moment> = stranger.jokes.iter().map(|joke| joke.moment).collect();
        // The player meets riders and owners more often, so they have two jokes for each moment.
        let each = if matches!(who, Speaker::OtherRider | Speaker::Owner) { 2 } else { 1 };
        assert_eq!(actual.len(), each * moments.len());
        actual.dedup();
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
        let right = marker_score(line.fr, FRENCH_MARKERS) + marker_score(line.en, ENGLISH_MARKERS);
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
