//! The choice of a game at a start: go on with one, or begin a new one. A new player has nothing to
//! choose from, and never sees it.
//!
//! A new game takes a free place. When there is none, it takes the place of the game that the player
//! marked, after a question.

use benskin_sim::story::Language;
use bevy::prelude::*;

use super::{Page, PageInput, Press, controls::OnControls, in_language, input::drive};
use crate::{
    games::{self, GAMES, Games},
    money_plate::number,
    quality::AwaitingFirstChoice,
    savings::Savings,
    settings::{Spoken, beside},
};

mod layout;

use layout::{Screen, build, fit, mark, show};

/// What the player does in the choice of a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAsk {
    /// Marks this game, from 0.
    Mark(usize),
    /// Marks the next game, or the one before it.
    Beside {
        /// Whether it is the next one.
        forward: bool,
    },
    /// Goes on with the marked game, or begins one in a free place. While the page asks whether to
    /// lose a game, it keeps that game.
    Play,
    /// Begins a new game.
    New,
}

/// What the keyboard and the gamepads ask. `asks` tells whether one of these was pressed.
pub(super) fn ask_of_buttons(asks: impl Fn(&[KeyCode], &[GamepadButton]) -> bool) -> Option<Press> {
    use GamepadButton::{DPadLeft, DPadRight, Select, South, Start, West};
    use KeyCode::{ArrowLeft, ArrowRight, Enter, Escape, KeyA, KeyD, KeyN, Space};

    let table: [(&[KeyCode], &[GamepadButton], Press); 5] = [
        (&[Enter, Space], &[South, Start], Press::Game(GameAsk::Play)),
        (&[KeyN], &[West], Press::Game(GameAsk::New)),
        (&[ArrowRight, KeyD], &[DPadRight], Press::Game(GameAsk::Beside { forward: true })),
        (&[ArrowLeft, KeyA], &[DPadLeft], Press::Game(GameAsk::Beside { forward: false })),
        (&[Escape], &[Select], Press::Open),
    ];
    table.into_iter().find(|(keys, buttons, _)| asks(keys, buttons)).map(|(.., press)| press)
}

/// The games that the player chooses from.
#[derive(Resource, Debug, Clone, Default)]
struct Choice {
    games: [Option<Savings>; GAMES],
    marked: usize,
    /// The page asks whether the marked game may go away.
    replaces: bool,
}

/// What the game does after an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Open(usize),
    Begin(usize),
}

impl Choice {
    fn answer(&mut self, ask: GameAsk) -> Option<Next> {
        let replaces = std::mem::take(&mut self.replaces);
        match ask {
            GameAsk::Mark(game) => self.marked = game.min(GAMES - 1),
            GameAsk::Beside { forward } => {
                self.marked =
                    beside(&std::array::from_fn::<_, GAMES, _>(|it| it), self.marked, forward);
            }
            // The player keeps the game, and sees the choice again.
            GameAsk::Play if replaces => {}
            GameAsk::Play if self.games[self.marked].is_none() => {
                return Some(Next::Begin(self.marked));
            }
            GameAsk::Play => return Some(Next::Open(self.marked)),
            GameAsk::New if replaces => return Some(Next::Begin(self.marked)),
            GameAsk::New => {
                let is_free = |game: &usize| self.games[*game].is_none();
                let marked = Some(self.marked).filter(is_free);
                match marked.or_else(|| (0..GAMES).find(is_free)) {
                    Some(free) => return Some(Next::Begin(free)),
                    None => self.replaces = true,
                }
            }
        }
        None
    }
}

/// The words of the screen.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    Title,
    Name(usize),
    Day(usize),
    Money(usize),
    Bike(usize),
    Settings,
    New,
    Play,
}

