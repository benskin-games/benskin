//! The thief on foot: he comes to the bike, stays beside it, and runs away with empty hands.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{News, What};
use crate::{
    bike::{self, Bike},
    ground::Shape,
    in_view::InView,
    on_foot::{HEIGHT, OnFoot},
    stir::Wades,
};

/// He comes from this far, in metres: he is beside the bike before he touches it.
const COMES_FROM: f32 = 8.0;
/// Where he stands, from the middle of the bike, in metres.
const BESIDE: f32 = 0.95;
/// As his model walks and runs, in metres per second.
const WALKS: f32 = 1.44;
const RUNS: f32 = 5.02;
/// He is gone after this long, in seconds.
const RUNS_FOR: f32 = 9.0;
/// The same while the camera shows him: from there he is a few pixels high.
const SEEN_RUNS_FOR: f32 = 24.0;
/// How many ways to the bike he looks at.
const WAYS: u16 = 12;

/// Someone who wants the bike of the player.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Wades = Wades::RUNNER)]
pub struct Thief {
    /// Where he goes, on the ground.
    to: Vec2,
    /// Which way he came from, and leaves again.
    out: Vec2,
    /// How long ago he gave up, in seconds.
    leaves: Option<f32>,
}

impl Thief {
    /// Whether he runs away with empty hands.
    #[must_use]
    pub fn gave_up(&self) -> bool {
        self.leaves.is_some()
    }

    /// Someone who just lost the bike at `at`, and runs away from the driver.
    pub(super) fn runs_away(at: Vec3, driver: Vec3) -> impl Bundle {
        let out = (at - driver).xz().normalize_or(Vec2::X);
        let thief = Self { to: at.xz(), out, leaves: Some(0.0) };
        (Name::new("Thief"), thief, Transform::from_translation(at), Visibility::default())
    }
}

pub(super) fn come(
    mut commands: Commands,
    mut news: MessageReader<News>,
    (shape, spatial): (Res<Shape>, SpatialQuery),
    bike: Single<Entity, With<Bike>>,
    walker: Option<Single<&Transform, With<OnFoot>>>,
    mut thieves: Query<(Entity, &mut Thief)>,
) {
    for News { what, at } in news.read() {
        match what {
            What::SomeoneCame => {
                let middle = at.with_y(shape.0.height(at.x, at.z) + HEIGHT / 2.0);
                let filter = SpatialQueryFilter::from_excluded_entities([*bike]);
                let room = |out: Dir3| {
                    let hit = spatial.cast_ray(middle, out, COMES_FROM, true, &filter);
                    hit.map_or(COMES_FROM, |hit| hit.distance)
                };
                let driver = walker.as_ref().map_or(middle, |walker| walker.translation);
                // The freest way, and of those the one that the driver sees best: not behind him.
                let best = (0..WAYS)
                    .map(|way| {
                        Vec2::from_angle(f32::from(way) * std::f32::consts::TAU / f32::from(WAYS))
                    })
                    .filter_map(|out| Some((out, Dir3::new(Vec3::new(out.x, 0.0, out.y)).ok()?)))
                    .map(|(out, ray)| (out, room(ray), out.dot((middle - driver).xz())))
                    .max_by(|one, other| one.1.total_cmp(&other.1).then(one.2.total_cmp(&other.2)));
                let Some((out, room, _)) = best else { continue };
                let from = at.xz() + out * (room - 0.5).max(BESIDE);
                commands.spawn((
                    Name::new("Thief"),
                    Thief { to: at.xz() + out * BESIDE, out, leaves: None },
                    Transform::from_xyz(from.x, middle.y, from.y)
                        .with_rotation(bike::looking(-out)),
                    Visibility::default(),
                ));
            }
            What::GaveUp => {
                for (_, mut thief) in &mut thieves {
                    thief.leaves.get_or_insert(0.0);
                }
            }
            What::RodeOff => thieves.iter().for_each(|it| commands.entity(it.0).despawn()),
            What::Noise | What::CameBack | What::Gone => {}
        }
    }
}

pub(super) fn walk(
    mut commands: Commands,
    time: Res<Time>,
    (shape, seen): (Res<Shape>, Option<Res<InView>>),
    parked: Query<(), With<super::Waits>>,
    mut thieves: Query<(Entity, &mut Thief, &mut Transform)>,
) {
    let seconds = time.delta_secs();
    for (entity, mut thief, mut place) in &mut thieves {
        // The driver got on again before the thief gave up.
        if parked.is_empty() {
            thief.leaves.get_or_insert(0.0);
        }
        let at = place.translation.xz();
        let next = if let Some(since) = &mut thief.leaves {
            *since += seconds;
            // He runs on while the player still looks at him.
            let is_seen = seen.as_ref().is_some_and(|it| it.sees(at));
            if *since > if is_seen { SEEN_RUNS_FOR } else { RUNS_FOR } {
                commands.entity(entity).despawn();
                continue;
            }
            at + thief.out * RUNS * seconds
        } else {
            at.move_towards(thief.to, WALKS * seconds)
        };
        if next != at {
            place.translation =
                Vec3::new(next.x, shape.0.height(next.x, next.y) + HEIGHT / 2.0, next.y);
            place.rotation = bike::looking(next - at);
        }
    }
}
