//! What stands around the player, as heights on a grid.

use bevy::{
    math::{IVec2, Vec3Swizzles},
    prelude::*,
};

/// The width of one cell of the grid, in metres. `sun_map.wesl` knows it too.
pub(super) const CELL: f32 = 0.6;
/// What rises less than this above the ground casts no shade, in metres.
const LOWEST: f32 = 0.3;
/// The ground is asked for once in so many cells.
const GROUND_EVERY: usize = 8;
/// Below the ground by this much, in metres: there is no crown.
const NO_CROWN: f32 = 1.0;

/// The crown of a tree: its middle on the map, its radius, and its lowest and highest leaves.
#[derive(Debug, Clone, Copy)]
pub(super) struct Crown {
    pub(super) at: Vec2,
    pub(super) reach: f32,
    pub(super) low: f32,
    pub(super) high: f32,
}

/// The heights of a square part of the map, in metres. Rows go along `x`.
#[derive(Debug, Clone)]
pub(super) struct Heights {
    /// The first cell, counted from the middle of the map.
    pub(super) from: IVec2,
    pub(super) side: usize,
    pub(super) ground: Vec<f32>,
    /// The ground, or the top of what stands there.
    pub(super) solid: Vec<f32>,
    /// The highest and the lowest leaf over it.
    pub(super) crowns: Vec<(f32, f32)>,
}

impl Heights {
    /// The bare ground around `middle`.
    pub(super) fn of_the_ground(
        middle: Vec2,
        side: usize,
        ground: impl Fn(f32, f32) -> f32,
    ) -> Self {
        let from = (middle / CELL).round().as_ivec2() - IVec2::splat(side as i32 / 2);
        let posts = side / GROUND_EVERY + 2;
        let place = |step: usize, from: i32| (from as f32 + (step * GROUND_EVERY) as f32) * CELL;
        let known: Vec<f32> = (0..posts * posts)
            .map(|post| ground(place(post % posts, from.x), place(post / posts, from.y)))
            .collect();
        let between = |x: usize, z: usize| {
            let (column, row) = (x / GROUND_EVERY, z / GROUND_EVERY);
            let part = |at: usize| (at % GROUND_EVERY) as f32 / GROUND_EVERY as f32;
            let at = |column: usize, row: usize| known[row * posts + column];
            let near = at(column, row).lerp(at(column + 1, row), part(x));
            near.lerp(at(column, row + 1).lerp(at(column + 1, row + 1), part(x)), part(z))
        };
        let ground: Vec<f32> =
            (0..side * side).map(|cell| between(cell % side, cell / side)).collect();
        let crowns = ground.iter().map(|low| (low - NO_CROWN, low - NO_CROWN)).collect();
        Self { from, side, solid: ground.clone(), ground, crowns }
    }

    /// The number of the cell at this place, counted in cells from the first one.
    fn cell(&self, at: Vec2) -> Option<usize> {
        let at = at.floor().as_ivec2();
        let is_inside = |it: i32| usize::try_from(it).is_ok_and(|it| it < self.side);
        (is_inside(at.x) && is_inside(at.y)).then(|| at.y as usize * self.side + at.x as usize)
    }

    fn raise(&mut self, at: Vec2, height: f32) {
        if let Some(cell) = self.cell(at)
            && height > self.ground[cell] + LOWEST
        {
            self.solid[cell] = self.solid[cell].max(height);
        }
    }

    /// Takes away all that is solid. The ground and the crowns stay.
    pub(super) fn clear(&mut self) {
        self.solid.clone_from(&self.ground);
    }

