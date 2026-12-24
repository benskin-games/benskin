//! Small soft spots that live for a moment: drops that hit the ground, the water and the dust that
//! wheels throw up, the dust that a strong sun leaves in the wind, and the smoke of a broken bike.
//!
//! The processor moves them and writes them all into one mesh. So they cost one draw call, and they
//! work in a browser, which cannot move them on the graphics chip.

use std::{f32::consts::TAU, ops::Range};

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    parts::{Broken, Part},
    relief::Surface,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use fastrand::Rng;

use crate::{
    bike::{self, Bike, Motorbike},
    ground::{Shape, Town},
    mirror::Eye,
    parts::Damage,
    quality::QualityChoice,
    sky::{self, Air, SKY_WATER, StreetLight},
    soil_look,
    stir::{Stirs, Waters},
    view::{CHARCOAL, CREAM, SHEET_METAL},
    weather::Wetness,
};

/// How many puffs live at once when no tier says it.
const PUFFS: u16 = 160;
/// Width and height of the picture of one puff, in pixels.
const PICTURE: u32 = 32;
const GRAVITY: f32 = 9.8;

/// Drops that hit the ground each second in the heaviest rain, for each puff that may live.
const SPLASHES: f32 = 2.2;
/// How far ahead of the camera drops are seen to hit the ground, in metres. The camera is 8 m
/// behind the bike.
const SPLASHES_SEEN: Range<f32> = 5.0..20.0;

/// A bike slower than this throws nothing up, in metres per second.
const SLOWEST: f32 = 2.5;
/// A bike at this speed throws up as much as it can, in metres per second.
const FASTEST: f32 = 12.0;
/// Beyond this distance from the camera, nobody sees what a wheel throws up, in metres.
const WHEELS_SEEN: f32 = 35.0;
/// Above this height over the ground, the wheels are in the air, in metres.
const IN_THE_AIR: f32 = 1.0;
/// Puffs of dust, and drops of spray, behind one bike at full speed, each second.
const DUST: f32 = 20.0;
const SPRAY: f32 = 70.0;
/// Drops that fly to both sides of a wheel in a puddle, at full speed, each second.
const SHEET: f32 = 230.0;
/// Drops of the hardest kick into a puddle, and how hard a kick must be to throw some.
const KICKED: f32 = 14.0;
const THROWS_FROM: f32 = 0.3;
/// Ground wetter than this holds its dust, and ground wetter than that one splashes.
const DUSTY_UNTIL: f32 = 0.15;
const SPLASHES_FROM: f32 = 0.35;

/// Puffs of smoke from a bike with every part broken, each second.
const SMOKE: f32 = 24.0;
/// Where the smoke leaves the engine, seen from the middle of the bike, in metres.
const ENGINE: Vec3 = Vec3::new(0.15, -0.1, 0.1);

/// Clouds of dust that a strong sun leaves in the wind, each second.
const GUSTS: f32 = 1.6;
const GUSTS_SEEN: Range<f32> = 10.0..34.0;
/// In metres per second.
const WIND: Vec3 = Vec3::new(2.4, 0.08, 0.5);

/// Half the angle ahead of the camera where puffs appear, in radians.
const HALF_VIEW: f32 = 0.75;

/// Shows the puffs.
pub struct PuffsViewPlugin;

impl Plugin for PuffsViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Puffs>()
            .add_systems(Startup, prepare)
            .add_systems(Update, (blow, smoke, draw).chain().after(sky::light_the_street));
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Puff {
    at: Vec3,
    /// Metres per second.
    velocity: Vec3,
    /// How much of the gravity pulls it down, from 0 to 1.
    weight: f32,
    /// Seconds so far, and in all.
    age: f32,
    life: f32,
    /// Width when it appears and when it goes, in metres.
    width: (f32, f32),
    /// How long the streak of a flying drop is, in seconds of its flight. 0 for a round spot.
    streak: f32,
    /// Its colour on a white day, and how well it shows at its best.
    color: Color,
    alpha: f32,
}

impl Puff {
    /// Share of its life that has passed.
    fn share(&self) -> f32 {
        self.age / self.life
    }

