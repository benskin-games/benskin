//! The lines of the overview, for each device.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::{
    bindings::{Action, Bindings, Column, Input, Side, fixed},
    settings_page::{Sheet, in_language},
    touch::Halves,
};

/// What it does, and what the player presses for it.
pub(super) type Line = (&'static str, Vec<String>);

/// Everything that the player can do with this device.
pub(super) fn lines(
    sheet: Sheet,
    bindings: &Bindings,
    halves: Halves,
    has_photo: bool,
    language: Language,
) -> Vec<Line> {
    let mut lines = match sheet {
        Sheet::Keys => keys(bindings, has_photo, language),
        Sheet::Gamepad => gamepad(bindings, has_photo, language),
        Sheet::Thumbs => thumbs(halves, language),
    };
    for (_, keys) in &mut lines {
        if keys.is_empty() {
            keys.push("–".into());
        }
    }
    lines
}

fn actions(has_photo: bool) -> impl Iterator<Item = Action> {
    Action::ALL.into_iter().filter(move |action| has_photo || *action != Action::Photo)
}

/// The lines of actions that are not in [`Action::ALL`]. The thumbs have [lines of their own](thumbs).
pub(super) fn others(
    sheet: Sheet,
    actions: &[Action],
    bindings: &Bindings,
    language: Language,
) -> Vec<Line> {
    let columns = match sheet {
        Sheet::Keys => &[Column::Key, Column::OtherKey][..],
        Sheet::Gamepad => &[Column::Pad],
        Sheet::Thumbs => return Vec::new(),
    };
    let lines = actions.iter().map(|&action| {
        let held = columns.iter().filter_map(|column| bindings.at(action, *column));
        let mut held: Vec<_> = held.map(|held| bindings.name(held, language)).collect();
        if held.is_empty() {
            held.push("–".into());
        }
        (action.name(language), held)
    });
    lines.collect()
}

fn keys(bindings: &Bindings, has_photo: bool, language: Language) -> Vec<Line> {
    let say = |french, english| in_language(language, french, english);
    let key = |key| bindings.name(Input::Key(key), language);
    let mut lines: Vec<Line> = actions(has_photo)
        .map(|action| {
            let held = [Column::Key, Column::OtherKey].map(|column| bindings.at(action, column));
            let held = held.into_iter().flatten().map(|held| bindings.name(held, language));
            let mut held: Vec<_> = held.collect();
            match action {
                Action::LookBack => held.push(say("Clic molette", "Middle click").into()),
                Action::Settings => held.push(say("Échap", "Escape").into()),
                _ => {}
            }
            (action.name(language), held)
        })
        .collect();
    // One line for all of these: the lowest phone has room for 20 lines.
    let tiers = [fixed::LOW_TIER, fixed::MEDIUM_TIER, fixed::HIGH_TIER].map(key).join(" ");
    lines.push((
        say("Regard, pouces, image", "Look, thumbs, picture"),
        [say("Clic, puis souris", "Click, then mouse"), "F1", "F2", "F3", "F4", &tiers]
            .map(String::from)
            .to_vec(),
    ));
    lines
}

fn gamepad(bindings: &Bindings, has_photo: bool, language: Language) -> Vec<Line> {
    let say = |french, english| in_language(language, french, english);
    let stick = |side| match side {
        Side::Left => say("Stick gauche", "Left stick"),
        Side::Right => say("Stick droit", "Right stick"),
    };
    let mut lines: Vec<Line> = actions(has_photo)
        .map(|action| {
            let held = bindings.at(action, Column::Pad);
            let mut held: Vec<_> =
                held.map(|held| bindings.name(held, language)).into_iter().collect();
            if action == Action::Settings {
                held.push("Start".into());
            }
            (action.name(language), held)
        })
        .collect();
    let looks = bindings.looks_with().map(|side| stick(side).into());
    lines.push((say("Regarder autour", "Look around"), looks.into_iter().collect()));
    lines
}

fn thumbs(halves: Halves, language: Language) -> Vec<Line> {
    let say = |french, english| in_language(language, french, english);
    let left = |of_left: [&'static str; 2], of_right: [&'static str; 2]| {
        let [french, english] = if halves.swapped { of_right } else { of_left };
        vec![say(french, english).to_string()]
    };
    let on_screen = || vec![say("À l’écran", "On the screen").to_string()];
    vec![
        (
            say("Tourner, marcher", "Steer, walk"),
            left(
                ["Glisser à gauche", "Slide on the left"],
                ["Glisser à droite", "Slide on the right"],
            ),
        ),
        (
            say("Klaxon", "Horn"),
            left(["Toucher à gauche", "Tap on the left"], ["Toucher à droite", "Tap on the right"]),
        ),
        (
            say("Accélérer", "Accelerate"),
            left(["Tenir à droite", "Hold on the right"], ["Tenir à gauche", "Hold on the left"]),
        ),
        (
            say("Freiner, reculer", "Brake, reverse"),
            left(
                ["À droite, vers le bas", "Right thumb down"],
                ["À gauche, vers le bas", "Left thumb down"],
            ),
        ),
        (
            say("Échanger les pouces", "Swap the thumbs"),
            vec![say("Pincer, à l’arrêt", "Pinch, stopped").into()],
        ),
        (say("Carte", "Map"), vec![say("Toucher la carte", "Touch the map").into()]),
        (Action::Turbo.name(language), on_screen()),
        (
            Action::Stand.name(language),
            vec![say("Tout seul, en l’air", "By himself, in the air").into()],
        ),
        (Action::Lamp.name(language), on_screen()),
        (Action::Kick.name(language), on_screen()),
        (Action::ChangeSeat.name(language), on_screen()),
        (Action::Mend.name(language), on_screen()),
        (Action::Guard.name(language), on_screen()),
        (Action::Sleep.name(language), on_screen()),
        (Action::Settings.name(language), on_screen()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All that the sheet says, in French.
    fn said(sheet: Sheet, bindings: &Bindings, halves: Halves) -> Vec<Line> {
        lines(sheet, bindings, halves, true, Language::Fr)
    }

    fn keys_for(lines: &[Line], name: &str) -> Vec<String> {
        let line = lines.iter().find(|(its, _)| *its == name);
        line.map(|(_, keys)| keys.clone()).unwrap_or_default()
    }

    #[test]
    fn each_sheet_says_every_action_once() {
        for sheet in [Sheet::Keys, Sheet::Gamepad] {
            let lines = said(sheet, &Bindings::default(), Halves::default());
            for action in Action::ALL {
                let name = action.name(Language::Fr);
                assert_eq!(lines.iter().filter(|(its, _)| *its == name).count(), 1, "{name}");
            }
            assert!(lines.len() <= 20, "the lowest phone has room for 10 lines in 2 columns");
        }
    }

    #[test]
    fn it_shows_what_the_player_chose() {
        let mut bindings = Bindings::default();
        bindings.put(Action::Horn, Column::Key, Input::Key(KeyCode::KeyB));
        bindings.learn(KeyCode::KeyW, 'Z');
        let lines = said(Sheet::Keys, &bindings, Halves::default());
        assert_eq!(keys_for(&lines, "Klaxon"), ["B"]);
        assert_eq!(keys_for(&lines, "Accélérer"), ["↑", "Z"]);
    }

    #[test]
    fn the_thumbs_follow_the_halves_that_the_player_swapped() {
        let held = |swapped| {
            let lines = said(Sheet::Thumbs, &Bindings::default(), Halves { swapped });
            keys_for(&lines, "Accélérer")
        };
        assert_eq!(
            (held(false), held(true)),
            (vec!["Tenir à droite".into()], vec!["Tenir à gauche".into()])
        );
    }
}
