use super::*;

mod line;
mod meeting;
mod signals;
mod speed;

/// Time between two choices.
const BEAT: f32 = 0.1;

/// What stands or moves on the road, seen from where the rider starts.
#[derive(Default, Clone)]
struct Scene {
    hazards: Vec<Hazard>,
    bikes: Vec<OtherBike>,
    client: Option<f32>,
}

/// One moment of a ride, after the choice.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moment {
    across: f32,
    along: f32,
    speed: f32,
    choice: Choice,
}

/// Rides straight at the chosen line, without the handling of a real bike. The other bikes keep
/// their speed.
fn ride(rider: &mut Rider, scene: &Scene, seconds: f32) -> Vec<Moment> {
    let (mut across, mut along, mut speed) = (rider.home(), 0.0, rider.manner().pace());
    let beats = (seconds / BEAT) as u16;
    (0..beats)
        .map(|beat| {
            let time = f32::from(beat) * BEAT;
            let seen = |ahead: f32| ahead - along;
            let hazards: Vec<_> =
                scene.hazards.iter().map(|h| Hazard { ahead: seen(h.ahead), ..*h }).collect();
            let bikes: Vec<_> = scene
                .bikes
                .iter()
                .map(|b| OtherBike { ahead: seen(b.ahead + b.speed * time), ..*b })
                .collect();
            let sight = Sight {
                across,
                speed,
                hazards: &hazards,
                bikes: &bikes,
                client: scene.client.map(seen),
            };
            let choice = rider.choose(&sight, BEAT);
            across += (choice.line - across).clamp(-0.3, 0.3);
            speed = crate::riding::speed_towards(speed, choice.speed, choice.brakes, BEAT);
            along += speed * BEAT;
            Moment { across, along, speed, choice }
        })
        .collect()
}

fn pothole(across: f32, ahead: f32) -> Hazard {
    Hazard { kind: HazardKind::Pothole, across, ahead, half_width: 0.6 }
}

fn goat(across: f32, ahead: f32) -> Hazard {
    Hazard { kind: HazardKind::Goat, across, ahead, half_width: 0.5 }
}

fn bike(across: f32, ahead: f32, speed: f32) -> OtherBike {
    OtherBike {
        across,
        ahead,
        half_width: 0.3,
        speed,
        faces_me: speed < 0.0,
        plea: Plea::default(),
        signals: Signals::default(),
    }
}

/// Bikes side by side over the whole road.
fn wall(ahead: f32, speed: f32) -> Vec<OtherBike> {
    (-3..=3i8).map(|across| bike(f32::from(across), ahead, speed)).collect()
}

fn points_to(signals: &Signals, side: Side) -> bool {
    signals.arm_out == Some(side) || signals.head == Some(side)
}

/// The choices of a rider for whom nothing changes.
fn choices(rider: &mut Rider, sight: &Sight, seconds: f32) -> Vec<Choice> {
    (0..(seconds / BEAT) as u16).map(|_| rider.choose(sight, BEAT)).collect()
}

#[test]
fn eight_riders_never_choose_more_than_two_at_a_time() {
    for step in (0..64).chain(u32::MAX - 64..=u32::MAX) {
        assert!((0..8).filter(|&rider| chooses(step, rider)).count() <= 2);
    }
}

#[test]
fn a_rider_chooses_about_ten_times_a_second() {
    for rider in 0..8 {
        let choices = (0..64).filter(|&step| chooses(step, rider)).count();
        assert!((10..=11).contains(&choices), "{choices}");
    }
}
