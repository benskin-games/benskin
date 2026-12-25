//! Shows the town with its models. Each thing has three looks, from its whole model down to its
//! largest parts, and shows one of them by its distance. Their colours are in their corners, so
//! they all share one material and no texture. Only a vehicle has a texture, except from far,
//! and so does any look with `Look::textured`.
//!
//! The far looks of what people built are always there, joined into a few large meshes: a draw call
//! for each kind of house would be too many. The parts of a far look are also in the nearer looks,
//! a little further out, so nobody sees both. At the same place, the two would flicker.

use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI},
};

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    cars::Car,
    cars_view::{LAMPS_SHOW, LampsAt, LitGlass, Wheel},
    finish::{FinishPlugin, ModelDetail},
    flora::{FloraPlugin, Shapes, Solid, as_it_grew},
    ground::{Span, Streamed},
    lamps::{self, StreetLamp},
    parts::Workshop,
    patch::{self, Lying, PatchPlugin},
    purse::{self, Kiosk},
    quality::{self, QualityChoice},
    sky::{self, StreetLight},
    town::{Beside, Built, Edition, Parked, Placed},
    town_detail::{Better, Grade, improve},
    town_look::{BridgeLook, Look, Reach},
    travel::MapStage,
};

mod built;
mod copies;
mod far;
mod fine;
mod gone;
mod making;
mod mipmaps;
mod parts;
mod pictures;

pub use far::FarTown;
use far::far_range;
pub(crate) use making::{Files, Making, texel};
use making::{Looks, load, make, read};
pub(crate) use mipmaps::with_smaller_copies;

/// A rider sees wheels turn up to here at least, in metres.
const ROLLS_WITHIN: f32 = 18.0;
/// Farther than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// The patches on the ground show at least and at most this far, in metres. They fade out on the way.
const PATCHES_SHOW: (f32, f32) = (12.0, 70.0);
/// So much further on the levels from Strong up.
const PATCHES_SHOW_FURTHER: f32 = 2.0;
/// How much light comes through the cloth of a parasol, right above its bulb.
const THROUGH_THE_CLOTH: f32 = 2.6;
/// Farther than this, only the glow of its bulb shows, in metres. Each cloth is a draw call.
const CLOTH_SHINES_UP_TO: f32 = 120.0;

/// Shows the buildings, the goods, the trees, the poles, the kiosk and the workshop.
pub struct TownViewPlugin;

