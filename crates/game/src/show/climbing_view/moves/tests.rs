use super::*;

const GROUND: f32 = -0.5;
/// How long the thigh and the shin are, in metres.
const BONE: f32 = 0.4;

/// A plain body with these ankles, whose knees point ahead.
fn body(hips: Vec3, feet: [Vec3; 2]) -> Body<'static> {
    let hip = |side: f32| hips + Vec3::new(side * 0.09, -0.09, 0.0);
    let knee = |foot: Vec3, side: f32| {
        let half = (foot - hip(side)) / 2.0;
        let ahead = Vec3::NEG_Z.reject_from(half).normalize();
        hip(side) + half + ahead * (BONE * BONE - half.length_squared()).max(0.0).sqrt()
    };
    let arm = |side: f32, down: f32| hips + Vec3::new(side * 0.2, 0.5 - down, -down / 2.0);
    Body::of(&[
        ("Hips", None, hips),
        ("LeftUpLeg", Some(0), hip(-1.0)),
        ("LeftLeg", Some(1), knee(feet[0], -1.0)),
        ("LeftFoot", Some(2), feet[0]),
        ("RightUpLeg", Some(0), hip(1.0)),
        ("RightLeg", Some(4), knee(feet[1], 1.0)),
        ("RightFoot", Some(5), feet[1]),
        ("LeftArm", Some(0), arm(-1.0, 0.0)),
        ("LeftForeArm", Some(7), arm(-1.0, 0.2) + Vec3::Z * 0.1),
        ("LeftHand", Some(8), arm(-1.0, 0.4)),
        ("RightArm", Some(0), arm(1.0, 0.0)),
        ("RightForeArm", Some(10), arm(1.0, 0.2) + Vec3::Z * 0.1),
        ("RightHand", Some(11), arm(1.0, 0.4)),
    ])
}

fn astride() -> Body<'static> {
    let foot = |side: f32| Vec3::new(side * 0.21, GROUND + 0.43, 0.2);
    body(Vec3::new(0.0, GROUND + 0.95, 0.27), [foot(-1.0), foot(1.0)])
}

fn standing(side: f32) -> Body<'static> {
    let foot = |aside: f32| Vec3::new(side * 0.75 + aside * 0.12, GROUND + 0.12, 0.2);
    body(Vec3::new(side * 0.75, GROUND + 0.9, 0.2), [foot(-1.0), foot(1.0)])
}

fn way(side: f32, in_front: bool) -> Way {
    Way { side, in_front, holds: None, drives: false }
}

/// Every way to go over the seat.
fn ways() -> impl Iterator<Item = Way> {
    [(-1.0, false), (1.0, false), (-1.0, true), (1.0, true)].into_iter().flat_map(
        |(side, in_front)| [false, true].map(|drives| Way { drives, ..way(side, in_front) }),
    )
}

fn ankles(body: &Body) -> [Vec3; 2] {
    ["LeftFoot", "RightFoot"].map(|foot| body.seen(foot).unwrap_or_default().translation)
}

#[test]
fn it_starts_on_their_feet_and_ends_on_the_seat() {
    for side in [-1.0, 1.0] {
        for (share, end) in [(0.0, standing(side)), (1.0, astride())] {
            let now = climb(&astride(), &standing(side), way(side, false), share).unwrap();
            for (now, end) in ankles(&now).into_iter().zip(ankles(&end)) {
                assert!(now.distance(end) < 0.03, "{now} is not {end} at {share}");
            }
        }
    }
}

#[test]
fn the_far_foot_passes_over_the_seat_and_the_near_one_stays() {
    for way in ways() {
        let side = way.side;
        for step in 0..=100_u8 {
            let share = f32::from(step) / 100.0;
            let now = climb(&astride(), &standing(side), way, share).unwrap();
            let feet = ankles(&now);
            let (near, far) = if side < 0.0 { (feet[0], feet[1]) } else { (feet[1], feet[0]) };
            if far.x.abs() < 0.12 {
                assert!(far.y > GROUND + 0.9, "{far} goes through the seat at {share} of {way:?}");
            }
            assert!(near.x * side > 0.15, "{near} changes sides at {share}");
        }
    }
}

#[test]
fn nothing_jumps() {
    for way in ways() {
        let at = |step: u8| {
            let share = f32::from(step) / 100.0;
            ankles(&climb(&astride(), &standing(way.side), way, share).unwrap())
        };
        for step in 1..=100_u8 {
            for (before, now) in at(step - 1).into_iter().zip(at(step)) {
                assert!(before.distance(now) < 0.08, "{before} to {now} at {step} of {way:?}");
            }
        }
    }
}

/// How far a hip and a knee go in a healthy adult, in degrees.
const BACK: f32 = 20.0;
const AHEAD: f32 = 125.0;
const OUT: f32 = 60.0;
const ACROSS: f32 = 30.0;
const TURNS: f32 = 50.0;
const KNEE: f32 = 145.0;

/// What a person can't do with this leg, if there is something. `hand` is 1 for the left leg.
fn impossible(body: &Body, leg: Limb, hand: f32) -> Option<String> {
    let hips = body.seen("Hips")?.rotation.inverse();
    let [hip, knee, ankle] = leg.map(|bone| body.seen(bone).unwrap_or_default().translation);
    let (thigh, shin) = (hips * (knee - hip).normalize(), hips * (ankle - knee).normalize());
    let bent = thigh.angle_between(shin).to_degrees();
    let ahead = thigh.z.atan2(-thigh.y).to_degrees();
    let back = -thigh.z.asin().to_degrees();
    let out = (thigh.x * hand).asin().to_degrees();
    let straight = Quat::from_rotation_arc(Vec3::NEG_Y, thigh) * Vec3::Z;
    let turned = straight.angle_between((-shin).reject_from(thigh)).to_degrees();
    let possible = back < BACK
        && (thigh.z < 0.0 || ahead < AHEAD)
        && (-ACROSS..OUT).contains(&out)
        && bent < KNEE
        && (bent < 25.0 || turned < TURNS);
    let angles = format!(
        "ahead {ahead:.0}, back {back:.0}, out {out:.0}, turned {turned:.0}, knee {bent:.0}"
    );
    (!possible).then_some(angles)
}

#[test]
fn a_person_can_do_it() {
    for way in ways() {
        for step in 0..=100_u8 {
            let share = f32::from(step) / 100.0;
            let now = climb(&astride(), &standing(way.side), way, share).unwrap();
            for (leg, hand) in [(LEFT_LEG, 1.0), (RIGHT_LEG, -1.0)] {
                let wrong = impossible(&now, leg, hand);
                assert!(wrong.is_none(), "{} at {share} of {way:?}: {wrong:?}", leg[0]);
            }
        }
    }
}
