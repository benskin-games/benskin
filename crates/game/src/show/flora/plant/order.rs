//! In which order the graphics chip paints the triangles of a plant.

use super::Plant;

impl Plant {
    /// Puts the parts that stand near before those that stand further away. Each part has its distance
    /// and its first triangle, in the order in which they were added.
    pub(in super::super) fn reorder(&mut self, parts: &[(f32, usize)]) {
        let ends = parts.iter().skip(1).map(|it| it.1).chain([self.triangles()]);
        let mut parts: Vec<_> = parts
            .iter()
            .zip(ends)
            .map(|(&(away, first), end)| (away, 3 * first..3 * end))
            .collect();
        parts.sort_by(|one, other| one.0.total_cmp(&other.0));
        let before = std::mem::take(&mut self.order);
        self.order.reserve_exact(before.len());
        for (_, part) in parts {
            self.order.extend_from_slice(&before[part]);
        }
    }
}
