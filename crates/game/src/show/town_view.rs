//! Shows the town with its models. Each thing has three looks, from its whole model down to its
//! largest parts, and shows one of them by its distance. Their colours are in their corners, so they
//! share one material. Only food and what has `Look::textured` wear a texture, except from far.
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
    chip,
    finish::{FinishPlugin, ModelDetail},
    flora::{FloraPlugin, Shapes, Solid, as_it_grew},
    ground::{Streamed, Town},
    lamps::StreetLamp,
    parts::Workshop,
    patch::{self, Lying, PatchPlugin},
    purse::{self, Kiosk},
    quality::{self, QualityChoice},
    roof_garden, sky,
    town::{Beside, Built, Edition, Parked, Placed},
    town_detail::{Better, Grade, improve},
    town_look::Look,
    travel::{MakesAhead, MapStage, OnEachMap, rides_over},
};

mod afar;
mod alone;
mod asleep;
mod beyond;
mod bridges;
mod built;
mod cloth;
mod coarse;
mod copies;
mod crowns;
mod dusty;
mod facades;
mod far;
mod far_groups;
mod far_mesh;
mod far_near;
mod files;
mod fine;
mod food;
mod gone;
mod large;
mod light_copies;
mod loading;
mod looks;
mod making;
mod memory;
mod mipmaps;
mod missing;
mod near;
mod parts;
mod pictures;
mod quays;
mod ranges;
mod squeeze;
mod veil;

pub(crate) use alone::Alone;
use bridges::Wholes;
pub use far::FarTown;
use far::{FarTowns, far_range, region};
pub(crate) use far_groups::{FarShapes, Tallest, Together};
pub use loading::Loading;
use looks::Looks;
pub(crate) use mipmaps::with_smaller_copies;
pub use missing::missing;
pub(crate) use pictures::texel;
pub(crate) use ranges::fade;
use ranges::{looks_of, patch_reach, quality_changed, range};
pub use veil::Veil;
pub(crate) use veil::takes_turns;

/// Farther than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// Shows the buildings, the goods, the trees, the poles, the kiosk and the workshop.
pub struct TownViewPlugin;

impl Plugin for TownViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FloraPlugin>() {
            app.add_plugins(FloraPlugin);
        }
        chip::watch(app);
        app.init_resource::<mipmaps::Shrinking>()
            .init_resource::<large::LargePictures>()
            .init_resource::<Loading>()
            .init_resource::<FarTowns>()
            .init_resource::<Better>()
            .init_resource::<Veil>()
            .init_resource::<pictures::Pictures>()
            .add_plugins((
                FinishPlugin,
                PatchPlugin,
                facades::add_to,
                roof_garden::add_to,
                asleep::add_to,
            ))
            .makes_ahead::<loading::Stands>()
            .on_each_map(MapStage::Now, || (loading::list, veil::close.run_if(not(rides_over))))
            .add_systems(
                Update,
                (
                    food::learn_the_colours,
                    (veil::share_the_frame, beyond::know, loading::ask, loading::read).chain(),
                    // The far town comes first: the models near the player wait for it.
                    (
                        far::join.run_if(veil::takes_turns(0)),
                        far_groups::join_the_parts,
                        far_near::leave_out_the_houses,
                        far_groups::show_the_far_groups,
                        loading::take,
                    )
                        .chain(),
                    (
                        pictures::load,
                        large::load.run_if(veil::takes_turns(1)),
                        mipmaps::shrink,
                        mipmaps::show,
                    )
                        .run_if(resource_exists::<Assets<Image>>),
                    (name_the_looks, bridges::build, quays::build),
                    undress.run_if(resource_changed::<Looks>.or_else(quality_changed)),
                    (dress, food::serve, alone::show).chain(),
                    (veil::close_for_a_new_level, veil::open).chain(),
                    gone::hide_the_broken,
                    cloth::light.after(sky::light_the_street),
                    (follow_the_tier, food::follow_the_tier)
                        .run_if(quality_changed.or_else(resource_changed::<ModelDetail>))
                        .after(dress),
                    crowns::follow_the_tier.run_if(quality_changed),
                    improve,
                    (
                        fine::open.run_if(not(resource_exists::<fine::FineVehicles>)),
                        fine::read.run_if(resource_exists::<fine::FineVehicles>),
                        fine::choose.run_if(
                            resource_exists::<fine::FineVehicles>.and_then(veil::takes_turns(2)),
                        ),
                    )
                        .chain(),
                )
                    .chain(),
            );
    }

    fn finish(&self, app: &mut App) {
        // It needs the materials, which other plugins bring.
        app.init_resource::<food::Colours>().init_resource::<Looks>();
    }
}

/// The parts of a vehicle whose wheels turn.
struct Rolling<Part> {
    /// All but the wheels.
    frame: Part,
    /// The wheel of the left side. The one of the right side is the same, turned around.
    wheel: Part,
    /// The only wheel in front, of a vehicle that has three.
    front: Option<Part>,
    /// The middle of each wheel.
    at: Vec<Vec3>,
    /// The glass of its lamps while they shine.
    glass: Part,
    lamps: LampsAt,
}

impl Rolling<Mesh> {
    /// The same with a handle in place of each mesh.
    fn kept(self, mut keep: impl FnMut(Mesh) -> Handle<Mesh>) -> Rolling<Handle<Mesh>> {
        let Self { frame, wheel, front, at, glass, lamps } = self;
        let front = front.map(&mut keep);
        Rolling { frame: keep(frame), wheel: keep(wheel), front, at, glass: keep(glass), lamps }
    }
}