    fn width_now(&self) -> f32 {
        self.width.0 + (self.width.1 - self.width.0) * self.share().sqrt()
    }

    /// It comes quickly and goes slowly, and never at once.
    fn alpha_now(&self) -> f32 {
        let share = self.share();
        self.alpha * (share / 0.12).min(1.0) * (1.0 - share)
    }

    fn step(&mut self, seconds: f32) {
        self.age += seconds;
        self.velocity.y -= GRAVITY * self.weight * seconds;
        self.at += self.velocity * seconds;
    }
}

/// Turns a rate into whole things: it keeps the rest for the next frame.
#[derive(Debug, Default)]
struct Due(f32);

impl Due {
    fn take(&mut self, each_second: f32, seconds: f32) -> u16 {
        self.0 += each_second * seconds;
        let whole = self.0.floor();
        self.0 -= whole;
        whole as u16
    }
}

/// Every puff that lives.
#[derive(Resource)]
struct Puffs {
    alive: Vec<Puff>,
    /// How many may live at once.
    most: u16,
    dice: Rng,
    splashes: Due,
    gusts: Due,
    /// Of all wheels together.
    thrown: Due,
    smoke: Due,
}

impl Default for Puffs {
    fn default() -> Self {
        Self {
            alive: Vec::new(),
            most: PUFFS,
            dice: Rng::with_seed(72),
            splashes: Due::default(),
            gusts: Due::default(),
            thrown: Due::default(),
            smoke: Due::default(),
        }
    }
}

impl Puffs {
    fn step(&mut self, seconds: f32) {
        for puff in &mut self.alive {
            puff.step(seconds);
        }
        self.alive.retain(|puff| puff.age < puff.life);
    }

    /// Adds one, unless there are enough.
    fn add(&mut self, puff: Puff) {
        if self.alive.len() < usize::from(self.most) {
            self.alive.push(puff);
        }
    }

    fn between(&mut self, range: Range<f32>) -> f32 {
        range.start + (range.end - range.start) * self.dice.f32()
    }

    /// A place on the map that the camera looks towards.
    fn place_ahead(&mut self, camera: &Transform, distance: Range<f32>) -> Vec2 {
        let angle = self.between(-HALF_VIEW..HALF_VIEW);
        // As many on each square metre, near and far.
        let away = self.between(distance.start.powi(2)..distance.end.powi(2)).sqrt();
        let ahead = camera.forward().xz().normalize_or(Vec2::NEG_Y);
        camera.translation.xz() + Vec2::from_angle(angle).rotate(ahead) * away
    }

    /// A drop that hits the ground.
    fn splash(&mut self, at: Vec3) {
        let up = self.between(0.6..1.3);
        self.add(Puff {
            at,
            velocity: Vec3::Y * up,
            weight: 1.0,
            age: 0.0,
            life: 0.2,
            width: (0.025, 0.07),
            streak: 0.05,
            color: SKY_WATER,
            alpha: 0.7,
        });
    }

    /// Somewhere on the way that a wheel has just ridden, or the puffs of one frame would show as
    /// one bead.
    fn behind(&mut self, ridden: Vec3) -> Vec3 {
        -ridden * self.between(0.0..0.05)
    }

