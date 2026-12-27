//! The camera that follows the bike or the driver on foot.

use avian3d::prelude::{LinearVelocity, RigidBody, Sensor, SpatialQuery, SpatialQueryFilter};
use benskin_streaming::plugin::StreamingViewer;
use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, DebandDither, Tonemapping},
};

use crate::{
    bike::{self, Bike},
    bike_motion::{Moving, Pose},
    camera::{CameraMode, Shot},
    climbing::Climbs,
    flight::Stance,
    look::{self, Look as CameraLook, LookInput, LookSettings},
    mirror::{Eye, seen_by_the_player},
    on_foot::{self, OnFoot},
    river_level::RiverLevel,
    settings_page::Page,
    stand_up, textures,
    thrown::Thrown,
    travel::{Over, Stays},
};

use super::jolt::Jolt;

/// How fast the camera follows the bike and its turns, per second.
const CAMERA_STIFFNESS: f32 = 5.0;
/// How fast the camera follows the mouse or the stick, per second: it evens out a nervous hand.
const LOOK_STIFFNESS: f32 = 12.0;
/// The middle of the driver's chest on a bike at rest, as high as his hands: above the ground, and
/// behind the middle of the bike, in metres.
const CHEST: Vec3 = Vec3::new(0.0, 1.1, 0.2);
/// The middle of his head is this far above it, in metres.
const NECK: f32 = 0.38;
/// How far in front of it he sees from: far enough for his own face to stay out of the picture.
const EYES: f32 = 0.15;
/// How much of the lean of the bike his head follows: all of it would turn the horizon too much.
const HEAD_LEAN: f32 = 0.4;
/// He looks a little down, at the road and his handlebar, in radians.
const EYES_DOWN: f32 = 0.3;
/// The vertical angle of the picture, in radians, and the wider one from the eyes of the driver.
const FIELD: f32 = std::f32::consts::FRAC_PI_4;
const DRIVER_FIELD: f32 = 1.25;
/// How far the camera stays from a wall or the ground in its way, in metres.
const CAMERA_CLEARANCE: f32 = 0.35;
/// How far behind itself the camera looks for ground or a wall that it would come too close to, in
/// metres.
const CAMERA_FEELER: f32 = 3.0;
/// A post nearer to the camera than this would cover a third of the picture for a moment, as the camera
/// swings past it. The camera goes in front of it instead, by the same distance, in metres.
const BESIDE_A_POST: f32 = 0.6;
/// Closest the camera comes to the bike when something is in its way, in metres.
const CLOSEST_CAMERA: f32 = 0.05;
/// A roof this low over the middle of the bike is in the way of the usual camera, in metres.
const LOW_ROOF: f32 = 4.0;
/// A roof is at least this wide, in metres.
const WIDER_THAN_A_BEAM: f32 = 0.6;
/// How far a camera close behind the driver looks down at him, for each metre between them.
const LOOKS_DOWN: f32 = 0.6;
/// A camera this close to its target looks straight at it, in metres.
const TOO_CLOSE: f32 = 0.2;
/// A bike slower than this is stopped, in metres per second.
const BIKE_STOPPED: f32 = 0.1;

/// How the light becomes a colour of the screen: as film does it, deep in the shade and soft where it
/// is bright.
const LIKE_A_PHOTO: Tonemapping = Tonemapping::AcesFitted;
/// Film makes everything darker, so it gets this much more light, in stops.
const MORE_LIGHT: f32 = 0.7;
/// Film also makes colours stronger. The red earth is strong enough.
const PALER: f32 = 0.92;

/// The light and the colours of the film.
fn developed() -> ColorGrading {
    let global = ColorGradingGlobal { exposure: MORE_LIGHT, post_saturation: PALER, ..default() };
    ColorGrading { global, ..default() }
}

pub(super) fn spawn_camera(mut commands: Commands) {
    let shot = CameraMode::Behind.shot();
    let target = shot.target();
    let place = Transform::from_translation(target + shot.arm(0.0, Vec2::ZERO));
    commands.spawn((
        Camera3d::default(),
        Stays,
        Projection::Perspective(PerspectiveProjection { fov: FIELD, ..default() }),
        (LIKE_A_PHOTO, DebandDither::Disabled, developed()),
        seen_by_the_player(),
        place.looking_at(target, Vec3::Y),
        StreamingViewer::new(textures::LOOKAHEAD),
    ));
}

