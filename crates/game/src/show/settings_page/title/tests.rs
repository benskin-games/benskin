//! What each answer does to the games of the player.

use super::*;

fn choice(games: [bool; GAMES], marked: usize) -> Choice {
    let games = games.map(|exists| exists.then(Savings::default));
    Choice { games, marked, replaces: false }
}

#[test]
fn the_player_goes_on_with_the_marked_game() {
    let mut choice = choice([true, true, false], 0);
    assert_eq!(choice.answer(GameAsk::Beside { forward: true }), None);
    assert_eq!(choice.answer(GameAsk::Play), Some(Next::Open(1)));
    choice.answer(GameAsk::Mark(2));
    assert_eq!(choice.answer(GameAsk::Play), Some(Next::Begin(2)));
}

#[test]
fn a_new_game_takes_a_free_place() {
    assert_eq!(choice([true, false, false], 0).answer(GameAsk::New), Some(Next::Begin(1)));
    assert_eq!(choice([true, false, false], 2).answer(GameAsk::New), Some(Next::Begin(2)));
}

#[test]
fn a_game_only_goes_away_after_a_question() {
    let mut choice = choice([true; GAMES], 2);
    assert_eq!(choice.answer(GameAsk::New), None);
    assert_eq!(Says::Title.words(&choice, Language::En), "Delete game 3?");
    assert_eq!(choice.answer(GameAsk::Play), None, "the player keeps it");
    assert_eq!(choice.answer(GameAsk::New), None, "the page asks again");
    assert_eq!(choice.answer(GameAsk::Mark(1)), None);
    assert_eq!(choice.answer(GameAsk::New), None, "it is another game now");
    assert_eq!(choice.answer(GameAsk::New), Some(Next::Begin(1)));
}
