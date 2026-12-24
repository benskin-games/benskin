//! The water of a puddle: how it moves, what it mirrors and how muddy it is.

use std::{collections::VecDeque, f32::consts::TAU};

use avian3d::prelude::LinearVelocity;
use bevy::{
    asset::{embedded_asset, embedded_path},
    ecs::{entity::EntityHashMap, system::SystemParam},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use benskin_sim::quality::Quality;
use fastrand::Rng;

use crate::{
    bike::{self, Motorbike},
    hazard::{PUDDLE_SIZE, Puddle},
    mirror::{Eye, Mirror, MirrorPlugin},
    quality::QualityChoice,
    sky::{self, Air},
    view::Pools,
    wet::embedded,
};

/// How many pushes of a wheel the water remembers. `water.wesl` has it too.
const RINGS: usize = 16;
/// How many riders the simple water mirrors. `water.wesl` has it too.
const RIDERS: usize = 4;
/// Seconds until the ring of a push is flat again. `water.wesl` has it too.
const RING_LIFE: f32 = 2.4;
/// A wheel that rolls pushes the water again after this distance, in metres.
const PUSH_EVERY: f32 = 0.38;
/// A bike that stands in the water still shakes it a little, this often, in seconds.
const SHAKE_EVERY: f32 = 0.7;
/// Beyond this distance from the camera, nobody sees what a wheel does, in metres.
const WHEELS_SEEN: f32 = 30.0;
/// In metres per second.
const FULL_PUSH: f32 = 8.0;

/// How rough the water is, from 0 for a mirror to 1. A mirror would show each lamp as one bright
/// dot.
const ROUGHNESS: f32 = 0.16;
/// Deep water on red earth. Mud makes it lighter near the shore.
const DEEP: Color = Color::linear_rgb(0.06, 0.085, 0.1);
/// The water is drawn before all else that one can see through, so that splashes and drops show in
/// front of it.
const DRAWN_FIRST: f32 = -500.0;

/// The material of a puddle.
pub(crate) type Pool = ExtendedMaterial<StandardMaterial, Ripples>;

/// The surface on top of the water. `water.wesl` draws it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Ripples {
    #[uniform(100)]
    pub(crate) surface: Surface,
    /// What the camera under the water sees.
    #[texture(101)]
    #[sampler(102)]
    pub(crate) mirror: Option<Handle<Image>>,
}

/// The browser needs the size of a uniform to be a multiple of 16 bytes: here, groups of four
/// numbers.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Surface {
    /// How hard it rains, from 0 to 1.
    pub(crate) rain: f32,
    /// How strong the wind is, from 0 to 1.
    pub(crate) wind: f32,
    /// 1 for finer waves, and clouds and houses in the water. 0 for a weak chip.
    pub(crate) fine: f32,
    /// 1 when the picture of the mirror is there, else 0.
    pub(crate) mirrors: f32,
    /// The height of the water that the picture is right for.
    pub(crate) level: f32,
    /// How many of the rings and of the riders below are used.
    pub(crate) rings_used: f32,
    pub(crate) riders_used: f32,
    pub(crate) unused: f32,
    /// Where a wheel pushed the water, along x and z, how many seconds ago, and how hard.
    pub(crate) rings: [Vec4; RINGS],
    /// Where a rider is close to the water, and the height of the wheels.
    pub(crate) riders: [Vec4; RIDERS],
}

impl MaterialExtension for Ripples {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("water.wesl"))
    }
}

/// Still water.
pub(crate) fn pool() -> Pool {
    let base = StandardMaterial {
        base_color: DEEP,
        perceptual_roughness: ROUGHNESS,
        alpha_mode: AlphaMode::Blend,
        depth_bias: DRAWN_FIRST,
        ..default()
    };
    Pool { base, extension: Ripples::default() }
}

/// Whether the water of a puddle at this place covers a point of the street.
pub(crate) fn covers(puddle: &Transform, point: Vec2) -> bool {
    let away = (point - puddle.translation.xz()) / (PUDDLE_SIZE.xz() * puddle.scale.xz() / 2.0);
    away.length() < 0.95
}

