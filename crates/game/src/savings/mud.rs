//! The mud on the bike, as a line of the savings.

use benskin_sim::{dirt::Dirt, soil::Soil};

/// How much mud of each soil, in the order of `Soil::ALL`. It counts in large steps, so that a ride
/// through a puddle does not write a file for each drop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Mud([u8; Soil::ALL.len()]);

/// Steps from clean to covered.
const STEPS: f32 = 10.0;

impl Mud {
    pub(super) fn of(dirt: &Dirt) -> Self {
        Self(dirt.earth().map(|share| (share * STEPS).round() as u8))
    }

    pub(super) fn dirt(self) -> Dirt {
        Dirt::mixed(self.0.map(|steps| f32::from(steps) / STEPS))
    }

    /// The line of the savings. A clean bike has none.
    pub(super) fn to_text(self) -> String {
        if self == Self::default() {
            return String::new();
        }
        let steps = self.0.map(|it| it.to_string());
        format!("mud {}\n", steps.join(" "))
    }

    /// Reads what follows the first word. A damaged line means a clean bike.
    pub(super) fn from_text(text: &str) -> Self {
        let steps: Option<Vec<u8>> = text.split(' ').map(|it| it.parse().ok()).collect();
        steps.and_then(|it| it.try_into().ok()).map_or_else(Self::default, Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mud_comes_back_and_a_damaged_line_is_clean() {
        let mut dirt = Dirt::of(Soil::Laterite, 0.6);
        dirt.add(0.5, |soil| f32::from(u8::from(soil == Soil::PaleSand)));
        let mud = Mud::of(&dirt);
        let line = mud.to_text();
        let line = line.trim_end().strip_prefix("mud ").unwrap();
        assert_eq!(Mud::from_text(line), mud);
        assert!((mud.dirt().amount() - dirt.amount()).abs() < 0.1);
        for damaged in ["", "3", "3 a 1 0 0 0 0 0", "300 0 0 0 0 0 0 0"] {
            assert_eq!(Mud::from_text(damaged), Mud::default(), "{damaged}");
        }
        // Even an impossible line gives no more than a covered bike.
        let most = Mud::from_text("255 255 255 255 255 255 255 255").dirt().amount();
        assert!((most - 1.0).abs() < 1e-5);
    }
}
