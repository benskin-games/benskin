//! The bike on its two springs: the front one feels a bump first, and the rear one when its wheel gets
//! there. Brakes press the front down, and the throttle the back.

use benskin_sim::suspension::{Springs, Strut};

use super::{Frame, Spring, Swinging, WHEELBASE};

/// How far the brakes and the throttle press the springs, in metres for each metre per second squared.
const PRESSES: f32 = 0.0035;
/// Nothing presses them harder: a crash is not a brake, in metres per second squared.
const HARDEST: f32 = 10.0;
/// How many steps a bump can be on its way from the front wheel to the rear one: a quarter of a second.
/// A slower bike hardly shakes.
const STEPS: usize = 16;

/// The middle of the usual bike never leaves its place further than this, however hard it lands.
#[cfg(test)]
pub(super) const SUSPENSION: Spring = Spring { swing: 14.0, calm: 0.4, most: 0.07 };

/// The bike that a motion moves.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Suspended {
    pub(crate) springs: Springs,
    pub(crate) frame: Frame,
    /// Whether both wheels are in the air.
    pub(crate) flies: bool,
}

/// How high the bike is over each wheel, compared to its place at rest.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Struts {
    front: Swinging,
    rear: Swinging,
    /// The jolts that wait for the rear wheel, from the one that comes `next`.
    waits: [f32; STEPS],
    next: usize,
    /// How much further back the rear wheel is than on the usual bike, in metres.
    longer: f32,
}

impl Struts {
    /// The springs a moment later, on a bike whose speed goes from the first to the second one, and
    /// whose front wheel just got this `jolt` upwards.
    pub(super) fn later(
        mut self,
        bike: &Suspended,
        (before, speed): (f32, f32),
        jolt: f32,
        seconds: f32,
    ) -> Self {
        // A bike comes down on both wheels.
        let late = if bike.flies {
            0
        } else {
            let steps = bike.frame.wheelbase() / (speed.abs() * seconds).max(f32::EPSILON);
            (steps as usize).min(STEPS - 1)
        };
        self.longer = bike.frame.longer;
        self.waits[(self.next + late) % STEPS] += jolt;
        let rear = std::mem::take(&mut self.waits[self.next]);
        self.next = (self.next + 1) % STEPS;
        let gains = if seconds > 0.0 { (speed - before) / seconds } else { 0.0 };
        let press = PRESSES * gains.clamp(-HARDEST, HARDEST);
        // The bike goes on as before while the wheels jump.
        self.front = moved(&bike.springs.front, self.front, press, -jolt, seconds);
        self.rear = moved(&bike.springs.rear, self.rear, -press, -rear, seconds);
        self
    }

    /// How high the middle of the bike is, in metres.
    pub(super) fn body(&self) -> f32 {
        let share = WHEELBASE / 2.0 / (WHEELBASE + self.longer);
        self.front.at + (self.rear.at - self.front.at) * share
    }

    /// How far its front is up, in radians.
    pub(super) fn nod(&self) -> f32 {
        ((self.front.at - self.rear.at) / (WHEELBASE + self.longer)).asin()
    }
}

fn moved(strut: &Strut, from: Swinging, target: f32, push: f32, seconds: f32) -> Swinging {
    let spring = Spring { swing: strut.swing, calm: strut.calm, most: strut.gives };
    let next = spring.later(from, target, push, seconds);
    if next.at > strut.hangs { Swinging { at: strut.hangs, rate: 0.0 } } else { next }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 64.0;
    const EACH: [Springs; 2] = [Springs::TAXI, Springs::OFF_ROAD];

    /// How high the front and the rear are in each step after a jolt.
    fn after(springs: Springs, flies: bool, jolt: f32, speed: f32) -> Vec<[f32; 2]> {
        let bike = Suspended { springs, flies, ..Default::default() };
        let mut now = Struts::default();
        let mut jolts = std::iter::once(jolt).chain(std::iter::repeat(0.0));
        (0..128)
            .map(|_| {
                now = now.later(&bike, (speed, speed), jolts.next().unwrap_or_default(), STEP);
                [now.front.at, now.rear.at]
            })
            .collect()
    }

    #[test]
    fn the_rear_wheel_feels_a_bump_when_it_gets_there() {
        let ways = after(Springs::TAXI, false, 2.0, 13.0);
        let first = |wheel: usize| ways.iter().position(|it| it[wheel] != 0.0);
        // 1.3 m at 13 m/s take 0.1 s.
        assert_eq!((first(0), first(1)), (Some(0), Some(6)));
        let landing = after(Springs::TAXI, true, 2.0, 13.0);
        assert!(landing[0].iter().all(|at| *at < 0.0), "a landing presses both at once");
    }

    #[test]
    fn no_wheel_goes_further_than_its_spring_and_all_come_to_rest() {
        for springs in EACH {
            for jolt in [-20.0, -2.0, 2.0, 20.0] {
                let ways = after(springs, false, jolt, 20.0);
                for (wheel, strut) in [springs.front, springs.rear].into_iter().enumerate() {
                    let reach = -strut.gives..=strut.hangs;
                    assert!(ways.iter().all(|it| reach.contains(&it[wheel])), "{jolt}");
                    assert!(ways[127][wheel].abs() < 2e-3, "{} m", ways[127][wheel]);
                }
            }
        }
    }

    #[test]
    fn the_brakes_press_the_front_down_and_the_throttle_the_back() {
        let bike = Suspended::default();
        let nod = |gains: f32| {
            let mut now = Struts::default();
            let mut speed = 30.0;
            for _ in 0..64 {
                let next = speed + gains * STEP;
                now = now.later(&bike, (speed, next), 0.0, STEP);
                speed = next;
            }
            now.nod()
        };
        assert!(nod(-10.0) < -0.03 && nod(5.0) > 0.01, "{} and {}", nod(-10.0), nod(5.0));
    }

    #[test]
    fn a_soft_bike_moves_further_on_the_same_bump() {
        let [taxi, off_road] = EACH.map(|springs| {
            after(springs, false, 1.5, 14.0).into_iter().map(|it| it[0]).fold(0.0, f32::min)
        });
        assert!(off_road < 1.2 * taxi, "{off_road} m and {taxi} m");
    }
}