pub(super) fn look_around(
    time: Res<Time>,
    input: Res<LookInput>,
    settings: Res<LookSettings>,
    bike: Option<Single<&LinearVelocity, With<Bike>>>,
    mut look: ResMut<CameraLook>,
) {
    // On foot the bike stands still, so the view stays where the player turned it: that is ahead.
    let moving = bike.is_some_and(|speed| speed.length() > BIKE_STOPPED);
    let next = look::step(*look, *input, *settings, moving, time.delta_secs());
    if *look != next {
        *look = next;
    }
}

/// The bike with its place and how it leans, without the camera.
type BikePlace<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, Option<&'static Moving>),
    (With<Bike>, Without<Camera3d>),
>;

/// How the picture shakes, and whether the driver lost his seat.
#[derive(SystemParam)]
pub(crate) struct Crash<'w, 's> {
    jolt: Res<'w, Jolt>,
    thrown: Query<'w, 's, (), With<Thrown>>,
}

/// The driver off the bike.
type Walker = (Entity, &'static OnFoot, &'static Transform, Option<&'static Climbs>);

/// Where the camera is on its way around the bike. It moves along a circle: a straight way to the
/// other side would pass through the bike.
pub(crate) struct Orbit {
    /// The place of the bike that the camera has caught up with.
    bike: Vec3,
    /// Direction of the bike that the camera has caught up with, in radians.
    heading: f32,
    look: Vec2,
    looks_back: bool,
    /// Share of its distance that the camera has, less than 1 after a wall in its way.
    reach: f32,
    /// On its way to the shot of the mode that the player chose.
    shot: Shot,
    /// How far the picture turns aside to show the bike beside the settings page, in radians.
    aside: f32,
}

impl Orbit {
    /// Keeps its place behind the bike on the metres of the next map.
    fn ride_over(&mut self, over: &Over) {
        self.bike = over.place(self.bike);
        let ahead = over.turn() * Quat::from_rotation_y(self.heading) * Vec3::NEG_Z;
        self.heading = (-ahead.x).atan2(-ahead.z);
    }

    /// Follows a bike at `bike` for `seconds`.
    pub(super) fn follow(
        &mut self,
        bike: Vec3,
        heading: f32,
        look: &CameraLook,
        shot: Shot,
        seconds: f32,
    ) {
        let blend = |stiffness: f32| 1.0 - (-stiffness * seconds).exp();
        let bike_blend = blend(CAMERA_STIFFNESS);
        self.bike = self.bike.lerp(bike, bike_blend);
        self.heading += look::wrap_half_turn(heading - self.heading) * bike_blend;
        self.reach += (1.0 - self.reach) * bike_blend;
        self.shot = self.shot.towards(shot, bike_blend);
        let asked = Vec2::new(look.yaw(), look.pitch());
        // Looking back is a glance: the camera cuts there and back.
        if self.looks_back == look.back() {
            let way = Vec2::new(look::wrap_half_turn(asked.x - self.look.x), asked.y - self.look.y);
            self.look += way * blend(LOOK_STIFFNESS);
        } else {
            self.look = asked;
            self.looks_back = look.back();
        }
    }
}

/// Time for the camera. It still moves behind the settings page, which stops the ride, so that the
/// player sees each camera there.
#[derive(SystemParam)]
pub(crate) struct CameraClock<'w> {
    ride: Res<'w, Time<Virtual>>,
    game: Res<'w, Time>,
    real: Res<'w, Time<Real>>,
    steps: Res<'w, Time<Fixed>>,
}

impl CameraClock<'_> {
    fn seconds(&self) -> f32 {
        if self.ride.is_paused() {
            self.real.delta_secs().min(self.ride.max_delta().as_secs_f32())
        } else {
            self.game.delta_secs()
        }
    }
}

