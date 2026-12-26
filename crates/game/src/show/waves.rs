//! Waves on flat water around the player: what touches the water pushes it down, and the waves run
//! out, meet each other and calm down. At a shore they turn back, so none crosses dry ground.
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

/// The part of the map that has cells now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Square {
    /// Cells along each side: a power of two.
    pub(crate) side: usize,
    /// Width of a cell, in metres.
    pub(crate) cell: f32,
    /// The first column and row of the square, in cells from the middle of the map.
    pub(crate) first: IVec2,
}

impl Square {
    /// Where the memory keeps a cell of the map.
    pub(crate) fn index(&self, at: IVec2) -> usize {
        let wrapped = at.rem_euclid(IVec2::splat(self.side as i32));
        wrapped.y as usize * self.side + wrapped.x as usize
    }

    /// The cell of the map that the memory keeps here.
    pub(crate) fn cell_at(&self, index: usize) -> IVec2 {
        let kept = IVec2::new((index % self.side) as i32, (index / self.side) as i32);
        self.first + (kept - self.first).rem_euclid(IVec2::splat(self.side as i32))
    }

    /// The place of the middle of a cell, as the shaders draw it.
    pub(crate) fn middle(&self, at: IVec2) -> Vec2 {
        (at.as_vec2() + 0.5) * self.cell
    }

    /// Calls this for each place in the memory whose cell was not in `old`.
    pub(crate) fn for_each_new(&self, old: Self, mut each: impl FnMut(usize)) {
        let (first, side) = (self.first, self.side as i32);
        let is_old = |at: i32, old: i32| (old..old + side).contains(&at);
        for z in first.y..first.y + side {
            // A row that was there before has new cells only at one end.
            let new = match first.x - old.first.x {
                moved if !is_old(z, old.first.y) || moved.abs() >= side => first.x..first.x + side,
                moved if moved > 0 => first.x + side - moved..first.x + side,
                moved => first.x..first.x - moved,
            };
            new.for_each(|x| each(self.index(IVec2::new(x, z))));
        }
    }
}

