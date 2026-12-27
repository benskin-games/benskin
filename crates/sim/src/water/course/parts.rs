//! A line of water for another map, and the parts of one between borders.

use super::{Course, Point, between, length};
use crate::country::Laid;

/// No cut lies closer to a point of the line than this share of the way to the next one: water without
/// a length has no direction.
const CLOSE: f32 = 0.002;
/// Halving the way so many times finds a border to less than a millimetre.
const HALVINGS: u8 = 16;

/// The ground across the line at one place: the place, the way to its right, how far down the line it is
/// and how far aside each height lies.
type Across = (Point, Point, f32, Vec<f32>);

impl Course {
    /// The same line for another map, which lies like this.
    pub(in crate::water) fn laid(&self, laid: Laid) -> Self {
        let points = self.points.iter().map(|at| laid.out(*at)).collect();
        let rights = self.rights.iter().map(|it| laid.turned(*it)).collect();
        let more = (rights, self.alongs.clone());
        Self::with_rights(points, self.heights.clone(), self.aways.clone(), more)
    }

    /// The parts of the line where `is_here` says so, cut straight across it.
    pub(in crate::water) fn parts(&self, is_here: impl Fn(Point) -> bool) -> Vec<Self> {
        let is_in: Vec<bool> = self.points.iter().map(|at| is_here(*at)).collect();
        if is_in.iter().all(|it| *it) {
            return vec![self.clone()];
        }
        let mut parts: Vec<Vec<Across>> = Vec::new();
        let mut open = Vec::new();
        for (at, &is_open) in is_in.iter().enumerate() {
            if is_open {
                open.push((
                    self.points[at],
                    self.rights[at],
                    self.alongs[at],
                    self.aways[at].clone(),
                ));
            }
            if is_in.get(at + 1).is_some_and(|next| *next != is_open) {
                open.push(self.cut(at, |place| is_here(place) == is_open));
                if is_open {
                    parts.push(std::mem::take(&mut open));
                }
            }
        }
        parts.push(open);
        parts.into_iter().filter(|part| part.len() > 1).map(|part| self.of(part)).collect()
    }

    fn of(&self, part: Vec<Across>) -> Self {
        let (mut points, mut aways, mut rights, mut alongs) = (vec![], vec![], vec![], vec![]);
        for (point, right, along, away) in part {
            points.push(point);
            rights.push(right);
            alongs.push(along);
            aways.push(away);
        }
        Self::with_rights(points, self.heights.clone(), aways, (rights, alongs))
    }

    /// The ground straight across the part after this point, where `is_before` ends.
    fn cut(&self, at: usize, is_before: impl Fn(Point) -> bool) -> Across {
        let (from, to) = (self.points[at], self.points[at + 1]);
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let middle = f32::midpoint(low, high);
            let half = if is_before(between(from, to, middle)) { &mut low } else { &mut high };
            *half = middle;
        }
        let share = low.clamp(CLOSE, 1.0 - CLOSE);
        let long = length(from, to);
        let ahead = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let right = (-ahead.1, ahead.0);
        // Where the line of each height crosses the cut.
        let seen = |(x, z): (f64, f64)| {
            let (x, z) = (x as f32 - from.0, z as f32 - from.1);
            (x * ahead.0 + z * ahead.1, x * right.0 + z * right.1)
        };
        let away = |column: usize| {
            let ((start, aside), (end, next)) =
                (seen(self.beside(at, column)), seen(self.beside(at + 1, column)));
            aside + (next - aside) * (share * long - start) / (end - start)
        };
        let aways = (0..self.heights.len()).map(away).collect();
        let along = self.alongs[at] + share * long;
        (between(from, to, share), right, along, aways)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water::course::bent;

    #[test]
    fn two_parts_have_the_same_ground_as_the_whole_line() {
        let line = bent(&[(0.0, 0.0), (90.0, 30.0), (130.0, 130.0)]);
        let count = line.len();
        let aways = (0..count).map(|at| {
            let wide = 6.0 + (at % 3) as f32;
            vec![-wide - 3.0, -wide, wide, wide + 3.0]
        });
        let course = Course::new(line, vec![0.0, -2.0, -2.0, 0.0], aways.collect());
        let is_first = |(x, _): Point| x < 71.3;
        let (first, last) = (course.parts(is_first), course.parts(|at| !is_first(at)));
        assert_eq!((first.len(), last.len()), (1, 1));
        for place in 0..3_600_u16 {
            let (x, z) = (f32::from(place % 60) * 2.5, f32::from(place / 60) * 2.5);
            let parts = first[0].height(x, z).min(last[0].height(x, z));
            assert!((parts - course.height(x, z)).abs() < 0.12, "at {x}, {z}");
        }
        assert_eq!(first[0].alongs.last(), last[0].alongs.first());
        assert_eq!(course.parts(|_| true), vec![course.clone()]);
        assert!(course.parts(|_| false).is_empty());
    }
}