pub(crate) fn follow(
    (clock, crash, over, stance): (CameraClock, Crash, Option<Res<Over>>, Option<Res<Stance>>),
    (look, mode, page): (Res<CameraLook>, Res<CameraMode>, Option<Res<Page>>),
    bike: BikePlace,
    walker: Option<Single<Walker, Without<Camera3d>>>,
    camera: Single<(&mut Transform, &mut Projection), Eye>,
    mut orbit: Local<Option<Orbit>>,
    (spatial, solids, water): (SpatialQuery, Solids, RiverLevel),
) {
    let (bike_entity, bike, moving) = *bike;
    let (mut camera, mut projection) = camera.into_inner();
    let walker = walker.map(|walker| *walker);
    let (place, heading) = match walker {
        // As high above the ground as the middle of the bike.
        Some((_, driver, place, climbs)) => {
            let down = Vec3::Y * (on_foot::HEIGHT - bike::SIZE.y) / 2.0;
            let seated = climbs.and_then(Climbs::share).unwrap_or_default();
            let share = EasingCurve::new(0.0, 1.0, EaseFunction::SmoothStep).sample_clamped(seated);
            ((place.translation - down).lerp(bike.translation, share), driver.view)
        }
        // Without the pitch of the bike, or each bump would swing the camera.
        None => {
            let ahead = bike::heading(bike);
            (bike.translation, (-ahead.x).atan2(-ahead.z))
        }
    };
    let from_his_eyes = *mode == CameraMode::Driver && walker.is_none() && crash.thrown.is_empty();
    let orbit = orbit.get_or_insert_with(|| {
        let look = Vec2::new(look.yaw(), look.pitch());
        let shot = CameraMode::Behind.shot();
        let bike = camera.translation - shot.target() - shot.arm(heading, look);
        Orbit { bike, heading, look, looks_back: false, reach: 1.0, shot, aside: 0.0 }
    });
    if let Some(over) = over.filter(DetectChanges::is_changed) {
        orbit.ride_over(&over);
    }
    let seconds = clock.seconds();
    let own = walker.map(|walker| walker.0).into_iter().chain([bike_entity]);
    let filter = SpatialQueryFilter::default().with_excluded_entities(own);
    let stands = |entity| solids.get(entity).is_ok_and(RigidBody::is_static);
    let has_a_roof = |at: Vec3| {
        spatial.cast_ray_predicate(at, Dir3::Y, LOW_ROOF, true, &filter, &stands).is_some()
    };
    // A wire or the beam of a gate is over one of the two at most.
    let ahead = Quat::from_rotation_y(heading) * Vec3::NEG_Z * WIDER_THAN_A_BEAM;
    let is_inside = has_a_roof(place) && has_a_roof(place + ahead);
    let shot = if is_inside { mode.shot().under_a_roof() } else { mode.shot() };
    orbit.follow(place, heading, &look, shot, seconds);

    let field = if from_his_eyes { DRIVER_FIELD } else { FIELD };
    let mut aspect = 1.0;
    if let Projection::Perspective(lens) = &*projection {
        aspect = lens.aspect_ratio;
        if lens.fov != field {
            *projection =
                Projection::Perspective(PerspectiveProjection { fov: field, ..lens.clone() });
        }
    }

    if from_his_eyes {
        // His chest leans with the bike, or a corner would take the handlebar from him.
        let pose =
            moving.map_or_else(Pose::default, |it| it.shown(clock.steps.overstep_fraction()));
        let leans = Quat::from_rotation_z(pose.lean * HEAD_LEAN);
        let neck = Quat::from_rotation_y(heading) * leans * Vec3::Y * NECK;
        let turned = Quat::from_rotation_y(heading - orbit.look.x);
        let up = stance.map_or(0.0, |stance| stand_up::smooth(*stance));
        let chest = CHEST + stand_up::EYES_GO * up - Vec3::Y * pose.frame.lowers;
        camera.translation = *bike * pose.look() * chest + neck + turned * Vec3::NEG_Z * EYES;
        camera.rotation = turned * leans * Quat::from_rotation_x(orbit.look.y - EYES_DOWN);
    } else {
        let target = place + orbit.shot.target();
        let free = orbit.bike + orbit.shot.target() + orbit.shot.arm(orbit.heading, orbit.look);
        let cleared = clear_camera(&spatial, &solids, &filter, target, free);
        let cleared = before_a_post(&spatial, &solids, &filter, target, cleared);
        let distance = free.distance(target).max(CLOSEST_CAMERA);
        let room = cleared.distance(target) / distance;
        // The camera comes closer at once, and goes back to its distance little by little.
        orbit.reach = orbit.reach.min(room);
        camera.translation = target.lerp(cleared, (orbit.reach / room).min(1.0));
        // From below, the water would not show, and the river would look dry.
        if water.depth(camera.translation.xz()) > 0.0 {
            let over_it = water.surface(camera.translation.xz()) + CAMERA_CLEARANCE;
            camera.translation.y = camera.translation.y.max(over_it);
        }
        // Close to a wall, the driver would be under the edge of the picture.
        let near = (camera.translation - target).xz().length();
        let down = (LOOKS_DOWN * (near - TOO_CLOSE).max(0.0)).min(orbit.shot.target().y)
            * (1.0 - orbit.reach);
        camera.look_at(target - Vec3::Y * down, Vec3::Y);
    }

    // The bike goes to the middle of what the settings page leaves free.
    let covered = page.map_or(0.0, |page| page.covers());
    let aside = (covered * aspect * (field / 2.0).tan()).atan();
    orbit.aside += (aside - orbit.aside) * (1.0 - (-LOOK_STIFFNESS * seconds).exp());
    if orbit.aside.abs() > 1e-4 {
        camera.rotate_local_y(orbit.aside);
    }
    if !crash.jolt.is_over() {
        camera.rotation *= crash.jolt.turn();
    }
}

