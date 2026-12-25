use super::*;

/// The driver, who stands with his arms down.
pub(crate) const STANDS: [Vec3; POINTS] = [
    Vec3::new(0.0, 0.96, -0.04),
    Vec3::new(0.0, 1.4, -0.05),
    Vec3::new(0.0, 1.73, -0.02),
    Vec3::new(0.2, 1.36, -0.05),
    Vec3::new(0.24, 1.17, -0.08),
    Vec3::new(0.26, 0.95, -0.02),
    Vec3::new(-0.2, 1.36, -0.05),
    Vec3::new(-0.24, 1.17, -0.08),
    Vec3::new(-0.26, 0.95, -0.02),
    Vec3::new(0.1, 0.87, -0.04),
    Vec3::new(0.14, 0.5, 0.04),
    Vec3::new(0.16, 0.13, 0.0),
    Vec3::new(-0.1, 0.87, -0.04),
    Vec3::new(-0.14, 0.5, 0.04),
    Vec3::new(-0.16, 0.13, 0.0),
];

fn flat(at: Vec3, thick: f32) -> Vec3 {
    off_the_ground(at, thick, 0.0)
}

fn thrown(speed: f32, seconds: f32) -> Body {
    let mut body = Body::new(STANDS, Vec3::new(0.0, 1.0, speed), Vec3::Z * speed * 0.3);
    for _ in 0..(seconds / STEP) as usize {
        body.step(&flat);
    }
    body
}

#[test]
fn whoever_stands_straight_looks_ahead() {
    assert!((trunk(&STANDS) * Vec3::Z).distance(Vec3::Z) < 0.1);
}

#[test]
fn the_bones_keep_their_length() {
    for seconds in [0.2, 0.6, 1.5] {
        let body = thrown(8.0, seconds);
        for (from, to) in LIMBS {
            let (now, was) = [body.points(), &STANDS].map(|it| it[from].distance(it[to])).into();
            assert!((now - was).abs() < 0.12 * was, "{from}-{to}: {now} after {was}");
        }
    }
}

#[test]
fn nobody_sinks_into_the_ground() {
    for seconds in [0.3, 0.8, 2.0] {
        let lowest = thrown(8.0, seconds).points().iter().map(|it| it.y).fold(9.0, f32::min);
        assert!(lowest > 0.0, "{lowest}");
    }
}

#[test]
fn a_body_lies_down_and_comes_to_rest() {
    let mut body = thrown(6.0, 2.5);
    let before = body.clone();
    assert!(body.points()[2].y < 0.6, "{:?}", body.points());
    body.step(&flat);
    for (now, was) in body.points().iter().zip(before.points()) {
        assert!(now.distance(*was) / STEP < 0.5, "{} m/s", now.distance(*was) / STEP);
    }
}

#[test]
fn whoever_lies_there_for_long_stirs_and_stays_flat() {
    let mut body = thrown(6.0, 1.5);
    let mut stirred = 0.0_f32;
    for step in 0..1_000 {
        if step % 150 == 0 {
            body.stirs(step / 150);
        }
        let before = body.points()[2].y;
        body.step(&flat);
        stirred = stirred.max((body.points()[2].y - before) / STEP);
        let highest = body.points().iter().map(|it| it.y).fold(f32::MIN, f32::max);
        assert!(highest < 0.55, "{highest} m at step {step}: {:?}", body.points());
    }
    assert!(stirred > 0.05, "the head only moves at {stirred} m/s");
}

#[test]
fn knees_never_stay_bent_to_the_side() {
    // Someone whose shins were dragged to one side while they slid.
    let mut points = STANDS.map(|it| Vec3::new(it.x, 0.1 - it.z, it.y));
    for (knee, foot) in [(10, 11), (13, 14)] {
        let shin = points[foot] - points[knee];
        points[foot] = points[knee] + Quat::from_rotation_y(0.9) * shin;
    }
    let mut body = Body::new(points, Vec3::ZERO, Vec3::ZERO);
    (0..120).for_each(|_| body.step(&flat));
    for leg in [(9, 10, 11), (12, 13, 14)] {
        let bent = aside(body.points(), leg, body.trunk() * Vec3::Z).length();
        assert!(bent < 2.0 * ASIDE, "{bent} m to the side: {:?}", body.points());
    }
}

#[test]
fn who_is_thrown_faster_flies_further() {
    let [slow, fast] = [3.0, 9.0].map(|speed| thrown(speed, 2.0).points()[HIPS].z);
    assert!(0.5 < slow && slow + 1.0 < fast && fast < 12.0, "{slow} m and {fast} m");
}

/// Someone who sits: the knees are ahead of the hips.
fn sitting() -> [Vec3; POINTS] {
    let mut points = STANDS;
    for (thigh, knee, foot) in [(9, 10, 11), (12, 13, 14)] {
        let (upper, lower) =
            (points[thigh].distance(points[knee]), points[knee].distance(points[foot]));
        points[knee] = points[thigh] + Vec3::Z * upper;
        points[foot] = points[knee] + Vec3::NEG_Y * lower;
    }
    points
}

#[test]
fn whoever_sat_on_a_bike_does_not_fall_folded_at_the_hips() {
    let mut body = Body::new(sitting(), Vec3::new(0.0, 2.0, 6.0), Vec3::new(1.0, 0.0, 2.0));
    let folded = |body: &Body, knee: usize| {
        let it = body.points();
        (it[NECK] - it[HIPS]).angle_between(it[knee] - it[HIPS]).to_degrees()
    };
    assert!(folded(&body, 10) < 120.0);
    for step in 0..180 {
        body.step(&flat);
        let widest = folded(&body, 10).max(folded(&body, 13));
        assert!(step < 60 || widest > 140.0, "{widest} degrees at step {step}");
    }
}

#[test]
fn nobody_stays_up_against_the_side_of_a_car() {
    let mut body = Body::new(sitting(), Vec3::new(0.0, 1.5, 6.0), Vec3::new(1.0, 0.0, 2.0));
    let car = |at: Vec3, thick: f32| {
        let side = if at.y < 1.4 { (0.9 - thick - at.z).min(0.0) } else { 0.0 };
        off_the_ground(at, thick, 0.0) + Vec3::Z * side
    };
    (0..180).for_each(|_| body.step(&car));
    assert!(body.points()[NECK].y < 0.8, "{:?}", body.points());
}