/// The water around the player. `water` in its functions has 1 for each cell with water, and 0 for
/// dry ground.
#[derive(Debug)]
pub(crate) struct Waves {
    square: Square,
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
            square: Square { side, cell, first: IVec2::ZERO },
            height: flat.clone(),
            before: flat.clone(),
            next: flat.clone(),
            mud: flat,
            left: 0.0,
            is_still: true,
        }
    }

    pub(crate) fn square(&self) -> Square {
        self.square
    }

    /// Width of the whole square, in metres.
    pub(crate) fn span(&self) -> f32 {
        self.square.side as f32 * self.square.cell
    }

    /// Moves the square so that its middle is at this place. What enters it is flat.
    pub(crate) fn follow(&mut self, middle: Vec2) {
        let first = (middle / self.square.cell).round().as_ivec2() - self.square.side as i32 / 2;
        let old = std::mem::replace(&mut self.square.first, first);
        if !self.is_still {
            let old = Square { first: old, ..self.square };
            self.square.for_each_new(old, |index| {
                for field in [&mut self.height, &mut self.before, &mut self.mud] {
                    field[index] = 0.0;
                }
            });
        }
    }

    /// Something this wide pushes the water down here, both in metres. The water goes up around it.
    pub(crate) fn push(&mut self, at: Vec2, radius: f32, depth: f32, water: &[f32]) {
        let square = self.square;
        // A narrower dent would fall between two cells.
        let radius = radius.max(1.3 * square.cell);
        let reach = (radius * 2.4 / square.cell).ceil() as i32;
        let middle = (at / square.cell).round().as_ivec2();
        let inside = middle - square.first;
        let last = square.side as i32 - BORDER;
        if inside.min_element() < BORDER || inside.max_element() >= last {
            return;
        }
        for z in -reach..=reach {
            for x in -reach..=reach {
                let cell = middle + IVec2::new(x, z);
                let away = (cell.as_vec2() * square.cell - at).length_squared() / (radius * radius);
                let index = square.index(cell);
                let fall = (-away).exp() * water[index];
                let dent = depth * (1.0 - away) * fall;
                self.height[index] -= dent;
                self.before[index] -= dent;
                // The mud comes a little more with each push.
                let mud = &mut self.mud[index];
                *mud += (1.0 - *mud) * (depth * 5.0).min(0.5) * (-away * 1.1).exp() * water[index];
            }
        }
        self.is_still = false;
    }

    /// Lets time pass. Returns whether the water looks different now.
    pub(crate) fn pass(&mut self, seconds: f32, water: &[f32]) -> bool {
        if self.is_still {
            self.left = 0.0;
            return false;
        }
        self.left += seconds * STEPS;
        let steps = (self.left as u32).min(MOST_STEPS);
        self.left = self.left.fract();
        for _ in 0..steps {
            self.step(water);
        }
        steps > 0
    }

    fn step(&mut self, water: &[f32]) {
        let Square { side, cell, .. } = self.square;
        let pull = (SPEED / STEPS / cell).powi(2);
        for (z, next) in self.next.chunks_exact_mut(side).enumerate() {
            let row = |z: usize| z % side * side..(z % side + 1) * side;
            let [here, up, down] = [z, z + side - 1, z + 1].map(|z| &self.height[row(z)]);
            let [wet, wet_up, wet_down] = [z, z + side - 1, z + 1].map(|z| &water[row(z)]);
            let before = &self.before[row(z)];
            let settle = |own: f32, before: f32, wet: f32, beside: [(f32, f32); 4]| {
                // Dry ground beside the water does not pull, so the wave turns back.
                let around: f32 = beside.iter().map(|(wet, height)| wet * (height - own)).sum();
                (own + (own - before) * MOVES_ON + pull * around) * STAYS * wet
            };
            for (x, left, right) in [(0, side - 1, 1), (side - 1, side - 2, 0)] {
                let sides = [(wet[left], here[left]), (wet[right], here[right])];
                let beside = [sides[0], sides[1], (wet_up[x], up[x]), (wet_down[x], down[x])];
                next[x] = settle(here[x], before[x], wet[x], beside);
            }
            // Slices of one length let the processor take several cells at a time.
            let inner = side - 2;
            let [left, own, right] = [0, 1, 2].map(|by| &here[by..][..inner]);
            let [wet_left, wet_own, wet_right] = [0, 1, 2].map(|by| &wet[by..][..inner]);
            let [up, down, wet_up, wet_down, before] =
                [up, down, wet_up, wet_down, before].map(|row| &row[1..][..inner]);
            for (x, next) in next[1..][..inner].iter_mut().enumerate() {
                let sides = [(wet_left[x], left[x]), (wet_right[x], right[x])];
                let beside = [sides[0], sides[1], (wet_up[x], up[x]), (wet_down[x], down[x])];
                *next = settle(own[x], before[x], wet_own[x], beside);
            }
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
        let side = self.square.side as i32;
        for ring in 0..BORDER {
            let share = (ring as f32 / BORDER as f32).sqrt();
            for along in 0..side {
                for (x, z) in [
                    (along, ring),
                    (along, side - 1 - ring),
                    (ring, along),
                    (side - 1 - ring, along),
                ] {
                    let index = self.square.index(self.square.first + IVec2::new(x, z));
                    self.height[index] *= share;
                    self.before[index] *= share;
                }
            }
        }
    }

    /// Writes the picture for the shader, four bytes for each cell: how the water tips along `x` and
    /// `z`, how muddy it is, and nothing.
    pub(crate) fn paint(&self, picture: &mut [u8], water: &[f32]) {
        let Square { side, cell, .. } = self.square;
        let steep = 1.0 / (2.0 * cell * STEEPEST);
        // 128 is flat, because no byte is in the middle.
        let byte = |tip: f32| (tip * steep * 127.0 + 128.0).clamp(1.0, 255.0) as u8;
        for (z, pixels) in picture.chunks_exact_mut(side * 4).enumerate() {
            let row = |z: usize| z % side * side..(z % side + 1) * side;
            let [here, up, down] = [z, z + side - 1, z + 1].map(|z| &self.height[row(z)]);
            let [wet, wet_up, wet_down] = [z, z + side - 1, z + 1].map(|z| &water[row(z)]);
            let mud = &self.mud[row(z)];
            let paint = |own: f32, muddy: f32, beside: [(f32, f32); 4]| {
                // At the shore, only the side with water tips.
                let [left, right, up, down] = beside.map(|(wet, height)| wet * (height - own));
                let tips = [right - left, down - up].map(byte);
                [tips[0], tips[1], (muddy * 255.0) as u8, 255]
            };
            for (x, left, right) in [(0, side - 1, 1), (side - 1, side - 2, 0)] {
                let sides = [(wet[left], here[left]), (wet[right], here[right])];
                let beside = [sides[0], sides[1], (wet_up[x], up[x]), (wet_down[x], down[x])];
                pixels[4 * x..][..4].copy_from_slice(&paint(here[x], mud[x], beside));
            }
            // As in `step`, for several cells at a time.
            let inner = side - 2;
            let [left, own, right] = [0, 1, 2].map(|by| &here[by..][..inner]);
            let [wet_left, wet_right] = [0, 2].map(|by| &wet[by..][..inner]);
            let [up, down, wet_up, wet_down, mud] =
                [up, down, wet_up, wet_down, mud].map(|row| &row[1..][..inner]);
            for (x, pixel) in pixels[4..][..4 * inner].chunks_exact_mut(4).enumerate() {
                let sides = [(wet_left[x], left[x]), (wet_right[x], right[x])];
                let beside = [sides[0], sides[1], (wet_up[x], up[x]), (wet_down[x], down[x])];
                pixel.copy_from_slice(&paint(own[x], mud[x], beside));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;
    const FULL: [f32; 64 * 64] = [1.0; 64 * 64];

    fn waves() -> Waves {
        let mut waves = Waves::new(64, 0.1);
        waves.follow(Vec2::ZERO);
        waves
    }

    fn height(waves: &Waves, at: Vec2) -> f32 {
        waves.height[waves.square.index((at / waves.square.cell).round().as_ivec2())].abs()
    }

    #[test]
    fn a_push_runs_out_to_all_sides_and_then_the_water_is_still() {
        let mut waves = waves();
        waves.push(Vec2::ZERO, 0.2, 0.03, &FULL);
        assert!(height(&waves, Vec2::X * 1.2) < 1e-6);
        let mut reached = [0.0_f32; 2];
        for _ in 0..120 {
            waves.pass(FRAME, &FULL);
            for (most, at) in reached.iter_mut().zip([Vec2::X * 1.2, Vec2::NEG_Y * 1.2]) {
                *most = most.max(height(&waves, at));
            }
        }
        assert!(reached[0] > 0.0005 && (reached[0] - reached[1]).abs() < 1e-5, "{reached:?}");
        for _ in 0..900 {
            waves.pass(FRAME, &FULL);
        }
        assert!(waves.is_still);
    }

    /// The highest wave at 1.2 m from a push in the middle, when this says where water is.
    fn arrives(is_water: impl Fn(IVec2) -> bool) -> f32 {
        let mut waves = waves();
        let square = waves.square;
        let wet = |index| f32::from(u8::from(is_water(square.cell_at(index))));
        let water: Vec<_> = (0..64 * 64).map(wet).collect();
        waves.push(Vec2::ZERO, 0.2, 0.03, &water);
        let mut most = 0.0_f32;
        for _ in 0..120 {
            waves.pass(FRAME, &water);
            most = most.max(height(&waves, Vec2::X * 1.2));
        }
        most
    }

    #[test]
    fn a_wave_only_reaches_other_water_through_water() {
        assert!(arrives(|_| true) > 0.0005);
        // Dry ground between two puddles, half a metre wide, and then a way through it.
        let is_dry = |cell: IVec2| (5..10).contains(&cell.x);
        assert!(arrives(|cell| !is_dry(cell)) == 0.0);
        assert!(arrives(|cell| !is_dry(cell) || cell.y.abs() < 3) > 0.0001);
    }

    #[test]
    fn waves_never_grow() {
        let mut waves = waves();
        for step in 0..600 {
            waves.push(Vec2::from_angle(step as f32 * 0.1), 0.15, 0.02, &FULL);
            waves.pass(FRAME, &FULL);
        }
        assert!(waves.height.iter().all(|height| height.abs() < 0.2));
    }

    #[test]
    fn a_wave_keeps_its_place_while_the_square_follows_the_player() {
        let mut waves = waves();
        waves.push(Vec2::new(1.0, 1.0), 0.2, 0.03, &FULL);
        let before = height(&waves, Vec2::new(1.0, 1.0));
        waves.follow(Vec2::new(1.5, 0.7));
        assert!((height(&waves, Vec2::new(1.0, 1.0)) - before).abs() < 1e-6);
        waves.follow(Vec2::new(90.0, 0.0));
        assert!(waves.height.iter().all(|height| *height == 0.0));
    }

    #[test]
    fn nothing_beyond_the_square_moves_the_water() {
        let mut waves = waves();
        waves.push(Vec2::splat(50.0), 0.2, 0.03, &FULL);
        assert!(waves.is_still && !waves.pass(FRAME, &FULL));
    }

    #[test]
    fn flat_water_is_painted_without_a_tip() {
        let waves = waves();
        let mut picture = vec![0; 64 * 64 * 4];
        waves.paint(&mut picture, &FULL);
        assert!(picture.chunks_exact(4).all(|pixel| pixel == [128, 128, 0, 255]));
    }
}
