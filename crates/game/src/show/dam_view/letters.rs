//! Letters that somebody painted by hand with a flat brush: each one is a few straight strokes.

use bevy::prelude::*;

use crate::soup::Soup;

/// A capital is this many steps high. Its corners are on whole steps.
const HIGH: f32 = 6.0;
/// How thick the brush is, and the room between two letters and between two words, in steps.
const BRUSH: f32 = 0.95;
const APART: f32 = 1.9;
const SPACE: f32 = 2.4;

/// The strokes of a letter. Each one is a line through corners `xy`, up from the lower left corner.
/// Nothing for a letter that no sign needs yet.
fn strokes(letter: char) -> &'static [&'static [u8]] {
    match letter {
        '0' => &[b"10304145361605011000"],
        '1' => &[b"052620"],
        '2' => &[b"05163645440040"],
        '3' => &[b"051636454433413010", b"0110", b"133344"],
        '4' => &[b"30360242"],
        '5' => &[b"46060333424130100001"],
        '6' => &[b"3616050110304142330302"],
        '7' => &[b"064610"],
        '8' => &[b"1303051636454433130201103041423313"],
        '9' => &[b"103041453616050413334344"],
        'A' => &[b"002640", b"1232"],
        'B' => &[b"0006364544330333424130000"],
        'D' => &[b"00062644422000"],
        'E' => &[b"46060040", b"0333"],
        'F' => &[b"460600", b"0333"],
        'I' => &[b"0006"],
        'J' => &[b"36311001"],
        'K' => &[b"0006", b"4602", b"1340"],
        'N' => &[b"00064046"],
        'O' => &[b"1030414536160501103"],
        'R' => &[b"0006364544330333", b"2340"],
        'S' => &[b"4536160504134241301001"],
        'T' => &[b"0646", b"2620"],
        'U' => &[b"060110304146"],
        'V' => &[b"062046"],
        'W' => &[b"0610243046"],
        'X' => &[b"0046", b"0640"],
        'Y' => &[b"062346", b"2320"],
        'Ô' => &[b"1030414536160501103", b"172837"],
        ':' => &[b"0102", b"0405"],
        _ => &[],
    }
}

fn corners(stroke: &[u8]) -> impl Iterator<Item = Vec2> + '_ {
    let step = |digit: u8| f32::from(digit.saturating_sub(b'0'));
    stroke.chunks_exact(2).map(move |two| Vec2::new(step(two[0]), step(two[1])))
}

/// How wide a letter is, in steps.
fn width(letter: char) -> f32 {
    let corners = strokes(letter).iter().flat_map(|stroke| corners(stroke));
    corners.map(|corner| corner.x).fold(0.0, f32::max)
}

/// One stroke of the brush between two places, seen from `z`.
pub(super) fn stroke(soup: &mut Soup, (from, to): (Vec2, Vec2), thick: f32, color: [f32; 4]) {
    let ahead = (to - from).normalize_or(Vec2::X) * thick / 2.0;
    let aside = ahead.perp();
    let (from, to) = (from - ahead * 0.8, to + ahead * 0.8);
    let [a, b, c, d] =
        [from - aside, to - aside, to + aside, from + aside].map(|it| it.extend(0.0));
    soup.add(&Soup::flat([([a, b, c], color), ([a, c, d], color)]), Transform::IDENTITY);
}

/// One line of capitals.
pub(super) struct Line<'a> {
    pub(super) text: &'a str,
    /// The middle of its lower edge.
    pub(super) at: Vec2,
    /// How high its capitals are.
    pub(super) high: f32,
    pub(super) color: [f32; 4],
}

impl Line<'_> {
    /// Paints it, and says how wide it is.
    pub(super) fn paint(&self, soup: &mut Soup) -> f32 {
        let step = self.high / HIGH;
        let mut ends = 0.0;
        let mut places = Vec::new();
        for letter in self.text.chars() {
            if letter == ' ' {
                ends += SPACE;
                continue;
            }
            places.push((letter, ends));
            ends += width(letter) + APART;
        }
        let wide = (ends - APART).max(0.0) * step;
        for (letter, left) in places {
            let on_sign =
                |corner: Vec2| self.at + (corner + Vec2::X * left) * step - Vec2::X * wide / 2.0;
            for line in strokes(letter) {
                let corners: Vec<Vec2> = corners(line).map(on_sign).collect();
                for two in corners.windows(2) {
                    stroke(soup, (two[0], two[1]), BRUSH * step, self.color);
                }
            }
        }
        wide
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stroke_goes_through_whole_corners() {
        for letter in "0123456789ABDEFIJKNORSTUVWXYÔ:".chars() {
            assert!(!strokes(letter).is_empty(), "{letter}");
            for stroke in strokes(letter) {
                assert!(stroke.len() >= 4 && stroke.len() % 2 == 0, "{letter}");
                assert!(corners(stroke).all(|it| it.x <= 4.0 && it.y <= 8.0), "{letter}");
            }
        }
    }
}
