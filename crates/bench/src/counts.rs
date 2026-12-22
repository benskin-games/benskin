//! Counts what the renderer sends to the graphics chip.

use bevy::{prelude::*, render::render_resource::PrimitiveTopology};

/// What the render world drew last, for the main world to read.
#[derive(Resource, Clone, Default)]
pub(crate) struct Drawn;

impl Drawn {
    pub(crate) fn triangles(&self) -> f64 {
        todo!()
    }

    pub(crate) fn draw_calls(&self) -> f64 {
        todo!()
    }

    /// Whether something is drawn, and nothing still waits for its shader.
    pub(crate) fn is_complete(&self) -> bool {
        todo!()
    }
}

/// Starts counting, when the app has a renderer.
pub(crate) fn count_what_is_drawn(_app: &mut App) {}

fn triangles_in(topology: PrimitiveTopology, corners: u32) -> u32 {
    todo!("{topology:?} {corners}")
}

/// The first item of a batch draws the whole batch, so the others in it are skipped.
fn calls_in(batch_sizes: impl Iterator<Item = usize>) -> usize {
    todo!("{}", batch_sizes.count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_has_a_triangle_for_every_three_corners() {
        assert_eq!(triangles_in(PrimitiveTopology::TriangleList, 36), 12);
    }

    #[test]
    fn a_strip_has_a_triangle_for_every_corner_after_the_second() {
        assert_eq!(triangles_in(PrimitiveTopology::TriangleStrip, 6), 4);
        assert_eq!(triangles_in(PrimitiveTopology::TriangleStrip, 0), 0);
    }

    #[test]
    fn lines_have_no_triangles() {
        assert_eq!(triangles_in(PrimitiveTopology::LineList, 36), 0);
    }

    #[test]
    fn a_batch_of_sorted_items_is_one_call() {
        assert_eq!(calls_in([3, 0, 0, 1, 2, 0].into_iter()), 3);
    }

    #[test]
    fn an_empty_item_outside_a_batch_draws_nothing() {
        assert_eq!(calls_in([0, 1, 0].into_iter()), 1);
    }
}