impl Plugin for TownViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        app.init_resource::<mipmaps::Shrinking>()
            .init_resource::<pictures::Pictures>()
            .add_plugins((FinishPlugin, PatchPlugin))
            .add_systems(Startup, load)
            .add_systems(MapStage::Now, far::join_the_next)
            .add_systems(
                Update,
                (
                    read.run_if(resource_exists::<Files>),
                    make.run_if(resource_exists::<Making>),
                    far::show_the_next.run_if(resource_exists::<far::NextFar>),
                    (pictures::load, mipmaps::shrink, mipmaps::show)
                        .run_if(resource_exists::<Assets<Image>>),
                    (name_the_looks, build_the_bridges),
                    dress.run_if(resource_exists::<Looks>),
                    gone::hide_the_broken,
                    light_the_cloth.after(sky::light_the_street),
                    follow_the_tier
                        .run_if(
                            resource_exists_and_changed::<QualityChoice>
                                .or_else(resource_changed::<ModelDetail>),
                        )
                        .after(dress),
                    improve.run_if(resource_exists::<Better>),
                    (
                        fine::open.run_if(not(resource_exists::<fine::FineVehicles>)),
                        fine::read.run_if(resource_exists::<fine::FineVehicles>),
                        fine::choose.run_if(
                            resource_exists::<Looks>
                                .and_then(resource_exists::<fine::FineVehicles>),
                        ),
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

/// The parts of a vehicle whose wheels turn.
struct Rolling<Part> {
    /// All but the wheels.
    frame: Part,
    /// The wheel of the left side. The one of the right side is the same, turned around.
    wheel: Part,
    /// The middle of each wheel.
    at: Vec<Vec3>,
    /// The glass of its lamps while they shine.
    glass: Part,
    lamps: LampsAt,
}

impl Rolling<Mesh> {
    /// The same with a handle in place of each mesh.
    fn kept(self, mut keep: impl FnMut(Mesh) -> Handle<Mesh>) -> Rolling<Handle<Mesh>> {
        let Self { frame, wheel, at, glass, lamps } = self;
        Rolling { frame: keep(frame), wheel: keep(wheel), at, glass: keep(glass), lamps }
    }
}

/// The light that comes through a parasol at night.
#[derive(Component)]
struct LitCloth;

/// One of the three looks of something: 0 is the whole model.
#[derive(Component)]
pub struct Detail(pub u8);

type New<Kind> = (With<Kind>, Without<Look>);

type NewOf<'w, 's, Kind> = Query<'w, 's, (Entity, &'static Kind), New<Kind>>;

fn name_the_looks(
    mut commands: Commands,
    buildings: Query<(Entity, &Built, &Edition), New<Built>>,
    objects: Query<(Entity, &Placed, &Transform), New<Placed>>,
    (parked, cars, kept): (NewOf<Parked>, NewOf<Car>, NewOf<Beside>),
    lamps: Query<Entity, New<StreetLamp>>,
    kiosks: Query<Entity, New<Kiosk>>,
    workshops: Query<Entity, New<Workshop>>,
) {
    let buildings = buildings.iter().map(|(it, kind, edition)| (it, Look::of(kind.0, edition.0)));
    let looks = buildings
        .chain(
            objects.iter().map(|(it, kind, at)| (it, Look::of_object(kind.0, at.translation.xz()))),
        )
        .chain(parked.iter().map(|(it, kind)| (it, Look::Vehicle(kind.0))))
        .chain(cars.iter().map(|(it, car)| (it, Look::Vehicle(car.kind()))))
        .chain(kept.iter().map(|(it, kind)| (it, Look::Beside(kind.0))))
        .chain(lamps.iter().map(|it| (it, Look::Lamp)))
        .chain(kiosks.iter().map(|it| (it, Look::Kiosk)))
        .chain(workshops.iter().map(|it| (it, Look::Workshop)));
    for (entity, look) in looks {
        commands.entity(entity).insert(look).insert_if_new(Visibility::default());
    }
}

/// Gives each bridge its model. The bridge itself keeps its size, so its model is a child.
fn build_the_bridges(mut commands: Commands, bridges: Query<(Entity, &Span), Added<Span>>) {
    for (entity, Span(bridge)) in &bridges {
        let look = BridgeLook::of(bridge);
        let place = Transform::from_scale(look.stretched(bridge));
        commands.entity(entity).insert_if_new(Visibility::default()).with_child((
            Look::Bridge(look),
            place,
            Visibility::default(),
        ));
    }
}

/// Where the models of a look are, seen from the entity. The kiosk and the workshop have their
/// origin in the middle of their box, and look towards the main street.
pub(crate) fn place_of(look: Look) -> Transform {
    let (down, turn) = match look {
        Look::Kiosk => (purse::KIOSK_SIZE.y / 2.0, -FRAC_PI_2),
        Look::Workshop => (crate::parts::WORKSHOP_SIZE.y / 2.0, FRAC_PI_2),
        _ => (0.0, 0.0),
    };
    Transform::from_xyz(0.0, -down, 0.0).with_rotation(Quat::from_rotation_y(turn))
}

/// From how far one of the three looks shows, and up to how far.
fn range(look: Look, detail: u8, level: Level, drives: bool) -> VisibilityRange {
    let Reach { mut whole, middle } = look.reach(level);
    if drives {
        // Only the whole model has wheels that turn.
        whole = whole.max(ROLLS_WITHIN);
    }
    match detail {
        0 => VisibilityRange::abrupt(0.0, whole),
        1 => VisibilityRange::abrupt(whole, middle),
        _ => VisibilityRange::abrupt(middle, look.last_seen(level).unwrap_or(OUT_OF_SIGHT)),
    }
}

/// How far away the patch of a look is gone. There it is a thin line.
fn patch_reach(look: Look, level: Level) -> f32 {
    let further = if level >= Level::Strong { PATCHES_SHOW_FURTHER } else { 1.0 };
    further * look.reach(level).whole.clamp(PATCHES_SHOW.0, PATCHES_SHOW.1)
}

fn dress(
    mut commands: Commands,
    (looks, better): (Res<Looks>, Res<Better>),
    (solid, mut shapes): (Res<Solid>, ResMut<Shapes>),
    asked: Res<ModelDetail>,
    choice: Option<Res<QualityChoice>>,
    waiting: Query<(Entity, &Look, &Transform, Has<Car>), Without<Dressed>>,
) {
    let level = quality::now(choice);
    let grade = Grade::of(level, *asked);
    for (entity, look, foot, drives) in &waiting {
        let look = look.on(level);
        let place = place_of(look) * as_it_grew(look, foot.translation, &solid, &mut shapes);
        let Some(meshes) = looks.meshes.get(&look) else { continue };
        // The kiosk and the workshop are not on the list of what stands on the map.
        let is_joined =
            !drives && !look.is_plant() && !matches!(look, Look::Kiosk | Look::Workshop);
        let details = if is_joined { 2 } else { 3 };
        let textured = looks.textured.get(&look);
        let rolling = looks.rolling.get(&look).filter(|_| drives);
        if let Some(rolling) = rolling {
            commands.entity(entity).insert(rolling.lamps);
        }
        commands.entity(entity).insert(Dressed).with_children(|thing| {
            for (detail, mesh) in (0..).zip(meshes).take(details) {
                let mesh = rolling.filter(|_| detail == 0).map_or(mesh, |it| &it.frame);
                let better = better.copy(look, grade).filter(|_| detail == 0);
                let mut thing = thing.spawn((
                    Detail(detail),
                    Streamed,
                    Mesh3d(better.unwrap_or(mesh).clone()),
                    range(look, detail, level, drives),
                    place,
                ));
                // The far look has plain colours in its corners.
                match textured.filter(|_| detail < 2) {
                    Some(paint) => thing.insert(MeshMaterial3d(paint.clone())),
                    None if look.is_plant() => thing.insert(MeshMaterial3d(looks.leaves.clone())),
                    None => thing.insert(MeshMaterial3d(looks.paint.clone())),
                };
            }
            if let Some(mesh) = looks.patches.get(&look) {
                thing.spawn((
                    Lying { mesh: mesh.clone(), reach: patch_reach(look, level), moves: false },
                    Streamed,
                    place * patch::raised(),
                ));
            }
            let wheels = rolling.zip(textured).into_iter();
            for (wheel, paint, &at) in
                wheels.flat_map(|(it, paint)| it.at.iter().map(move |at| (&it.wheel, paint, at)))
            {
                let around = Quat::from_rotation_y(if at.x > 0.0 { 0.0 } else { PI });
                thing.spawn((
                    Detail(0),
                    Wheel,
                    Streamed,
                    Mesh3d(wheel.clone()),
                    MeshMaterial3d(paint.clone()),
                    range(look, 0, level, drives),
                    Transform::from_translation(at).with_rotation(around),
                ));
            }
            if let Some(rolling) = rolling {
                thing.spawn((
                    LitGlass,
                    Streamed,
                    VisibilityRange::abrupt(0.0, LAMPS_SHOW),
                    Mesh3d(rolling.glass.clone()),
                    MeshMaterial3d(looks.lit.clone()),
                    NotShadowCaster,
                    Visibility::Hidden,
                ));
            }
            // `light_the_cloth` gives it the shape of the copy that shows.
            if let Some([cloth, _]) = looks.cloth.get(&look) {
                thing.spawn((
                    LitCloth,
                    VisibilityRange::abrupt(0.0, CLOTH_SHINES_UP_TO),
                    Mesh3d(cloth.clone()),
                    MeshMaterial3d(looks.shine.clone()),
                    NotShadowCaster,
                    place_of(look),
                    Visibility::Hidden,
                ));
            }
        });
    }
}

fn light_the_cloth(
    light: Option<Res<StreetLight>>,
    made: Option<(Res<Looks>, Res<Better>)>,
    (choice, asked): (Option<Res<QualityChoice>>, Res<ModelDetail>),
    mut materials: ResMut<Assets<StandardMaterial>>,
    things: Query<&Look>,
    mut cloths: Query<(&ChildOf, &mut Mesh3d, &mut Visibility), With<LitCloth>>,
) {
    let (Some(light), Some((looks, better))) = (light, made) else { return };
    let grade = Grade::of(quality::now(choice), *asked);
    let shown = if light.lamps > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    for (thing, mut mesh, mut visibility) in &mut cloths {
        visibility.set_if_neq(shown);
        let Ok(look) = things.get(thing.parent()) else { continue };
        let Some([plain, round]) = looks.cloth.get(look) else { continue };
        // Any other light would lie partly under the cloth.
        let is_round = grade == Grade::Round && better.copy(*look, grade).is_some();
        let right = if is_round { round } else { plain };
        if mesh.0 != *right {
            mesh.0 = right.clone();
        }
    }
    if (light.is_changed() || looks.is_added())
        && let Some(mut shine) = materials.get_mut(&looks.shine)
    {
        shine.base_color = (lamps::on_the_ground() * (THROUGH_THE_CLOTH * light.lamps)).into();
    }
}

/// Something that shows its models.
#[derive(Component)]
pub struct Dressed;

fn follow_the_tier(
    choice: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    made: Option<(Res<Looks>, Res<Better>)>,
    looks: Query<(&Look, Has<Car>)>,
    mut details: Query<(&Detail, &ChildOf, &mut VisibilityRange, &mut Mesh3d)>,
    mut regions: Query<(&FarTown, &mut VisibilityRange), Without<Detail>>,
    mut patches: Query<(&ChildOf, &mut Lying)>,
) {
    let level = quality::now(choice);
    for (far, mut shown) in &mut regions {
        *shown = far_range(far, level);
    }
    for (thing, mut patch) in &mut patches {
        if let Ok((&look, _)) = looks.get(thing.parent()) {
            patch.reach = patch_reach(look, level);
        }
    }
    for (detail, thing, mut shown, mut mesh) in &mut details {
        if let Ok((&look, drives)) = looks.get(thing.parent()) {
            let is_tree = matches!(look, Look::Tree(_));
            let look = look.on(level);
            *shown = range(look, detail.0, level, drives);
            if is_tree
                && let Some((plain, _)) = &made
                && let Some(right) =
                    plain.meshes.get(&look).and_then(|it| it.get(usize::from(detail.0)))
            {
                // Another level may show another tree.
                mesh.set_if_neq(Mesh3d(right.clone()));
            }
            // A car that drives has wheels of its own, and no better copy.
            if detail.0 == 0
                && !drives
                && let Some((plain, better)) = &made
                && let Some([whole, ..]) = plain.meshes.get(&look)
            {
                let shown = better.copy(look, Grade::of(level, *asked)).unwrap_or(whole);
                if mesh.0 != *shown {
                    mesh.0 = shown.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
