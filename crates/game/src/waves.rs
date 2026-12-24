//! Waves on flat water around the player: what touches the water pushes it down, and the waves run
//! out, meet each other and calm down.
//!
//! A square of cells follows the player. A cell keeps its place in the memory while the square
//! moves, because the memory wraps around: so nothing is copied, and `street_water.wesl` finds a
//! cell from its place on the map alone.

use bevy::math::{IVec2, Vec2};

/// How often the water moves on, each second.
const STEPS: f32 = 60.0;
/// After a slow frame, the water misses the rest, so that the next frame is not slow too.
const MOST_STEPS: u32 = 3;
/// How fast a wave runs, in metres per second.
const SPEED: f32 = 1.9;
/// What one step leaves of the movement, of the height, and of the mud that something stirred up.
const MOVES_ON: f32 = 0.988;
const STAYS: f32 = 0.997;
const MUD_STAYS: f32 = 0.978;
/// Waves die within this many cells of the border of the square, so that none wraps around.
const BORDER: i32 = 8;
/// Lower than this, in metres, nobody sees a wave.
const FLAT: f32 = 0.000_15;
/// The steepest wave that the picture can show. `street_water.wesl` has it too.
const STEEPEST: f32 = 0.5;

/// The water around the player.
#[derive(Debug)]
pub(crate) struct Waves {
    /// Cells along each side: a power of two.
    side: usize,
    /// Width of a cell, in metres.
    cell: f32,
    /// The first column and row of the square, in cells from the middle of the map.
    first: IVec2,
    height: Vec<f32>,
    before: Vec<f32>,
    /// Room for the next height.
    next: Vec<f32>,
    mud: Vec<f32>,
    /// Seconds that no step has used yet.
    left: f32,
    is_still: bool,
}

impl Waves {
    pub(crate) fn new(side: usize, cell: f32) -> Self {
        debug_assert!(side.is_power_of_two(), "the memory must wrap around");
        let flat = vec![0.0; side * side];
        Self {
            side,
            cell,
            first: IVec2::ZERO,
            height: flat.clone(),
            before: flat.clone(),
            next: flat.clone(),
            mud: flat,
            left: 0.0,
            is_still: true,
        }
    }

    pub(crate) fn side(&self) -> usize {
        self.side
    }

    /// Width of the whole square, in metres.
    pub(crate) fn span(&self) -> f32 {
        self.side as f32 * self.cell
    }

    /// Where the memory keeps a cell of the map.
    fn index(&self, at: IVec2) -> usize {
        let wrapped = at.rem_euclid(IVec2::splat(self.side as i32));
        wrapped.y as usize * self.side + wrapped.x as usize
    }

    /// Moves the square so that its middle is at this place. What enters it is flat.
    pub(crate) fn follow(&mut self, middle: Vec2) {
        let side = self.side as i32;
        let first = (middle / self.cell).round().as_ivec2() - side / 2;
        let old = std::mem::replace(&mut self.first, first);
        if self.is_still || first == old {
            return;
        }
        for z in first.y..first.y + side {
            for x in first.x..first.x + side {
                let was_in = |at: i32, old: i32| (old..old + side).contains(&at);
                if !(was_in(x, old.x) && was_in(z, old.y)) {
                    self.flatten(IVec2::new(x, z));
                }
            }
        }
    }

    fn flatten(&mut self, at: IVec2) {
        let index = self.index(at);
        for field in [&mut self.height, &mut self.before, &mut self.mud] {
            field[index] = 0.0;
        }
    }

    /// Something this wide pushes the water down here, both in metres. The water goes up around it.
    pub(crate) fn push(&mut self, at: Vec2, radius: f32, depth: f32) {
        // A narrower dent would fall between two cells.
        let radius = radius.max(1.3 * self.cell);
        let reach = (radius * 2.4 / self.cell).ceil() as i32;
        let middle = (at / self.cell).round().as_ivec2();
        let inside = middle - self.first;
        let last = self.side as i32 - BORDER;
        if inside.min_element() < BORDER || inside.max_element() >= last {
            return;
        }
        for z in -reach..=reach {
            for x in -reach..=reach {
                let cell = middle + IVec2::new(x, z);
                let away = (cell.as_vec2() * self.cell - at).length_squared() / (radius * radius);
                let fall = (-away).exp();
                let dent = depth * (1.0 - away) * fall;
                let index = self.index(cell);
                self.height[index] -= dent;
                self.before[index] -= dent;
                // The mud comes a little more with each push.
                let mud = &mut self.mud[index];
                *mud += (1.0 - *mud) * (depth * 5.0).min(0.5) * (-away * 1.1).exp();
            }
        }
        self.is_still = false;
    }

    /// Lets time pass. Returns whether the water looks different now.
    pub(crate) fn pass(&mut self, seconds: f32) -> bool {
        if self.is_still {
            self.left = 0.0;
            return false;
        }
        self.left += seconds * STEPS;
        let steps = (self.left as u32).min(MOST_STEPS);
        self.left = self.left.fract();
        for _ in 0..steps {
            self.step();
        }
        steps > 0
    }