    /// Puts a triangle on the grid.
    pub(super) fn cover(&mut self, corners: [Vec3; 3]) {
        let from = self.from.as_vec2();
        let flat = corners.map(|corner| corner.xz() / CELL - from);
        let low = flat[0].min(flat[1]).min(flat[2]);
        let high = flat[0].max(flat[1]).max(flat[2]);
        if high.min_element() < 0.0 || low.max_element() >= self.side as f32 {
            return;
        }
        // Something thin can lie between the middles of all cells, and a wall has no area from above.
        for (one, other) in [(0, 1), (1, 2), (2, 0)] {
            let steps = (flat[one].distance(flat[other]) / 0.7).ceil().max(1.0);
            for step in 0..=steps as usize {
                let share = step as f32 / steps;
                let height = corners[one].y.lerp(corners[other].y, share);
                self.raise(flat[one].lerp(flat[other], share), height);
            }
        }
        let [a, b, c] = flat;
        let area = (b - a).perp_dot(c - a);
        if area.abs() < 0.5 {
            return;
        }
        let last = self.side as f32 - 1.0;
        let low = low.floor().max(Vec2::ZERO).as_uvec2();
        let high = high.floor().min(Vec2::splat(last)).as_uvec2();
        for z in low.y..=high.y {
            for x in low.x..=high.x {
                let at = Vec2::new(x as f32, z as f32) + 0.5;
                let to_b = (at - a).perp_dot(c - a) / area;
                let to_c = (b - a).perp_dot(at - a) / area;
                if to_b >= 0.0 && to_c >= 0.0 && to_b + to_c <= 1.0 {
                    let height = corners[0].y
                        + to_b * (corners[1].y - corners[0].y)
                        + to_c * (corners[2].y - corners[0].y);
                    self.raise(at, height);
                }
            }
        }
    }

    /// Puts the crown of a tree on the grid. It is round on top and flatter below.
    pub(super) fn grow(&mut self, crown: &Crown) {
        let middle = crown.at / CELL - self.from.as_vec2();
        let reach = crown.reach / CELL;
        let last = self.side as f32 - 1.0;
        if (middle + reach).min_element() < 0.0 || (middle - reach).max_element() > last {
            return;
        }
        let low = (middle - reach).floor().max(Vec2::ZERO).as_uvec2();
        let high = (middle + reach).ceil().min(Vec2::splat(last)).as_uvec2();
        for z in low.y..=high.y {
            for x in low.x..=high.x {
                let away = middle.distance(Vec2::new(x as f32, z as f32) + 0.5) / reach;
                if away >= 1.0 {
                    continue;
                }
                let round = (1.0 - away * away).sqrt();
                let half = crown.low.lerp(crown.high, 0.4);
                let top = half.lerp(crown.high, round);
                let bottom = half.lerp(crown.low, round);
                let cell = z as usize * self.side + x as usize;
                let there = &mut self.crowns[cell];
                *there = if there.0 < self.ground[cell] {
                    (top, bottom)
                } else {
                    (there.0.max(top), there.1.min(bottom))
                };
            }
        }
    }

    /// The mean height of all that stands closer than `reach` cells, twice smoothed.
    pub(super) fn around(&self, reach: usize) -> Vec<f32> {
        let tops = self.solid.iter().zip(&self.crowns).map(|(solid, crown)| solid.max(crown.0));
        let mut mean: Vec<f32> = tops.collect();
        for _ in 0..2 {
            mean = turned(&smoothed(&mean, self.side, reach), self.side);
            mean = turned(&smoothed(&mean, self.side, reach), self.side);
        }
        mean
    }
}

/// Each value becomes the mean of its row from `reach` before it to `reach` after it.
fn smoothed(values: &[f32], side: usize, reach: usize) -> Vec<f32> {
    let mut all = Vec::with_capacity(values.len());
    for row in values.chunks_exact(side) {
        let at = |cell: usize| row[cell.min(side - 1)];
        let mut sum = row[0] * reach as f32 + (0..=reach).map(at).sum::<f32>();
        for cell in 0..side {
            all.push(sum / (2 * reach + 1) as f32);
            sum += at(cell + reach + 1) - row[cell.saturating_sub(reach)];
        }
    }
    all
}

/// Rows become columns.
fn turned(values: &[f32], side: usize) -> Vec<f32> {
    (0..side * side).map(|cell| values[(cell % side) * side + cell / side]).collect()
}