/// The water that one can see: a dry puddle is hidden.
#[derive(SystemParam)]
pub(crate) struct Waters<'w, 's> {
    puddles: Query<'w, 's, (&'static Transform, &'static Visibility), (With<Puddle>, NoBike)>,
}

type NoBike = (Without<Motorbike>, Without<Camera3d>);

impl Waters<'_, '_> {
    /// The puddle that covers this point of the street.
    pub(crate) fn at(&self, point: Vec2) -> Option<&Transform> {
        let shown = self.puddles.iter().filter(|(_, shown)| **shown != Visibility::Hidden);
        shown.map(|(place, _)| place).find(|place| covers(place, point))
    }
}

/// One push of a wheel.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Push {
    at: Vec2,
    age: f32,
    strength: f32,
}

/// What the wheels did to the water.
#[derive(Resource)]
struct Stirred {
    dice: Rng,
    pushes: VecDeque<Push>,
    /// The last push of each bike that is in the water.
    last: EntityHashMap<(Vec2, f32)>,
    riders: Vec<Vec3>,
}

impl Default for Stirred {
    fn default() -> Self {
        Self {
            dice: Rng::with_seed(164),
            pushes: VecDeque::new(),
            last: EntityHashMap::default(),
            riders: Vec::new(),
        }
    }
}

impl Stirred {
    fn pass(&mut self, seconds: f32) {
        for push in &mut self.pushes {
            push.age += seconds;
        }
        self.pushes.retain(|push| push.age < RING_LIFE);
        for (_, waited) in self.last.values_mut() {
            *waited += seconds;
        }
    }

    /// The wheel of a bike is at this point of the water.
    /// Evenly spaced rings in one line would look like a ladder, so each lies a little aside.
    fn wade(&mut self, bike: Entity, at: Vec2, speed: f32) {
        let is_due = self.last.get(&bike).is_none_or(|(before, waited)| {
            at.distance(*before) > PUSH_EVERY || *waited > SHAKE_EVERY
        });
        if !is_due {
            return;
        }
        self.last.insert(bike, (at, 0.0));
        if self.pushes.len() == RINGS {
            self.pushes.pop_front();
        }
        let strength = 0.35 + 0.65 * (speed / FULL_PUSH).min(1.0);
        let aside = Vec2::from_angle(self.dice.f32() * TAU) * 0.2;
        self.pushes.push_back(Push { at: at + aside, age: 0.0, strength });
    }

    fn write(&self, surface: &mut Surface) {
        for (ring, push) in surface.rings.iter_mut().zip(&self.pushes) {
            *ring = Vec4::new(push.at.x, push.at.y, push.age, push.strength);
        }
        for (place, rider) in surface.riders.iter_mut().zip(&self.riders) {
            *place = rider.extend(0.0);
        }
        surface.rings_used = self.pushes.len().min(RINGS) as f32;
        surface.riders_used = self.riders.len().min(RIDERS) as f32;
    }
}

/// Only a strong enough chip draws the street twice.
fn choose(tier: Option<Res<QualityChoice>>, mut mirror: ResMut<Mirror>) {
    mirror.is_on = tier.is_some_and(|tier| tier.0 != Quality::Low);
}

/// Lets the bikes push the water.
fn push(
    time: Res<Time>,
    eye: Query<&Transform, Eye>,
    bikes: Query<(Entity, &Transform, &LinearVelocity), With<Motorbike>>,
    waters: Waters,
    mut stirred: ResMut<Stirred>,
) {
    stirred.pass(time.delta_secs());
    stirred.riders.clear();
    let Ok(eye) = eye.single() else { return };
    for (entity, bike, velocity) in &bikes {
        if bike.translation.distance(eye.translation) > WHEELS_SEEN {
            continue;
        }
        stirred.riders.push(bike.translation);
        let half = bike::heading(bike) * (bike::WHEELBASE / 2.0);
        let wheels = [bike.translation + half, bike.translation - half].map(|wheel| wheel.xz());
        match wheels.into_iter().find(|wheel| waters.at(*wheel).is_some()) {
            Some(wheel) => stirred.wade(entity, wheel, velocity.length()),
            None => _ = stirred.last.remove(&entity),
        }
    }
    let near = |rider: &Vec3| rider.distance_squared(eye.translation);
    stirred.riders.sort_by(|a, b| near(a).total_cmp(&near(b)));
}