impl Says {
    fn words(self, choice: &Choice, language: Language) -> String {
        let say = |french: &str, english: &str| match language {
            Language::Fr => french.to_string(),
            Language::En => english.to_string(),
        };
        let (marked, saved) = (choice.marked + 1, |game: usize| choice.games[game]);
        match self {
            Self::Title if choice.replaces => say(
                &format!("Effacer la partie {marked}\u{a0}?"),
                &format!("Delete game {marked}?"),
            ),
            Self::Title => "Benskin".into(),
            Self::Name(game) => say(&format!("Partie {}", game + 1), &format!("Game {}", game + 1)),
            Self::Day(game) => saved(game).map_or_else(
                || say("Vide", "Empty"),
                |saved| say(&format!("Jour {}", saved.day()), &format!("Day {}", saved.day())),
            ),
            Self::Money(game) => saved(game)
                .map(|saved| format!("{}\u{a0}FCFA", number(saved.money())))
                .unwrap_or_default(),
            Self::Bike(game) => match saved(game).map(Savings::broken_parts) {
                None => String::new(),
                Some(0) => say("Moto en bon état", "Bike is fine"),
                Some(1) => say("1 pièce cassée", "1 broken part"),
                Some(parts) => {
                    say(&format!("{parts} pièces cassées"), &format!("{parts} broken parts"))
                }
            },
            Self::Settings => in_language(language, "Tous les réglages", "All settings").into(),
            Self::New if choice.replaces => say("Oui, effacer", "Yes, delete it"),
            Self::New => say("Nouvelle partie", "New game"),
            Self::Play if choice.replaces => say("Non, la garder", "No, keep it"),
            Self::Play if saved(choice.marked).is_none() => say("Commencer", "Start"),
            Self::Play => say("Continuer", "Continue"),
        }
    }
}

/// Asks which game to play at each start, once the player has one.
pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Choice>()
            .add_systems(
                Startup,
                (ask, build.run_if(any_game)).chain().run_if(not(asks_for_a_tier)),
            )
            .add_systems(
                PreUpdate,
                answer.in_set(PageInput).after(drive).run_if(any_with_component::<Screen>),
            )
            .add_systems(
                Update,
                (fit, (mark, write), show).chain().run_if(any_with_component::<Screen>),
            );
    }
}

fn asks_for_a_tier(first: Option<Res<AwaitingFirstChoice>>) -> bool {
    first.is_some_and(|first| first.0)
}

fn any_game(page: Res<Page>) -> bool {
    page.shows_title()
}

fn ask(
    games: Res<Games>,
    mut choice: ResMut<Choice>,
    mut page: ResMut<Page>,
    mut clock: ResMut<Time<Virtual>>,
) {
    choice.games =
        std::array::from_fn(|game| games.savings(game).map(|text| Savings::from_text(&text)));
    choice.marked = games.current();
    if choice.games.iter().any(Option::is_some) {
        page.ask_for_a_game();
        clock.pause();
    }
}

fn answer(
    mut commands: Commands,
    mut presses: MessageReader<OnControls>,
    mut choice: ResMut<Choice>,
) {
    for OnControls(press) in presses.read() {
        let Press::Game(ask) = *press else { continue };
        if let Some(next) = choice.answer(ask) {
            commands.queue(move |world: &mut World| start(world, next));
            return;
        }
    }
}

/// Starts the ride in this game. When the device refuses a new game, the choice stays.
fn start(world: &mut World, next: Next) {
    match next {
        // The start has already read the game that was played last.
        Next::Open(game) if world.resource::<Games>().current() == game => {}
        Next::Open(game) => games::open(world, game),
        Next::Begin(game) => {
            if let Err(error) = games::begin(world, game) {
                warn!("no new game: {error}");
                return;
            }
        }
    }
    world.resource_mut::<Page>().close();
    // The finger on the button does not ride.
    world.resource_mut::<Page>().held = true;
    world.resource_mut::<Time<Virtual>>().unpause();
    let screens: Vec<_> = world.query_filtered::<Entity, With<Screen>>().iter(world).collect();
    for screen in screens {
        world.despawn(screen);
    }
}

fn write(spoken: Res<Spoken>, choice: Res<Choice>, mut texts: Query<(&Says, &mut Text)>) {
    for (says, mut text) in &mut texts {
        let words = says.words(&choice, spoken.0);
        if text.0 != words {
            text.0 = words;
        }
    }
}

#[cfg(test)]
mod tests;