    /// Water that a wheel throws up.
    fn spray(&mut self, wheel: Vec3, ridden: Vec3, muddy: Color) {
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.7);
        let up = self.between(0.8..2.2);
        let back = self.behind(ridden);
        let life = self.between(0.25..0.5);
        let is_mist = self.dice.f32() < 0.3;
        self.add(Puff {
            at: wheel + back,
            velocity: ridden * 0.45 + Vec3::new(side.x, up, side.y),
            weight: 0.8,
            age: 0.0,
            life,
            width: if is_mist { (0.12, 0.5) } else { (0.03, 0.05) },
            streak: if is_mist { 0.0 } else { 0.045 },
            color: SKY_WATER.mix(&muddy, 0.5),
            alpha: if is_mist { 0.13 } else { 0.6 },
        });
    }

    /// Water that a wheel pushes out of a puddle, to its left or its right: large drops that fall
    /// back, and some mist.
    fn sheet(&mut self, wheel: Vec3, ridden: Vec3, share: f32, muddy: Color) {
        let side = if self.dice.bool() { 1.0 } else { -1.0 };
        let across = ridden.cross(Vec3::Y).normalize_or_zero() * side;
        let force = 0.45 + 0.55 * share;
        let out = self.between(0.9..3.4) * force;
        let up = self.between(1.6..4.2) * force;
        let back = self.behind(ridden);
        let is_mist = self.dice.f32() < 0.2;
        let thick = self.between(0.03..0.075);
        let (width, alpha) = if is_mist { ((0.2, 0.9), 0.16) } else { ((thick, thick), 0.85) };
        self.add(Puff {
            at: wheel + back + across * 0.12,
            velocity: ridden * 0.35 + across * out + Vec3::Y * up,
            weight: if is_mist { 0.6 } else { 1.0 },
            age: 0.0,
            life: 2.0 * up / GRAVITY + 0.08,
            width,
            streak: if is_mist { 0.0 } else { 0.05 },
            color: SKY_WATER.mix(&muddy, 0.65),
            alpha,
        });
    }

    /// Drops of something that hits the water of a puddle, to all sides.
    fn kick(&mut self, at: Vec3, strength: f32, muddy: Color) {
        for _ in 0..(KICKED * strength * strength).round() as u16 {
            let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.3..1.5) * strength;
            let up = self.between(1.2..3.2) * strength.sqrt();
            let thick = self.between(0.025..0.06);
            self.add(Puff {
                at,
                velocity: Vec3::new(side.x, up, side.y),
                weight: 1.0,
                age: 0.0,
                life: 2.0 * up / GRAVITY + 0.05,
                width: (thick, thick),
                streak: 0.045,
                color: SKY_WATER.mix(&muddy, 0.65),
                alpha: 0.85,
            });
        }
    }

    /// Dust that a wheel throws up.
    fn dust(&mut self, wheel: Vec3, ridden: Vec3, alpha: f32, earth: Color) {
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.9);
        let life = self.between(0.8..1.5);
        let back = self.behind(ridden);
        self.add(Puff {
            at: wheel + back + Vec3::Y * 0.15,
            velocity: ridden * 0.12 + Vec3::new(side.x, 0.45, side.y),
            weight: 0.0,
            age: 0.0,
            life,
            width: (0.35, 2.1),
            streak: 0.0,
            color: earth.mix(&CREAM, 0.25),
            alpha,
        });
    }

    /// Smoke of an engine.
    fn smoke(&mut self, engine: Vec3, ridden: Vec3) {
        let side = Vec2::from_angle(self.between(0.0..TAU)) * self.between(0.0..0.25);
        let life = self.between(0.9..1.6);
        let up = self.between(0.9..1.5);
        let back = self.behind(ridden);
        self.add(Puff {
            at: engine + back,
            velocity: ridden * 0.5 + Vec3::new(side.x, up, side.y),
            weight: 0.0,
            age: 0.0,
            life,
            width: (0.3, 1.7),
            color: SHEET_METAL.mix(&CHARCOAL, 0.7),
            alpha: 0.75,
            streak: 0.0,
        });
    }

    /// Dust in the wind.
    fn gust(&mut self, ground: Vec3, strength: f32, earth: Color) {
        let width = self.between(2.0..3.6);
        let life = self.between(3.0..4.5);
        self.add(Puff {
            at: ground + Vec3::Y * width * 0.35,
            velocity: WIND,
            weight: 0.0,
            age: 0.0,
            life,
            width: (width * 0.6, width),
            streak: 0.0,
            color: earth.mix(&CREAM, 0.5),
            alpha: 0.4 * strength,
        });
    }
}

/// How much dust or water a wheel throws up at this speed, from 0 to 1.
fn thrown_at(speed: f32) -> f32 {
    ((speed - SLOWEST) / (FASTEST - SLOWEST)).clamp(0.0, 1.0)
}

/// How much the bike smokes, from 0 to 1. One broken part does not make it smoke.
fn smoke_of(broken: Broken) -> f32 {
    broken.parts().skip(1).count() as f32 / (Part::ALL.len() - 1) as f32
}

