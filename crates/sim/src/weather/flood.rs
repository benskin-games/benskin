//! How the rain of a day fills the rivers.

use super::Sky;

/// A torrential rain fills the rivers in so many seconds, and without it they are as before after so
/// many. An hour of the day lasts 120 s.
const FILLS_IN: f32 = 90.0;
const EMPTIES_IN: f32 = 270.0;
/// A rain this hard hardly fills the rivers, and one this hard fills them almost up to the top.
const LIGHT_AND_TORRENTIAL: (f32, f32) = (0.6, 0.85);

/// How full the rivers get in a rain this hard that never ends.
fn fills_up_to(rainfall: f32) -> f32 {
    let (light, torrential) = LIGHT_AND_TORRENTIAL;
    let hard = ((rainfall - light) / (torrential - light)).clamp(0.0, 1.0);
    0.4 * rainfall + 0.6 * hard
}

impl Sky {
    /// How full the rivers are at that second, from 0 for their usual level to 1 for a flood. They
    /// rise in a hard rain, and fall slowly after it.
    #[must_use]
    pub fn flood(&self, second: u32) -> f32 {
        if self.length.is_none() {
            // The rain has no beginning, or it has just ended.
            return self.spells.iter().map(|it| fills_up_to(it.rainfall)).fold(0.0, f32::max);
        }
        let ends = self.spells.iter().skip(1).map(|it| it.start).chain([u32::MAX]);
        let past = self.spells.iter().zip(ends).take_while(|(spell, _)| spell.start <= second);
        past.fold(0.0, |flood, (spell, end)| {
            let lasts = (end.min(second) - spell.start) as f32;
            let up_to = fills_up_to(spell.rainfall);
            if flood < up_to {
                (flood + lasts / FILLS_IN).min(up_to)
            } else {
                (flood - lasts / EMPTIES_IN).max(up_to)
            }
        })
    }
}
