//! The keys that the player can choose, and their names.

use benskin_sim::story::Language;
use bevy::{input::keyboard::Key, prelude::*};

use crate::settings_page::in_language;

/// Each key that types a sign, with the sign of an American keyboard.
const TYPES: [(KeyCode, char); 48] = {
    use KeyCode::*;
    [
        (KeyA, 'A'),
        (KeyB, 'B'),
        (KeyC, 'C'),
        (KeyD, 'D'),
        (KeyE, 'E'),
        (KeyF, 'F'),
        (KeyG, 'G'),
        (KeyH, 'H'),
        (KeyI, 'I'),
        (KeyJ, 'J'),
        (KeyK, 'K'),
        (KeyL, 'L'),
        (KeyM, 'M'),
        (KeyN, 'N'),
        (KeyO, 'O'),
        (KeyP, 'P'),
        (KeyQ, 'Q'),
        (KeyR, 'R'),
        (KeyS, 'S'),
        (KeyT, 'T'),
        (KeyU, 'U'),
        (KeyV, 'V'),
        (KeyW, 'W'),
        (KeyX, 'X'),
        (KeyY, 'Y'),
        (KeyZ, 'Z'),
        (Digit0, '0'),
        (Digit1, '1'),
        (Digit2, '2'),
        (Digit3, '3'),
        (Digit4, '4'),
        (Digit5, '5'),
        (Digit6, '6'),
        (Digit7, '7'),
        (Digit8, '8'),
        (Digit9, '9'),
        (Backquote, '`'),
        (Backslash, '\\'),
        (BracketLeft, '['),
        (BracketRight, ']'),
        (Comma, ','),
        (Equal, '='),
        (IntlBackslash, '<'),
        (Minus, '-'),
        (Period, '.'),
        (Quote, '\''),
        (Semicolon, ';'),
        (Slash, '/'),
    ]
};

/// Every other key, with its French and its English name.
const NAMED: [(KeyCode, &str, &str); 32] = {
    use KeyCode::*;
    [
        (ArrowUp, "↑", "↑"),
        (ArrowDown, "↓", "↓"),
        (ArrowLeft, "←", "←"),
        (ArrowRight, "→", "→"),
        (Space, "Espace", "Space"),
        (Enter, "Entrée", "Enter"),
        (Tab, "Tab", "Tab"),
        (Backspace, "Retour", "Backspace"),
        (ShiftLeft, "Maj gauche", "Left Shift"),
        (ShiftRight, "Maj droite", "Right Shift"),
        (CapsLock, "Verr. Maj", "Caps Lock"),
        (Insert, "Inser", "Insert"),
        (Delete, "Suppr", "Delete"),
        (Home, "Début", "Home"),
        (End, "Fin", "End"),
        (PageUp, "Page haut", "Page Up"),
        (PageDown, "Page bas", "Page Down"),
        (Numpad0, "Pavé 0", "Pad 0"),
        (Numpad1, "Pavé 1", "Pad 1"),
        (Numpad2, "Pavé 2", "Pad 2"),
        (Numpad3, "Pavé 3", "Pad 3"),
        (Numpad4, "Pavé 4", "Pad 4"),
        (Numpad5, "Pavé 5", "Pad 5"),
        (Numpad6, "Pavé 6", "Pad 6"),
        (Numpad7, "Pavé 7", "Pad 7"),
        (Numpad8, "Pavé 8", "Pad 8"),
        (Numpad9, "Pavé 9", "Pad 9"),
        (NumpadAdd, "Pavé +", "Pad +"),
        (NumpadSubtract, "Pavé -", "Pad -"),
        (NumpadMultiply, "Pavé *", "Pad *"),
        (NumpadDivide, "Pavé /", "Pad /"),
        (NumpadDecimal, "Pavé .", "Pad ."),
    ]
};

/// The keys that a browser listens to itself: Ctrl with W would close the game.
const NOT_IN_A_BROWSER: [(KeyCode, &str, &str); 5] = [
    (KeyCode::ControlLeft, "Ctrl gauche", "Left Ctrl"),
    (KeyCode::ControlRight, "Ctrl droite", "Right Ctrl"),
    (KeyCode::AltLeft, "Alt", "Left Alt"),
    (KeyCode::AltRight, "Alt Gr", "Right Alt"),
    (KeyCode::NumpadEnter, "Pavé Entrée", "Pad Enter"),
];

fn named() -> impl Iterator<Item = &'static (KeyCode, &'static str, &'static str)> {
    let computers = if cfg!(target_arch = "wasm32") { &[][..] } else { &NOT_IN_A_BROWSER };
    NAMED.iter().chain(computers)
}

/// Every key that the player can choose.
pub(crate) fn choosable() -> impl Iterator<Item = KeyCode> {
    TYPES.iter().map(|(key, _)| *key).chain(named().map(|(key, ..)| *key))
}

/// The key with this name in the saved text: the one that Bevy gives it.
pub(super) fn from_saved(name: &str) -> Option<KeyCode> {
    choosable().find(|key| format!("{key:?}") == name)
}

/// The sign that the player reads on a key, when the game can write it.
pub(crate) fn typed_name(key: KeyCode, logical: &Key, shift: bool) -> Option<char> {
    let Key::Character(typed) = logical else { return None };
    let mut signs = typed.chars();
    let (sign, None) = (signs.next()?, signs.next()) else { return None };
    // With Shift, a key that is not a letter types its second sign.
    let known = sign.is_ascii_graphic() || ('À'..='ÿ').contains(&sign);
    let types = TYPES.iter().any(|(typing, _)| *typing == key);
    let sign = if sign == 'ß' { sign } else { sign.to_uppercase().next()? };
    (types && known && (sign.is_alphabetic() || !shift)).then_some(sign)
}

/// The name of a key: the sign that it types on the player's keyboard, when the game knows it.
pub(crate) fn key_name(key: KeyCode, typed: Option<char>, language: Language) -> String {
    let american = || TYPES.iter().find(|(typing, _)| *typing == key).map(|(_, sign)| *sign);
    if let Some(sign) = typed.or_else(american) {
        return sign.into();
    }
    let known = named().find(|(named, ..)| *named == key);
    known.map_or("?", |(_, french, english)| in_language(language, french, english)).into()
}
