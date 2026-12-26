//! One network out of those of a map and of the maps behind its gates.

use super::{Cable, End, Network, Pole, high::Pylon};
use crate::country::Laid;

impl Network {
    /// Adds the poles of a map that lies like this which show, in their order, and the cables between
    /// them. The high voltage shows from much farther away, so all of it comes.
    pub(super) fn add(&mut self, other: &Self, laid: Laid, shows: impl Fn((f32, f32)) -> bool) {
        let mut numbers = vec![None; other.poles.len()];
        for (number, pole) in numbers.iter_mut().zip(&other.poles).filter(|it| shows(it.1.at)) {
            *number = Some(self.poles.len());
            let (at, towards) = (laid.out(pole.at), laid.turned(pole.towards));
            self.poles.push(Pole { at, towards, ..*pole });
        }
        self.cables.extend(other.cables.iter().filter_map(|cable| {
            let to = match cable.to {
                End::Pole(pole) => End::Pole(numbers[pole]?),
                End::House { at, height } => End::House { at: laid.out(at), height },
            };
            Some(Cable { from: numbers[cable.from]?, to, ..*cable })
        }));
        let moved =
            |it: &Pylon| Pylon { at: laid.out(it.at), towards: laid.turned(it.towards), ..*it };
        self.high.pylons.extend(other.high.pylons.iter().map(moved));
        let end = |[x, height, z]: [f32; 3]| {
            let (x, z) = laid.out((x, z));
            [x, height, z]
        };
        self.high.wires.extend(other.high.wires.iter().map(|ends| ends.map(end)));
    }
}
