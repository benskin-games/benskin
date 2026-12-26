use benskin_sim::riding::{TOP_SPEED, turn_rate};

use super::*;

const OTHERS: Handling = Handling::OTHERS;
const STEP: f32 = 1.0 / 64.0;
const FAST: Ride = Ride {
    speed: TOP_SPEED,
    climb: 0.0,
    turning: 0.0,
    steer: 0.0,
    handling: OTHERS,
    throttle: 1.0,
    on_stand: false,
    climbed: false,
    hit: Hit { struck: 0.0, crush: 0.0, lies: 0.0 },
};

/// The motion once the bike has ridden like this for some seconds.
fn after(from: Motion, ride: Ride, seconds: f32) -> Motion {
    (0..(seconds / STEP) as u32).fold(from, |motion, _| motion.later(&ride, STEP))
}

fn riding() -> Motion {
    after(Motion::default(), FAST, 5.0)
}

fn in_a_turn(speed: f32, steer: f32) -> Ride {
    Ride { speed, steer, turning: turn_rate(speed, steer), ..FAST }
}

/// The poses that follow a change of ride.
fn poses(ride: Ride, seconds: f32) -> Vec<Pose> {
    let mut motion = riding();
    (0..(seconds / STEP) as u32)
        .map(|_| {
            motion = motion.later(&ride, STEP);
            motion.pose()
        })
        .collect()
}

#[test]
fn a_wheel_turns_once_for_each_length_of_its_edge() {
    let ride = Ride { speed: TAU * WHEEL_RADIUS / 4.0, ..FAST };
    let quarter = after(Motion::default(), ride, 1.0).pose().roll;
    assert!((quarter - TAU / 4.0).abs() < 1e-3, "{quarter}");
}

#[test]
fn a_wheel_rolls_back_in_reverse() {
    let back = after(Motion::default(), Ride { speed: -0.1, throttle: -1.0, ..FAST }, 1.0);
    assert!(back.pose().roll > PI, "{}", back.pose().roll);
}

#[test]
fn a_hard_brake_locks_the_wheels() {
    let before = riding();
    let after = after(before, Ride { throttle: -1.0, ..FAST }, 0.5);
    assert_eq!(before.pose().roll, after.pose().roll);
}

#[test]
fn a_soft_brake_lets_the_wheels_roll() {
    let before = riding();
    let after = before.later(&Ride { throttle: -0.5, ..FAST }, STEP);
    assert!(before.pose().roll != after.pose().roll);
}

#[test]
fn the_front_wheel_points_along_the_path() {
    for speed in [2.0, 6.0, TOP_SPEED] {
        let ride = in_a_turn(speed, 1.0);
        let angle = after(Motion::default(), ride, 2.0).pose().handlebar;
        let path = (WHEELBASE * ride.turning / speed).atan();
        assert!((angle - path).abs() < 1e-3, "{angle} is not {path} at {speed} m/s");
    }
}

#[test]
fn the_handlebar_turns_the_same_way_in_reverse() {
    assert!(steering_angle(&OTHERS, -3.0, 1.0) > 0.0 && steering_angle(&OTHERS, -3.0, -1.0) < 0.0);
}

#[test]
fn the_handlebar_turns_before_the_bike_moves() {
    assert!(steering_angle(&OTHERS, 0.0, 1.0) > 0.3);
}

#[test]
fn the_bike_leans_into_a_turn_and_more_at_speed() {
    let lean = |speed, steer| after(Motion::default(), in_a_turn(speed, steer), 2.0).pose().lean;
    assert!(lean(5.0, 1.0) > 0.1 && lean(TOP_SPEED, 1.0) > lean(5.0, 1.0));
    assert!((lean(5.0, 1.0) + lean(5.0, -1.0)).abs() < 1e-6);
    assert!(lean(TOP_SPEED, 1.0) < LEANING.most);
}

#[test]
fn a_left_lean_tips_the_bike_to_the_left_around_its_wheels() {
    let look = Pose { lean: 0.3, ..Pose::default() }.look();
    assert!((look * Vec3::Y).x < -0.2);
    assert_eq!(look.translation, Vec3::NEG_Y * bike::SIZE.y / 2.0);
}

#[test]
fn a_landing_presses_the_body_down_then_the_bike_calms() {
    let landing = Motion { climb: -2.0, ..riding() };
    let landed = after(landing, FAST, 0.1);
    assert!(landed.pose().body < -0.02, "{}", landed.pose().body);
    let calm = after(landed, FAST, 2.0).pose();
    assert!(calm.body.abs() < 1e-3 && calm.hop == 0.0, "{calm:?}");
}

