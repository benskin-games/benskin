//! The sizes of the text on the screen and the plate behind it, with the tests that keep both
//! readable in the sun.

use bevy::prelude::Color;

/// The smallest text, in logical pixels, as all sizes here. They come from `style/type.toml` of
/// `benskin-assets`.
pub(crate) const SMALL: f32 = 18.0;
/// A short line that matters more than the text around it.
pub(crate) const BODY: f32 = 24.0;
/// The name of a page.
pub(crate) const TITLE: f32 = 32.0;

/// How much a plate over the street hides of it. Its words then read even over a white sky.
pub(crate) const PLATE: f32 = 0.95;

/// `bike_red` in the palette, lighter, so that it shows on `charcoal`: something is broken. It is
/// for shapes, never for text.
pub(crate) const ALARM: Color = Color::srgb_u8(0xe8, 0x48, 0x3a);

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::*;
    use crate::view::{CHARCOAL, CREAM, RIPE_PLANTAIN};

    /// What WCAG asks for small text, at the level AA.
    const READABLE: f32 = 4.5;
    /// What it asks for a shape.
    const VISIBLE: f32 = 3.0;

    /// The WCAG contrast ratio: 1 for the same colour, 21 for black on white.
    fn contrast(one: LinearRgba, other: LinearRgba) -> f32 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    /// The WCAG relative luminance: 0 for black, 1 for white.
    fn luminance(color: LinearRgba) -> f32 {
        0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue
    }

    #[test]
    fn the_contrast_matches_the_examples_of_wcag() {
        assert!((contrast(LinearRgba::BLACK, LinearRgba::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(LinearRgba::WHITE, LinearRgba::WHITE) - 1.0).abs() < 0.01);
    }

    /// White is the worst street that a plate can cover.
    #[test]
    fn every_colour_of_text_reads_on_a_plate_over_white() {
        let charcoal = CHARCOAL.to_linear();
        let plate = charcoal * PLATE + LinearRgba::WHITE * (1.0 - PLATE);
        for text in [CREAM, RIPE_PLANTAIN] {
            let reached = contrast(text.to_linear(), plate);
            assert!(reached >= READABLE, "{text:?} reaches {reached}");
        }
        // The drawing of the bike lies on a plate that hides all of the street.
        assert!(contrast(ALARM.to_linear(), charcoal) >= VISIBLE);
        // The words of a button that is filled with yellow.
        assert!(contrast(charcoal, RIPE_PLANTAIN.to_linear()) >= READABLE);
    }
}
