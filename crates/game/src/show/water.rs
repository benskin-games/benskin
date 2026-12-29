//! The water on the street: how it moves when something touches it, and what it mirrors.

use benskin_sim::quality::Level;
use bevy::{
    asset::{RenderAssetUsages, embedded_asset, embedded_path},
    ecs::system::SystemParam,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::MeshTag,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
        renderer::RenderDevice,
    },
    shader::ShaderRef,
};

use crate::{
    bike::Motorbike,
    mirror::{Eye, Mirror, MirrorPlugin},
    open_water::{OpenWater, OpenWaterPlugin, Rivers},
    quality::QualityChoice,
    shore::{Land, Shores},
    sky::{self, Air},
    stir::{StirPlugin, Stirs, Waters},
    view::{Earth, Pools},
    waves::Waves,
    wet::{Gloss, Wet, embedded},
};

/// How many riders the simple water mirrors. `water.wesl` has it too.
const RIDERS: usize = 4;
/// Beyond this distance from the camera, nobody sees a rider in the water, in metres.
const RIDERS_SEEN: f32 = 30.0;

/// How rough the water is, from 0 for a mirror to 1. A mirror would show each lamp as one bright
/// dot.
const ROUGHNESS: f32 = 0.12;
/// The water is drawn before all else that one can see through, so that splashes and drops show in
/// front of it.
pub(crate) const DRAWN_FIRST: f32 = -500.0;

/// The material of a puddle.
pub(crate) type Pool = ExtendedMaterial<StandardMaterial, Ripples>;

/// The surface on top of the water. `water.wesl` draws it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default, PartialEq)]
pub(crate) struct Ripples {
    #[uniform(100)]
    pub(crate) surface: Surface,
    #[uniform(100)]
    pub(crate) gloss: Gloss,
    /// What the camera under the water sees.
    #[texture(101)]
    #[sampler(102)]
    pub(crate) mirror: Option<Handle<Image>>,
    /// The waves around the player.
    #[texture(103)]
    #[sampler(104)]
    pub(crate) waves: Option<Handle<Image>>,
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
    /// How many of the riders below are used.
    pub(crate) riders_used: f32,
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
        perceptual_roughness: ROUGHNESS,
        alpha_mode: AlphaMode::Blend,
        depth_bias: DRAWN_FIRST,
        ..default()
    };
    Pool { base, extension: Ripples::default() }
}

/// What the earth under a puddle does to its water: the colour of the soaked earth, and how clear the
/// water stays, from 0 to 1. `water.wesl` unpacks it.
pub(crate) fn made_of(mud: Vec3, clear: f32) -> MeshTag {
    // The eye sees small steps between dark colours, and the square root keeps them.
    let [red, green, blue] = mud.map(f32::sqrt).to_array();
    let parts = [red, green, blue, clear].map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8);
    MeshTag::new(u32::from_le_bytes(parts))
}

/// The water that moves around the player, and its picture for the shaders.
#[derive(Resource)]
struct Basin {
    waves: Waves,
    shores: Shores,
    picture: Handle<Image>,
}

/// Cells along each side of the moving water, and their width in metres: on a weak chip, and on the
/// others.
const COARSE: (usize, f32) = (64, 0.2);
const FINE: (usize, f32) = (256, 0.0625);
/// The middle of the moving water is this far ahead of the camera, in metres. The camera is 8 m
/// behind the bike. `street_water.wesl` has it too.
const AHEAD: f32 = 9.0;

/// How wide and how deep something of this strength dents the water, in metres.
fn dent(strength: f32) -> (f32, f32) {
    let strength = strength.clamp(0.0, 1.0);
    (0.07 + 0.17 * strength, 0.005 + 0.045 * strength)
}

fn blank(side: usize) -> Image {
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
    // Flat water without mud.
    let flat = [128, 128, 0, 255];
    let format = TextureFormat::Rgba8Unorm;
    let mut picture =
        Image::new_fill(size, TextureDimension::D2, &flat, format, RenderAssetUsages::all());
    picture.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    picture
}

/// Fills the basin with as many cells as the level pays for.
fn fill(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    basin: Option<Res<Basin>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let Some(mut images) = images else { return };
    let is_light = choice.is_none_or(|choice| choice.level().is_light());
    let (side, cell) = if is_light { COARSE } else { FINE };
    if basin.is_none_or(|basin| basin.waves.square().side != side) {
        let picture = images.add(blank(side));
        let waves = Waves::new(side, cell);
        let shores = Shores::new(waves.square());
        commands.insert_resource(Basin { waves, shores, picture });
    }
}