/// How well the dust behind a wheel shows on this ground: wet earth and asphalt have little.
fn dust_of(surface: Surface, wetness: f32, sun: f32) -> f32 {
    let loose = match surface {
        Surface::Dust => 1.0,
        Surface::RedEarth => 0.8,
        Surface::Asphalt => 0.25,
        Surface::WetEarth => 0.0,
    };
    let dry = (1.0 - wetness / DUSTY_UNTIL).max(0.0);
    loose * dry * (0.3 + 0.35 * sun)
}

fn blow(
    time: Res<Time>,
    (air, wetness, shape, town): (Res<Air>, Res<Wetness>, Res<Shape>, Res<Town>),
    tier: Option<Res<QualityChoice>>,
    camera: Single<&Transform, Eye>,
    bikes: Query<(&Transform, &LinearVelocity), With<Motorbike>>,
    (waters, mut stirs): (Waters, MessageReader<Stirs>),
    mut puffs: ResMut<Puffs>,
) {
    let seconds = time.delta_secs();
    let puffs = &mut *puffs;
    puffs.most = tier.map_or(PUFFS, |tier| tier.level().settings().puffs);
    puffs.step(seconds);
    let soils = town.0.soils();
    let on_the_ground = |at: Vec2| Vec3::new(at.x, shape.0.height(at.x, at.y), at.y);

    let hits = SPLASHES * f32::from(puffs.most) * air.rain();
    for _ in 0..puffs.splashes.take(hits, seconds) {
        let at = puffs.place_ahead(&camera, SPLASHES_SEEN);
        puffs.splash(on_the_ground(at));
    }
    for _ in 0..puffs.gusts.take(GUSTS * air.dust(), seconds) {
        let at = puffs.place_ahead(&camera, GUSTS_SEEN);
        puffs.gust(on_the_ground(at), air.dust(), soil_look::dust(&soils, at));
    }
    for Stirs { at, strength } in stirs.read().copied() {
        let is_seen = at.distance(camera.translation.xz()) < WHEELS_SEEN;
        if strength > THROWS_FROM
            && is_seen
            && let Some(puddle) = waters.at(at)
        {
            let muddy = soil_look::muddy_water(&soils, at);
            puffs.kick(Vec3::new(at.x, puddle.translation.y, at.y), strength, muddy);
        }
    }
    for (bike, velocity) in &bikes {
        let share = thrown_at(velocity.length());
        if share == 0.0 || bike.translation.distance(camera.translation) > WHEELS_SEEN {
            continue;
        }
        let wheel = bike.translation - bike::heading(bike) * (bike::WHEELBASE / 2.0);
        let ground = on_the_ground(wheel.xz());
        if bike.translation.y - ground.y > IN_THE_AIR {
            continue;
        }
        let muddy = || soil_look::muddy_water(&soils, wheel.xz());
        if let Some(puddle) = waters.at(wheel.xz()) {
            let water = ground.with_y(puddle.translation.y);
            for _ in 0..puffs.thrown.take(SHEET * share, seconds) {
                puffs.sheet(water, velocity.0, share, muddy());
            }
            continue;
        }
        let surface = shape.0.surface(wheel.x, wheel.z);
        if wetness.0 > SPLASHES_FROM || surface == Surface::WetEarth {
            for _ in 0..puffs.thrown.take(SPRAY * share, seconds) {
                puffs.spray(ground, velocity.0, muddy());
            }
            continue;
        }
        let alpha = dust_of(surface, wetness.0, air.dust());
        if alpha > 0.0 {
            let earth = soil_look::dust(&soils, ground.xz());
            for _ in 0..puffs.thrown.take(DUST * share, seconds) {
                puffs.dust(ground, velocity.0, alpha, earth);
            }
        }
    }
}

fn smoke(
    time: Res<Time>,
    bikes: Query<(&Transform, &LinearVelocity, &Damage), With<Bike>>,
    mut puffs: ResMut<Puffs>,
) {
    for (bike, velocity, damage) in &bikes {
        for _ in 0..puffs.smoke.take(SMOKE * smoke_of(damage.0), time.delta_secs()) {
            puffs.smoke(bike.transform_point(ENGINE), velocity.0);
        }
    }
}