    fn step(&mut self) {
        let side = self.side;
        let pull = (SPEED / STEPS / self.cell).powi(2);
        for (z, next) in self.next.chunks_exact_mut(side).enumerate() {
            let row = |z: usize| &self.height[z % side * side..][..side];
            let (here, up, down) = (row(z), row(z + side - 1), row(z + 1));
            let before = &self.before[z * side..][..side];
            let mut settle = |x: usize, beside: f32| {
                let around = beside + up[x] + down[x] - 4.0 * here[x];
                next[x] = (here[x] + (here[x] - before[x]) * MOVES_ON + pull * around) * STAYS;
            };
            settle(0, here[side - 1] + here[1]);
            for x in 1..side - 1 {
                settle(x, here[x - 1] + here[x + 1]);
            }
            settle(side - 1, here[side - 2] + here[0]);
        }
        // The height is now the one before, and the next one is the height.
        std::mem::swap(&mut self.before, &mut self.height);
        std::mem::swap(&mut self.height, &mut self.next);
        self.mud.iter_mut().for_each(|mud| *mud *= MUD_STAYS);
        self.calm_the_border();
        let highest = self.height.iter().fold(0.0_f32, |most, height| most.max(height.abs()));
        let muddiest = self.mud.iter().fold(0.0_f32, |most, mud| most.max(*mud));
        if highest < FLAT && muddiest < 0.01 {
            for field in [&mut self.height, &mut self.before, &mut self.mud] {
                field.fill(0.0);
            }
            self.is_still = true;
        }
    }

    fn calm_the_border(&mut self) {
        let side = self.side as i32;
        for ring in 0..BORDER {
            let share = (ring as f32 / BORDER as f32).sqrt();
            for along in 0..side {
                for (x, z) in [
                    (along, ring),
                    (along, side - 1 - ring),
                    (ring, along),
                    (side - 1 - ring, along),
                ] {
                    let index = self.index(self.first + IVec2::new(x, z));
                    self.height[index] *= share;
                    self.before[index] *= share;
                }
            }
        }
    }

    /// Writes the picture for the shader, four bytes for each cell: how the water tips along `x` and
    /// `z`, how muddy it is, and nothing.
    pub(crate) fn paint(&self, picture: &mut [u8]) {
        let side = self.side;
        let steep = 1.0 / (2.0 * self.cell * STEEPEST);
        // 128 is flat, because no byte is in the middle.
        let byte = |tip: f32| (tip * steep * 127.0 + 128.0).clamp(1.0, 255.0) as u8;
        for (z, pixels) in picture.chunks_exact_mut(side * 4).enumerate() {
            let row = |z: usize| &self.height[z % side * side..][..side];
            let (here, up, down) = (row(z), row(z + side - 1), row(z + 1));
            let mud = &self.mud[z * side..][..side];
            for (x, pixel) in pixels.chunks_exact_mut(4).enumerate() {
                let across = here[(x + 1) % side] - here[(x + side - 1) % side];
                let tips = [across, down[x] - up[x]].map(byte);
                pixel.copy_from_slice(&[tips[0], tips[1], (mud[x] * 255.0) as u8, 255]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn waves() -> Waves {
        let mut waves = Waves::new(64, 0.1);
        waves.follow(Vec2::ZERO);
        waves
    }

    fn height(waves: &Waves, at: Vec2) -> f32 {
        waves.height[waves.index((at / waves.cell).round().as_ivec2())].abs()
    }

    #[test]
    fn a_push_runs_out_to_all_sides_and_then_the_water_is_still() {
        let mut waves = waves();
        waves.push(Vec2::ZERO, 0.2, 0.03);
        assert!(height(&waves, Vec2::X * 1.2) < 1e-6);
        let mut reached = [0.0_f32; 2];
        for _ in 0..120 {
            waves.pass(FRAME);
            for (most, at) in reached.iter_mut().zip([Vec2::X * 1.2, Vec2::NEG_Y * 1.2]) {
                *most = most.max(height(&waves, at));
            }
        }
        assert!(reached[0] > 0.0005 && (reached[0] - reached[1]).abs() < 1e-5, "{reached:?}");
        for _ in 0..900 {
            waves.pass(FRAME);
        }
        assert!(waves.is_still);
    }

    #[test]
    fn waves_never_grow() {
        let mut waves = waves();
        for step in 0..600 {
            waves.push(Vec2::from_angle(step as f32 * 0.1), 0.15, 0.02);
            waves.pass(FRAME);
        }
        assert!(waves.height.iter().all(|height| height.abs() < 0.2));
    }

    #[test]
    fn a_wave_keeps_its_place_while_the_square_follows_the_player() {
        let mut waves = waves();
        waves.push(Vec2::new(1.0, 1.0), 0.2, 0.03);
        let before = height(&waves, Vec2::new(1.0, 1.0));
        waves.follow(Vec2::new(1.5, 0.7));
        assert!((height(&waves, Vec2::new(1.0, 1.0)) - before).abs() < 1e-6);
        waves.follow(Vec2::new(90.0, 0.0));
        assert!(waves.height.iter().all(|height| *height == 0.0));
    }

    #[test]
    fn nothing_beyond_the_square_moves_the_water() {
        let mut waves = waves();
        waves.push(Vec2::splat(50.0), 0.2, 0.03);
        assert!(waves.is_still && !waves.pass(FRAME));
    }

    #[test]
    fn flat_water_is_painted_without_a_tip() {
        let waves = waves();
        let mut picture = vec![0; 64 * 64 * 4];
        waves.paint(&mut picture);
        assert!(picture.chunks_exact(4).all(|pixel| pixel == [128, 128, 0, 255]));
    }
}