/// Lets all that touches the water move it.
fn ripple(
    time: Res<Time>,
    eye: Query<&Transform, Eye>,
    waters: Waters,
    land: Land,
    mut stirs: MessageReader<Stirs>,
    basin: Option<ResMut<Basin>>,
    images: Option<ResMut<Assets<Image>>>,
) {
    let (Some(mut basin), Some(mut images), Ok(eye)) = (basin, images, eye.single()) else {
        return;
    };
    let ahead = eye.forward().xz().normalize_or_zero() * AHEAD;
    let Basin { waves, shores, picture } = &mut *basin;
    waves.follow(eye.translation.xz() + ahead);
    let middle = eye.translation.xz() + ahead;
    let is_wet = waters.wetness() > 0.0 || land.has_open_water(middle, waves.span() / 2.0);
    let wetness = is_wet.then(|| waters.wetness());
    shores.laid = land.laid();
    shores.find(waves.square(), wetness, waters.shown().copied(), land.stands_from());
    for stir in stirs.read().filter(|stir| waters.reach(stir.at)) {
        let (radius, depth) = dent(stir.strength);
        waves.push(stir.at, radius, depth, shores.water());
    }
    if waves.pass(time.delta_secs(), shores.water())
        && let Some(mut image) = images.get_mut(&*picture)
        && let Some(pixels) = image.data.as_mut()
    {
        waves.paint(pixels, shores.water());
    }
}

/// The riders that the simple water mirrors: the nearest ones.
#[derive(Resource, Default)]
struct Riders(Vec<Vec3>);

fn find_riders(
    eye: Query<&Transform, Eye>,
    bikes: Query<&Transform, With<Motorbike>>,
    mut riders: ResMut<Riders>,
) {
    let Ok(eye) = eye.single() else { return };
    let away = |rider: &Vec3| rider.distance_squared(eye.translation);
    riders.0.clear();
    riders.0.extend(bikes.iter().map(|bike| bike.translation));
    riders.0.retain(|rider| away(rider) < RIDERS_SEEN * RIDERS_SEEN);
    riders.0.sort_by(|a, b| away(a).total_cmp(&away(b)));
    riders.0.truncate(RIDERS);
}

/// Only a strong enough chip draws the street twice.
fn choose(tier: Option<Res<QualityChoice>>, mut mirror: ResMut<Mirror>) {
    mirror.is_on = tier.as_ref().is_some_and(|tier| !tier.level().is_light());
    mirror.shows_copies = tier.is_some_and(|tier| tier.level() == Level::Medium);
}

/// A smaller change of the weather is not seen, and costs an upload.
const SMALLEST_CHANGE: f32 = 0.004;

/// Everything drawn with one kind of water.
#[derive(SystemParam)]
struct Drawn<'w, 's, Water: Material> {
    seen: Query<'w, 's, &'static ViewVisibility, With<MeshMaterial3d<Water>>>,
    chip: Option<Res<'w, RenderDevice>>,
}

impl<Water: Material> Drawn<'_, '_, Water> {
    /// Whether no camera sees any of this water. Then a new copy of its material can wait. A game
    /// that draws nothing never finds out what a camera sees.
    fn is_out_of_sight(&self) -> bool {
        self.chip.is_some() && nobody_sees(self.seen.iter())
    }
}

fn nobody_sees<'a>(water: impl Iterator<Item = &'a ViewVisibility>) -> bool {
    let mut water = water.peekable();
    water.peek().is_some() && water.all(|seen| !seen.get())
}