/// The only wheel in front.
#[derive(Component)]
struct InFront;

/// One of the looks of something: 0 is the whole model.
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

type Naked = (With<Look>, Without<Dressed>);
/// What a thing without its models looks like, where it is, and whether it drives.
type Bare = (Entity, &'static Look, &'static Transform, Has<Car>);

fn dress(
    mut commands: Commands,
    (looks, better): (Res<Looks>, Res<Better>),
    (town, far): (Res<Town>, Res<FarTowns>),
    (solid, mut shapes): (Res<Solid>, ResMut<Shapes>),
    asked: Res<ModelDetail>,
    choice: Option<Res<QualityChoice>>,
    (waiting, wholes): (Query<Bare, Naked>, Wholes),
) {
    let level = quality::now(choice);
    let grade = Grade::of(level, *asked);
    for (entity, look, foot, drives) in &waiting {
        let look = look.on(level);
        let Some(meshes) = looks.meshes.get(&look) else { continue };
        if !crowns::is_ready(look, &looks) {
            continue;
        }
        let at = wholes.place_of(entity).unwrap_or(foot.translation);
        if !drives && !far.makes_room(look.plain(), region(&town.0, at)) {
            continue;
        }
        let place = place_of(look) * as_it_grew(look, foot.translation, &solid, &mut shapes);
        let textured = looks.textured.get(&look);
        let rolling = looks.rolling.get(&look).filter(|_| drives);
        if let Some(rolling) = rolling {
            commands.entity(entity).insert(rolling.lamps);
        }
        commands.entity(entity).insert((Dressed, Wears(look))).with_children(|thing| {
            for detail in looks_of(look, drives) {
                let mesh = &meshes[usize::from(detail)];
                let mesh = rolling.filter(|_| detail == 0).map_or(mesh, |it| &it.frame);
                let better = better.copy(look, grade).filter(|_| detail == 0);
                let mut thing = thing.spawn((
                    Detail(detail),
                    Name::new(format!(
                        "{look:?}#{detail}{}",
                        if better.is_some() { "fine" } else { "" }
                    )),
                    Streamed,
                    Mesh3d(better.unwrap_or(mesh).clone()),
                    range(look, detail, level, drives),
                    place,
                ));
                // The far look has plain colours in its corners, except that of goods on the ground.
                let mossy = looks.mossy.get(&look).filter(|_| detail < 2);
                match textured.filter(|_| detail < 2 || look.is_spread_goods()) {
                    Some(paint) => thing.insert(MeshMaterial3d(paint.clone())),
                    None if look.is_plant() => looks.plants.put_on(&mut thing, look, detail == 2),
                    None => thing.insert(MeshMaterial3d(mossy.unwrap_or(&looks.paint).clone())),
                };
            }
            afar::put(look, &looks, level, place, thing);
            crowns::put(look, &looks, level, thing);
            if let Some(mesh) = looks.patches.get(&look) {
                thing.spawn((
                    Lying { mesh: mesh.clone(), reach: patch_reach(look, level), moves: drives },
                    Streamed,
                    place * patch::raised(),
                ));
            }
            let wheels = rolling.zip(textured).into_iter();
            for (rolling, paint, &at) in
                wheels.flat_map(|(it, paint)| it.at.iter().map(move |at| (it, paint, at)))
            {
                let front = rolling.front.as_ref().filter(|_| at.x == 0.0);
                let around = Quat::from_rotation_y(if at.x > 0.0 { 0.0 } else { PI });
                let mut thing = thing.spawn((
                    Detail(0),
                    Wheel,
                    Streamed,
                    Mesh3d(front.unwrap_or(&rolling.wheel).clone()),
                    MeshMaterial3d(paint.clone()),
                    range(look, 0, level, drives),
                    Transform::from_translation(at).with_rotation(around),
                ));
                if front.is_some() {
                    thing.insert(InFront);
                }
            }
            if let Some(rolling) = rolling {
                thing.spawn((
                    LitGlass,
                    Streamed,
                    VisibilityRange {
                        start_margin: 0.0..0.0,
                        end_margin: fade(LAMPS_SHOW),
                        use_aabb: false,
                    },
                    Mesh3d(rolling.glass.clone()),
                    MeshMaterial3d(looks.lit.clone()),
                    NotShadowCaster,
                    Visibility::Hidden,
                ));
            }
            cloth::put(look, &looks, thing);
        });
    }
}

/// Something that shows its models.
#[derive(Component)]
pub struct Dressed;

/// The look whose models something shows: on a light level, a plain tree stands for each other one.
#[derive(Component)]
struct Wears(Look);

/// Another level may show another tree. The old one stays until the models of the new one are there.
fn undress(
    mut commands: Commands,
    looks: Res<Looks>,
    choice: Option<Res<QualityChoice>>,
    dressed: Query<(Entity, &Look, &Wears)>,
) {
    let level = quality::now(choice);
    for (entity, look, worn) in &dressed {
        let right = look.on(level);
        if right != worn.0 && looks.meshes.contains_key(&right) {
            commands.entity(entity).despawn_children().remove::<(Dressed, Wears)>();
        }
    }
}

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
            let look = look.on(level);
            *shown = range(look, detail.0, level, drives);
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