/// The one mesh that shows every puff.
#[derive(Component)]
struct Drawn;

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = StandardMaterial {
        base_color_texture: Some(images.add(picture())),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        Name::new("Puffs"),
        Drawn,
        Mesh3d(meshes.add(mesh_of(&[], &Transform::IDENTITY, Vec3::ONE))),
        MeshMaterial3d(materials.add(material)),
        NotShadowCaster,
        NoFrustumCulling,
        Visibility::Hidden,
    ));
}

/// A white spot that fades towards its edge.
fn picture() -> Image {
    let middle = (PICTURE as f32 - 1.0) / 2.0;
    let pixels = (0..PICTURE * PICTURE).flat_map(|pixel| {
        let at = Vec2::new((pixel % PICTURE) as f32, (pixel / PICTURE) as f32);
        let share = 1.0 - (at.distance(Vec2::splat(middle)) / middle).min(1.0);
        [255, 255, 255, (share * share * (3.0 - 2.0 * share) * 255.0) as u8]
    });
    let size = Extent3d { width: PICTURE, height: PICTURE, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels.collect(), format, usage)
}

/// A square that faces the camera for each puff.
fn mesh_of(puffs: &[Puff], camera: &Transform, light: Vec3) -> Mesh {
    let (right, up) = (*camera.right(), *camera.up());
    let corners = puffs.len() * 4;
    let mut positions = Vec::with_capacity(corners);
    let mut colors = Vec::with_capacity(corners);
    let mut uvs = Vec::with_capacity(corners);
    let mut indices = Vec::with_capacity(puffs.len() * 6);
    for puff in puffs {
        let half = puff.width_now() / 2.0;
        let color = puff.color.to_linear().to_vec3() * light;
        let first = positions.len() as u16;
        // A streak lies along the flight as the camera sees it.
        let flight = puff.velocity * puff.streak / 2.0;
        let (over, along) = (flight.dot(right), flight.dot(up));
        let long = over.hypot(along);
        let (sin, cos) = if long > 0.001 { (over / long, along / long) } else { (0.0, 1.0) };
        let (thick, tall) = (right * cos - up * sin, right * sin + up * cos);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push(puff.at + thick * x * half + tall * y * (half + long));
            colors.push(color.extend(puff.alpha_now()).to_array());
            uvs.push([(x + 1.0) / 2.0, (1.0 - y) / 2.0]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; positions.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U16(indices))
}

fn draw(
    puffs: Res<Puffs>,
    light: Res<StreetLight>,
    camera: Single<&Transform, Eye>,
    mut meshes: ResMut<Assets<Mesh>>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<Drawn>>,
) {
    let (mesh, mut visibility) = drawn.into_inner();
    if puffs.alive.is_empty() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    // Nothing lights them, so they take the light of the street from here.
    let next = mesh_of(&puffs.alive, &camera, light.level());
    // The handle is ours, so the mesh is always there.
    let _ = meshes.insert(mesh.id(), next);
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::Level;

    use super::*;

    fn puffs(most: u16) -> Puffs {
        Puffs { most, ..Puffs::default() }
    }

    #[test]
    fn no_more_puffs_live_than_the_level_can_pay_for() {
        for level in Level::ALL {
            let most = level.settings().puffs;
            let mut puffs = puffs(most);
            for _ in 0..2 * most {
                puffs.dust(Vec3::ZERO, Vec3::NEG_Z * 10.0, 0.5, CREAM);
            }
            assert_eq!(puffs.alive.len(), usize::from(most), "{level:?}");
        }
    }

    #[test]
    fn every_puff_goes_away() {
        let mut puffs = puffs(PUFFS);
        puffs.splash(Vec3::ZERO);
        puffs.spray(Vec3::ZERO, Vec3::NEG_Z, Color::WHITE);
        puffs.dust(Vec3::ZERO, Vec3::NEG_Z, 0.5, CREAM);
        puffs.gust(Vec3::ZERO, 1.0, CREAM);
        puffs.smoke(Vec3::ZERO, Vec3::NEG_Z);
        assert_eq!(puffs.alive.len(), 5);
        puffs.step(5.0);
        assert!(puffs.alive.is_empty(), "{:?}", puffs.alive);
    }

    #[test]
    fn a_puff_comes_and_goes_without_a_jump() {
        let mut puffs = puffs(PUFFS);
        puffs.gust(Vec3::ZERO, 1.0, CREAM);
        let mut puff = puffs.alive[0];
        let mut before = 0.0;
        while puff.age < puff.life {
            assert!((puff.alpha_now() - before).abs() < 0.1, "at {} s", puff.age);
            before = puff.alpha_now();
            puff.step(0.03);
        }
        assert!(before < 0.05, "{before} is left at the end");
    }

    #[test]
    fn only_dry_ground_gives_dust_and_a_strong_sun_gives_more() {
        assert_eq!(dust_of(Surface::Dust, 0.5, 1.0), 0.0);
        assert_eq!(dust_of(Surface::WetEarth, 0.0, 1.0), 0.0);
        assert!(dust_of(Surface::Dust, 0.0, 1.0) > 1.5 * dust_of(Surface::Dust, 0.0, 0.0));
        assert!(dust_of(Surface::Asphalt, 0.0, 1.0) < dust_of(Surface::RedEarth, 0.0, 1.0));
    }

    #[test]
    fn a_bike_smokes_from_the_second_broken_part_and_more_with_each_one() {
        let one = Broken::default().with(Part::Mirror);
        let two = one.with(Part::Seat);
        assert_eq!((smoke_of(Broken::default()), smoke_of(one)), (0.0, 0.0));
        assert!(0.0 < smoke_of(two) && smoke_of(two) < smoke_of(Broken::ALL));
        assert_eq!(smoke_of(Broken::ALL), 1.0);
    }

    #[test]
    fn a_puddle_splashes_to_both_sides_of_the_wheel() {
        let mut puffs = puffs(PUFFS);
        for _ in 0..60 {
            puffs.sheet(Vec3::ZERO, Vec3::NEG_Z * 8.0, 1.0, Color::WHITE);
        }
        let left = puffs.alive.iter().filter(|puff| puff.velocity.x < 0.0).count();
        assert!((15..=45).contains(&left), "{left} of 60 fly to the left");
        assert!(puffs.alive.iter().all(|puff| puff.velocity.y > 0.0));
    }

    #[test]
    fn a_stopped_bike_throws_nothing_up() {
        assert_eq!((thrown_at(0.0), thrown_at(SLOWEST), thrown_at(30.0)), (0.0, 0.0, 1.0));
    }

    #[test]
    fn a_rate_gives_as_many_things_at_every_frame_rate() {
        for frames in [30u16, 60, 144] {
            let mut due = Due::default();
            let given: u16 = (0..frames * 10).map(|_| due.take(7.0, 1.0 / f32::from(frames))).sum();
            assert!((69..=70).contains(&given), "{given} at {frames} frames per second");
        }
    }

    #[test]
    fn drops_hit_the_ground_that_the_camera_sees() {
        let camera =
            Transform::from_xyz(3.0, 4.0, 8.0).looking_at(Vec3::new(9.0, 2.0, 8.0), Vec3::Y);
        let mut puffs = puffs(PUFFS);
        for _ in 0..200 {
            let at = puffs.place_ahead(&camera, SPLASHES_SEEN) - camera.translation.xz();
            assert!((SPLASHES_SEEN.start - 0.01..SPLASHES_SEEN.end + 0.01).contains(&at.length()));
            assert!(at.normalize().dot(Vec2::X) > HALF_VIEW.cos() - 0.01, "{at} is out of view");
        }
    }

    #[test]
    fn a_puff_is_a_square_that_faces_the_camera() {
        let camera = Transform::from_xyz(0.0, 4.0, 8.0).looking_at(Vec3::Y, Vec3::Y);
        let mut puffs = puffs(PUFFS);
        puffs.splash(Vec3::ZERO);
        let mesh = mesh_of(&puffs.alive, &camera, Vec3::ONE);
        assert_eq!(mesh.indices().unwrap().len(), 6);
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        for corner in corners {
            assert!(Vec3::from_array(*corner).dot(*camera.forward()).abs() < 1e-5);
        }
    }
}