/// Shows the weather, the waves and the mirror on the water of the puddles, of the road and of the
/// rivers.
fn show(
    air: Res<Air>,
    tier: Option<Res<QualityChoice>>,
    (basin, mirror, riders): (Option<Res<Basin>>, Res<Mirror>, Res<Riders>),
    (pools, earth, rivers): (Res<Pools>, Res<Earth>, Res<Rivers>),
    (mut puddles, pools_drawn): (ResMut<Assets<Pool>>, Drawn<Pool>),
    mut grounds: ResMut<Assets<Wet>>,
    (mut open, rivers_drawn): (ResMut<Assets<OpenWater>>, Drawn<OpenWater>),
) {
    let whole = |share: f32| (share / SMALLEST_CHANGE).round() * SMALLEST_CHANGE;
    let gloss = Gloss {
        span: basin.as_ref().map_or(0.0, |basin| basin.waves.span()),
        mirrors: f32::from(u8::from(mirror.level.is_some())),
        level: mirror.level.unwrap_or_default(),
        rich: f32::from(u8::from(tier.is_some_and(|tier| tier.level() == Level::Full))),
    };
    let waves = basin.map(|basin| basin.picture.clone());
    let mut surface = Surface {
        rain: whole(air.rain()),
        wind: whole(air.wind()),
        fine: f32::from(u8::from(mirror.is_on)),
        riders_used: riders.0.len() as f32,
        ..default()
    };
    // The real mirror shows the riders by itself.
    if mirror.level.is_none() {
        for (place, rider) in surface.riders.iter_mut().zip(&riders.0) {
            *place = rider.extend(0.0);
        }
    }
    let next = Ripples { surface, gloss, mirror: mirror.picture.clone(), waves };
    if !pools_drawn.is_out_of_sight()
        && puddles.get(&pools.material).is_some_and(|pool| pool.extension != next)
        && let Some(mut pool) = puddles.get_mut(&pools.material)
    {
        pool.extension = next.clone();
    }
    let flows = open.get(&rivers.0).map(|water| water.extension.with(next.clone()));
    if let Some(flows) = flows
        && !rivers_drawn.is_out_of_sight()
        && open.get(&rivers.0).is_some_and(|water| water.extension != flows)
        && let Some(mut water) = open.get_mut(&rivers.0)
    {
        water.extension = flows;
    }
    let is_new = |ground: &Wet| {
        let ground = &ground.extension;
        ground.gloss != next.gloss || ground.waves != next.waves || ground.mirror != next.mirror
    };
    if grounds.get(&earth.0).is_some_and(is_new)
        && let Some(mut ground) = grounds.get_mut(&earth.0)
    {
        let ground = &mut ground.extension;
        (ground.gloss, ground.waves, ground.mirror) = (next.gloss, next.waves, next.mirror);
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
        app.add_plugins((MirrorPlugin, StirPlugin, OpenWaterPlugin))
            .init_resource::<Riders>()
            .add_systems(
                Update,
                (choose, fill, ripple, find_riders, show).chain().after(sky::light_the_street),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::weather::Wetness;

    #[test]
    fn a_pig_dents_the_water_more_than_a_muzzle() {
        let (muzzle, pig) = (dent(0.15), dent(0.9));
        assert!(pig.0 > 2.0 * muzzle.0 && pig.1 > 3.0 * muzzle.1);
        assert_eq!(dent(7.0), dent(1.0));
    }

    #[test]
    fn a_puddle_carries_the_colour_of_its_earth() {
        let (mud, clear) = (Vec3::new(0.147, 0.032, 0.0097), 0.25);
        let parts = made_of(mud, clear).value.to_le_bytes().map(|part| f32::from(part) / 255.0);
        for (part, color) in parts.into_iter().zip(mud.to_array()) {
            assert!((part * part - color).abs() < 0.002, "{part} for {color}");
        }
        assert!((parts[3] - clear).abs() < 0.003);
    }

    /// Whether the picture of the water still shows no wave after something touched it here.
    fn is_flat_after(at: Vec2, wetness: f32) -> bool {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Messages<Stirs>>();
        world.insert_resource(Wetness(wetness));
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        world.insert_resource(time);
        world.spawn((Camera3d::default(), Transform::from_xyz(0.0, 4.0, AHEAD)));
        world.run_system_once(fill).unwrap();
        // The shores need a moment to find out where water stands.
        for _ in 0..16 {
            world.run_system_once(ripple).unwrap();
        }
        world.write_message(Stirs { at, strength: 0.4 });
        world.run_system_once(ripple).unwrap();
        let picture = &world.resource::<Basin>().picture;
        let image = world.resource::<Assets<Image>>().get(picture).unwrap();
        let pixels = image.data.as_ref().unwrap();
        pixels.chunks_exact(4).all(|pixel| pixel == [128, 128, 0, 255])
    }

    #[test]
    fn water_waits_only_while_no_camera_sees_any_of_it() {
        let (hidden, seen) = (ViewVisibility::HIDDEN, ViewVisibility::VISIBLE);
        assert!(!nobody_sees([].iter()), "water that is not there yet");
        assert!(nobody_sees([hidden, hidden].iter()));
        assert!(!nobody_sees([hidden, seen].iter()));
    }

    #[test]
    fn only_water_moves_when_something_touches_it() {
        assert!(is_flat_after(Vec2::ZERO, 0.0));
        assert!(!is_flat_after(Vec2::ZERO, 1.0));
        assert!(is_flat_after(Vec2::X * 40.0, 1.0));
    }
}