/// What the camera may not pass through, with how it moves.
type Solids<'w, 's> = Query<'w, 's, &'static RigidBody, Without<Sensor>>;

/// Brings the camera in front of a post, a pole or a corner that is beside it.
fn before_a_post(
    spatial: &SpatialQuery,
    solids: &Solids,
    filter: &SpatialQueryFilter,
    target: Vec3,
    camera: Vec3,
) -> Vec3 {
    let Ok(direction) = Dir3::new(camera - target) else { return camera };
    // Between a wall and the driver there is no room for more.
    if camera.distance(target) < 2.0 * BESIDE_A_POST {
        return camera;
    }
    let stands = |entity| solids.get(entity).is_ok_and(RigidBody::is_static);
    let nearest = spatial.project_point_predicate(camera, true, filter, &stands);
    let Some(post) = nearest.map(|it| it.point) else { return camera };
    let away = post - camera;
    // The ground or a roof is no post.
    if away.length() >= BESIDE_A_POST || away.y.abs() > away.xz().length() {
        return camera;
    }
    let before_it = (post - target).dot(*direction) - BESIDE_A_POST;
    target + *direction * before_it.clamp(CLOSEST_CAMERA, camera.distance(target))
}

/// Brings the camera in front of the wall or ground between it and the point it looks at. Whatever
/// moves, such as another moto-taxi, passes without a jump of the camera.
fn clear_camera(
    spatial: &SpatialQuery,
    solids: &Solids,
    filter: &SpatialQueryFilter,
    target: Vec3,
    camera: Vec3,
) -> Vec3 {
    let offset = camera - target;
    let Ok(direction) = Dir3::new(offset) else { return camera };
    let distance = offset.length();
    let stands = |entity| solids.get(entity).is_ok_and(RigidBody::is_static);
    let feeler = distance + CAMERA_FEELER;
    spatial.cast_ray_predicate(target, direction, feeler, true, filter, &stands).map_or(
        camera,
        |hit| {
            let hit_point = target + *direction * hit.distance;
            let before_it = (camera - hit_point).dot(hit.normal);
            if hit.distance > distance && before_it >= CAMERA_CLEARANCE {
                return camera;
            }
            let (nearest, gap) =
                if hit.distance > distance { (camera, before_it) } else { (hit_point, 0.0) };
            let cleared = nearest + hit.normal * (CAMERA_CLEARANCE - gap);
            // Keep the camera in front of the target, and not straight above or below it, where
            // looking at the target with up `Y` has no direction.
            let offset = cleared - target;
            let flat = Vec2::new(offset.x, offset.z).length();
            if offset.dot(*direction) < CLOSEST_CAMERA || flat < CLOSEST_CAMERA {
                target + *direction * CLOSEST_CAMERA
            } else {
                cleared
            }
        },
    )
}