#[test]
fn the_swingarm_and_the_springs_follow_the_rear_wheel() {
    use super::parts::Part;
    let moved = |part, body| {
        let rest = Transform::default();
        Pose { body, ..Pose::default() }.part(&MovingPart { part, rest, slide: 1.0, back: Vec3::X })
    };
    for body in [-0.06, 0.0, 0.06] {
        let axle = moved(Part::Swingarm, body).transform_point(Vec3::X * SWINGARM);
        let wheel = moved(Part::Wheel, body).translation;
        assert!((axle.y - wheel.y).abs() < 1e-4, "{axle} and {wheel}");
        let spring = moved(Part::Shock, body).transform_point(Vec3::NEG_Y * SHOCK);
        assert_eq!(spring.y < -SHOCK, body > 0.0, "a body that rises pulls the spring");
    }
}

#[test]
fn the_hardest_landing_stays_inside_the_suspension() {
    let mut motion = Motion { climb: -20.0, ..riding() };
    for _ in 0..200 {
        motion = motion.later(&FAST, STEP);
        assert!(motion.pose().body.abs() <= SUSPENSION.most);
        assert!(motion.pose().hop < 0.12, "{} m", motion.pose().hop);
    }
}

#[test]
fn people_jump_on_a_bump_and_land_on_their_seat() {
    let jump = poses(Ride { climb: 2.0, ..FAST }, 1.0);
    assert!(jump.iter().any(|pose| pose.hop > 0.01));
    assert!(jump.iter().all(|pose| pose.hop >= 0.0));
    assert_eq!(jump.last().map(|pose| pose.hop), Some(0.0));
}

/// On a road that never stops shaking, nobody rises higher with each jolt.
#[test]
fn people_in_the_air_are_not_thrown_up_again() {
    let mut motion = riding();
    let mut back_on_the_seat = 0;
    for step in 0..600 {
        let climb = if step % 2 == 0 { 2.0 } else { -2.0 };
        motion = motion.later(&Ride { climb, ..FAST }, STEP);
        assert!(motion.pose().hop < 0.12, "{} m after {step} steps", motion.pose().hop);
        back_on_the_seat += u32::from(motion.pose().hop == 0.0);
    }
    assert!(back_on_the_seat > 10, "{back_on_the_seat} times");
}

#[test]
fn nobody_jumps_on_a_small_bump() {
    let ride = poses(Ride { climb: 0.6, ..FAST }, 1.0);
    assert!(ride.iter().all(|pose| pose.hop == 0.0));
}

#[test]
fn people_bend_forward_under_the_brakes_and_sit_up_after() {
    let mut motion = riding();
    let mut ride = Ride { throttle: -1.0, ..FAST };
    while ride.speed > 0.0 {
        ride.speed = benskin_sim::riding::next_speed(ride.speed, -1.0, STEP).max(0.0);
        motion = motion.later(&ride, STEP);
    }
    assert!(motion.pose().sway > 0.1, "{}", motion.pose().sway);
    assert!(after(motion, ride, 3.0).pose().sway.abs() < 1e-3);
}

#[test]
fn a_bent_head_is_ahead_of_its_seat() {
    let seated = Seated { seat: Vec3::Y, height: 1.0 };
    let person = Pose { sway: 0.3, ..Pose::default() }.person(seated);
    assert!((person * (Vec3::Y / 2.0)).z < -0.2);
    assert!((person * (Vec3::NEG_Y / 2.0)).distance(Vec3::Y * 0.5) < 1e-6);
}

#[test]
fn people_lean_with_the_bike() {
    let pose = Pose { lean: 0.3, body: 0.02, ..Pose::default() };
    let person = pose.person(Seated { seat: Vec3::Y, height: 1.0 });
    assert!((person * (Vec3::NEG_Y / 2.0)).distance(pose.look() * Vec3::Y) < 1e-6);
    assert!(person.rotation.angle_between(pose.look().rotation) < 1e-3);
}

#[test]
fn the_stand_goes_down_when_the_driver_gets_off_and_up_again() {
    let parked = Ride { speed: 0.0, throttle: 0.0, on_stand: true, ..FAST };
    let down = after(Motion::default(), parked, 1.0);
    assert_eq!(down.pose().stand, 0.0);
    assert_eq!(after(down, Ride { on_stand: false, ..parked }, 1.0).pose().stand, FOLDED);
}

#[test]
fn a_bike_that_stops_leans_on_the_left_foot_of_its_driver() {
    let stopped = Ride { speed: 0.0, throttle: 0.0, ..FAST };
    let stands = after(riding(), stopped, 2.0);
    assert_eq!((riding().pose().foot, stands.pose().foot), (0.0, 1.0));
    assert!(stands.pose().lean > 0.05, "it leans by {}", stands.pose().lean);
    let parked = after(stands, Ride { on_stand: true, ..stopped }, 2.0).pose();
    assert_eq!(parked.foot, 0.0);
    assert!(parked.lean.abs() < 0.01, "a bike on its stand leans by {}", parked.lean);
}

#[test]
fn a_wheel_never_rolls_back_between_two_steps() {
    let last = Pose { roll: TAU - 0.1, ..Pose::default() };
    let next = Pose { roll: 0.3, ..Pose::default() };
    let halfway = last.towards(next, 0.5).roll;
    assert!((halfway - TAU - 0.1).abs() < 1e-5, "{halfway}");
}