/// A smaller change of the weather is not seen, and costs an upload.
const SMALLEST_CHANGE: f32 = 0.004;

/// Moves the water of the puddles as the weather, the wheels and the tier ask for.
fn show(
    air: Res<Air>,
    (stirred, mirror): (Res<Stirred>, Res<Mirror>),
    pools: Res<Pools>,
    mut materials: ResMut<Assets<Pool>>,
) {
    let whole = |share: f32| (share / SMALLEST_CHANGE).round() * SMALLEST_CHANGE;
    let mut next = Surface {
        rain: whole(air.rain()),
        wind: whole(air.wind()),
        fine: f32::from(u8::from(mirror.is_on)),
        mirrors: f32::from(u8::from(mirror.level.is_some())),
        level: mirror.level.unwrap_or_default(),
        ..default()
    };
    stirred.write(&mut next);
    let Some(now) = materials.get(&pools.material).map(|pool| &pool.extension) else { return };
    if (now.surface != next || now.mirror != mirror.picture)
        && let Some(mut pool) = materials.get_mut(&pools.material)
    {
        pool.extension = Ripples { surface: next, mirror: mirror.picture.clone() };
    }
}

/// Draws the water of the puddles.
pub(crate) struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "water.wesl");
            app.add_plugins(MaterialPlugin::<Pool>::default());
        } else {
            app.init_resource::<Assets<Pool>>();
        }
        app.add_plugins(MirrorPlugin)
            .init_resource::<Stirred>()
            .add_systems(Update, (choose, push, show).chain().after(sky::light_the_street));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIKE: Entity = Entity::PLACEHOLDER;

    #[test]
    fn a_puddle_covers_its_oval_and_no_corner() {
        let puddle = Transform::from_xyz(5.0, 0.0, -10.0).with_scale(Vec3::new(0.5, 1.0, 0.5));
        assert!(covers(&puddle, Vec2::new(5.6, -10.0)));
        assert!(!covers(&puddle, Vec2::new(5.7, -10.9)));
        assert!(!covers(&puddle, Vec2::new(5.0, -12.0)));
    }

    #[test]
    fn a_wheel_that_rolls_leaves_rings_and_a_faster_one_pushes_harder() {
        let mut stirred = Stirred::default();
        for step in 0..10 {
            stirred.wade(BIKE, Vec2::X * step as f32 * 0.2, 2.0);
        }
        assert!((4..=6).contains(&stirred.pushes.len()), "{:?}", stirred.pushes);
        let slow = stirred.pushes[0].strength;
        stirred.wade(BIKE, Vec2::X * 9.0, 12.0);
        assert!(stirred.pushes.back().unwrap().strength > 1.5 * slow);
    }

    #[test]
    fn a_bike_that_stands_in_the_water_shakes_it_and_the_rings_go_away() {
        let mut stirred = Stirred::default();
        for _ in 0..60 {
            stirred.pass(0.05);
            stirred.wade(BIKE, Vec2::ZERO, 0.0);
        }
        assert!((3..=5).contains(&stirred.pushes.len()), "{:?}", stirred.pushes);
        stirred.pass(RING_LIFE);
        assert!(stirred.pushes.is_empty());
    }

    #[test]
    fn the_water_never_remembers_more_than_the_shader_reads() {
        let mut stirred = Stirred::default();
        for step in 0..100 {
            stirred.wade(BIKE, Vec2::X * step as f32, 5.0);
        }
        stirred.riders = vec![Vec3::ONE; 9];
        let mut surface = Surface::default();
        stirred.write(&mut surface);
        assert_eq!((surface.rings_used, surface.riders_used), (RINGS as f32, RIDERS as f32));
        assert!((surface.rings[RINGS - 1].x - 99.0).abs() < 0.3);
    }
}
