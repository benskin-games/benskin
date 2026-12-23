//! The look of the interface: its colours, its type and its words, in French and English.
//!
//! The screen stays almost empty while the player rides, and no menu exists yet: the quality
//! tier, the thumbs and the language change on a key today. This module holds what those menus
//! and the signs above the clients share, and the tests that keep it readable in the sun on a
//! small screen.

use benskin_sim::{quality::Quality, story::Language};
use bevy::prelude::*;

use crate::view::{CHARCOAL, CREAM, RIPE_PLANTAIN};

/// The smallest text, in logical pixels. Below this, a short line is hard to read in the sun on
/// a small screen.
pub const SMALL: f32 = 18.0;
/// The text of a sentence, in logical pixels.
pub const BODY: f32 = 24.0;
/// A title, in logical pixels.
pub const TITLE: f32 = 32.0;

/// The narrowest screen the words must fit, in logical pixels: a small phone held upright.
pub const NARROWEST: f32 = 320.0;

/// Words on a plate: cream on charcoal.
pub const WORDS: (Color, Color) = (CREAM, CHARCOAL);
/// A warning on a plate: ripe plantain on charcoal.
pub const WARNING: (Color, Color) = (RIPE_PLANTAIN, CHARCOAL);

/// The WCAG contrast ratio between two colours: 1 for the same colour, 21 for black on white.
/// Text needs 4.5 for the AA level, and 3 for large text or a shape.
#[must_use]
pub fn contrast(one: Color, other: Color) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    let (light, dark) = if one > other { (one, other) } else { (other, one) };
    (light + 0.05) / (dark + 0.05)
}

/// The WCAG relative luminance of a colour: 0 for black, 1 for white.
fn luminance(color: Color) -> f32 {
    let [red, green, blue, _] = color.to_srgba().to_f32_array();
    let channel = |value: f32| {
        if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue)
}

/// A short word or sentence of the interface, in both languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// The lowest quality tier.
    QualityLow,
    /// The middle quality tier.
    QualityMedium,
    /// The highest quality tier.
    QualityHigh,
    /// F2 swapped what the two thumbs do.
    ThumbsSwapped,
    /// The interface now speaks French.
    LanguageFrench,
    /// The interface now speaks English.
    LanguageEnglish,
}

impl Label {
    /// Every label, for the tests.
    pub const ALL: [Self; 6] = [
        Self::QualityLow,
        Self::QualityMedium,
        Self::QualityHigh,
        Self::ThumbsSwapped,
        Self::LanguageFrench,
        Self::LanguageEnglish,
    ];

    /// The label of a quality tier.
    #[must_use]
    pub fn quality(quality: Quality) -> Self {
        match quality {
            Quality::Low => Self::QualityLow,
            Quality::Medium => Self::QualityMedium,
            Quality::High => Self::QualityHigh,
        }
    }

    /// The label in one language.
    #[must_use]
    pub fn text(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::QualityLow, Language::Fr) => "Qualité : basse",
            (Self::QualityLow, Language::En) => "Quality: low",
            (Self::QualityMedium, Language::Fr) => "Qualité : moyenne",
            (Self::QualityMedium, Language::En) => "Quality: medium",
            (Self::QualityHigh, Language::Fr) => "Qualité : haute",
            (Self::QualityHigh, Language::En) => "Quality: high",
            (Self::ThumbsSwapped, Language::Fr) => "Pouces échangés",
            (Self::ThumbsSwapped, Language::En) => "Thumbs swapped",
            (Self::LanguageFrench, Language::Fr) => "Langue : français",
            (Self::LanguageFrench, Language::En) => "Language: French",
            (Self::LanguageEnglish, Language::Fr) => "Langue : anglais",
            (Self::LanguageEnglish, Language::En) => "Language: English",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The share of the text size that one character of the font takes, rounded up: the default
    /// font is fixed-width, at about 0.6 of its size.
    const CHARACTER: f32 = 0.62;

    /// The longest label, in characters, that fits on the narrowest screen.
    fn longest_fitting() -> usize {
        // A margin of a few pixels on each side keeps the words away from the edges.
        let room = NARROWEST - 32.0;
        (room / (CHARACTER * BODY)) as usize
    }

    #[test]
    fn the_contrast_ratio_matches_the_wcag_examples() {
        assert!(contrast(Color::BLACK, Color::WHITE) > 20.9);
        assert!((contrast(Color::WHITE, Color::WHITE) - 1.0).abs() < 0.001);
        assert!((contrast(Color::BLACK, Color::BLACK) - 1.0).abs() < 0.001);
    }

    #[test]
    fn the_words_pass_the_aaa_level_and_the_warnings_the_aa_level() {
        let (words, paper) = WORDS;
        assert!(contrast(words, paper) >= 7.0, "{}", contrast(words, paper));
        let (warning, paper) = WARNING;
        assert!(contrast(warning, paper) >= 4.5, "{}", contrast(warning, paper));
    }

    #[test]
    fn the_type_grows_from_the_smallest_readable_size() {
        let sizes = [SMALL, BODY, TITLE];
        assert!(sizes[0] >= 18.0);
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn every_label_fits_on_the_narrowest_screen() {
        for label in Label::ALL {
            for language in Language::ALL {
                let text = label.text(language);
                assert!(!text.is_empty(), "{label:?}");
                assert!(
                    text.chars().count() <= longest_fitting(),
                    "{text} is longer than {} characters",
                    longest_fitting()
                );
            }
        }
    }

    #[test]
    fn every_label_reads_in_both_languages() {
        for label in Label::ALL {
            let [french, english] = Language::ALL.map(|language| label.text(language));
            assert_ne!(french, english, "{label:?} says the same in both languages");
        }
    }
}
