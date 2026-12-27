//! What the player sees of a broken part: it is smashed, bent, torn or gone until the repair, and
//! pieces fly off when it breaks. `puffs.rs` shows the smoke of a bike in a bad state, and
//! `town_view.rs` shows the workshop.
//!
//! `bike-broken.glb` has the parts that change shape. The game loads it at the start, so that
//! nothing blinks at the first hit. The boxes that stand in for the bike have only a wheel to bend.

use benskin_sim::{
    bike_kind::BikeKind,
    parts::{Broken, Part},
};
use bevy::{camera::primitives::Aabb, prelude::*, transform::TransformSystems};

use crate::{
    bike::Bike,
    bike_motion,
    bike_view::{BikeFile, HasParts},
    kit_view::RedSeat,
    parts::{Damage, PartBroke},
    pieces::{self, Lost, Thrown},
};

mod bent;

use bent::{BUCKLED, bend, bend_parts, buckle};

const BROKEN_MODEL: &str = "models/bike-broken.glb";
/// Where the origin of that model is on the model of the bike: `docs/reference/recipes.md` of
/// `benskin-assets` says so.
const BROKEN_PLACE: Vec3 = Vec3::new(-0.031, 0.176, 0.060);
/// How much smaller the headlamp of the trail bike is, and where its broken glass is then.
const TRAIL_LAMP: (f32, Vec3) = (0.86, Vec3::new(-0.125, 0.295, 0.052));
/// The same for the lamp of the scooter, which is high in the cover of its handlebar.
const SCOOTER_LAMP: (f32, Vec3) = (0.72, Vec3::new(-0.110, 0.473, 0.046));
/// Where the broken glass of the lamp of the tricycle is, and its broken mirror: both are on its body.
const KEKE_LAMP: Vec3 = Vec3::new(-0.147, 0.073, 0.060);
const KEKE_MIRROR: Vec3 = Vec3::new(-0.329, 0.104, 0.347);
/// The parts of the bike that another shape replaces, and the number of its mesh in the file.
const REPLACED: [(Part, &str, usize); 4] = [
    (Part::Seat, "seat", 0),
    (Part::Headlamp, "headlamp_glass", 1),
    (Part::Mirror, "mirror_left", 2),
    (Part::Mudguard, "mudguard_front", 3),
];
/// The parts that fall off.
const GONE: [(Part, &str); 1] = [(Part::Seat, "side_cover_left")];

/// A part that the bike moves in every frame, and that bends from there.
#[derive(Component)]
struct Fragile(Part);

/// What this look of the bike shows as broken.
#[derive(Component, Default)]
struct Shown(Broken);

/// Where a part is at rest: inside what holds it, and on the model of the bike.
#[derive(Component, Clone, Copy)]
struct AtRest {
    here: Transform,
    on_the_bike: GlobalTransform,
}

/// The broken shape of a part.
#[derive(Component)]
pub struct Smashed(pub Part);

/// A mesh of the bike that does not show while this part is broken, and how it showed before.
#[derive(Component)]
struct Away(Part, Visibility);

/// The mesh of a buckled wheel, before the hit.
#[derive(Component)]
struct Straight(Handle<Mesh>);

/// The broken shapes, in the order of the file.
#[derive(Resource)]
struct Shapes {
    meshes: [Handle<Mesh>; REPLACED.len()],
    material: Handle<StandardMaterial>,
}

/// Shows broken parts.
pub struct PartsViewPlugin;

impl Plugin for PartsViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<pieces::MostPieces>()
            .add_message::<Thrown>()
            .add_systems(Startup, load_the_shapes)
            .add_systems(
                Update,
                (
                    (find_the_parts, throw_pieces, mend).chain(),
                    (smash, buckle_the_wheel, bend).chain(),
                    (pieces::spawn, pieces::fly).chain(),
                )
                    .chain(),
            )
            .add_systems(
                PostUpdate,
                bend_parts.after(bike_motion::move_the_parts).before(TransformSystems::Propagate),
            );
    }
}

fn load_the_shapes(mut commands: Commands, assets: Res<AssetServer>) {
    let mesh = |mesh| {
        assets.load(GltfAssetLabel::Primitive { mesh, primitive: 0 }.from_asset(BROKEN_MODEL))
    };
    commands.insert_resource(Shapes {
        meshes: REPLACED.map(|(_, _, number)| mesh(number)),
        material: assets.load(format!("{BROKEN_MODEL}#Material0/std")),
    });
}

/// The bike has not moved its parts yet: they are at rest.
fn find_the_parts(
    mut commands: Commands,
    looks: Query<Entity, Added<HasParts>>,
    children: Query<&Children>,
    places: Query<(&Transform, &ChildOf)>,
    names: Query<&Name>,
) {
    for look in &looks {
        commands.entity(look).insert(Shown::default());
        for entity in children.iter_descendants(look) {
            let Ok((&here, _)) = places.get(entity) else { continue };
            let mut on_the_bike = here;
            let mut at = entity;
            while let Ok((_, holder)) = places.get(at)
                && holder.parent() != look
                && let Ok((place, _)) = places.get(holder.parent())
            {
                at = holder.parent();
                on_the_bike = *place * on_the_bike;
            }
            commands.entity(entity).insert(AtRest { here, on_the_bike: on_the_bike.into() });
            match names.get(entity).map(Name::as_str) {
                Ok("wheel_front") => commands.entity(entity).insert(Fragile(Part::Wheel)),
                Ok("mudguard_front") => commands.entity(entity).insert(Fragile(Part::Mudguard)),
                Ok("shock_left") => commands.entity(entity).insert(Fragile(Part::Shocks)),
                _ => continue,
            };
        }
    }
}

type Drawn = (&'static Mesh3d, Option<&'static Visibility>);

/// The meshes that show this part. Bevy puts the mesh of a model in a child of the named part.
fn meshes_of<'a>(
    part: Entity,
    children: &'a Query<&Children>,
    drawn: &'a Query<Drawn, Without<Smashed>>,
) -> impl Iterator<Item = (Entity, &'a Mesh3d, Visibility)> {
    let below = children.get(part).into_iter().flatten().copied();
    std::iter::once(part).chain(below).filter_map(|entity| {
        let (mesh, visibility) = drawn.get(entity).ok()?;
        Some((entity, mesh, visibility.copied().unwrap_or_default()))
    })
}

/// Puts back the meshes of what was repaired.
fn mend(
    mut commands: Commands,
    bike: Single<&Damage, With<Bike>>,
    looks: Query<&Shown>,
    smashed: Query<(Entity, &Smashed)>,
    away: Query<(Entity, &Away)>,
    straight: Query<(Entity, &Straight)>,
) {
    if looks.iter().all(|shown| shown.0 == bike.0) {
        return;
    }
    for (entity, _) in smashed.iter().filter(|(_, smashed)| !bike.0.has(smashed.0)) {
        commands.entity(entity).despawn();
    }
    for (entity, &Away(part, before)) in &away {
        if !bike.0.has(part) {
            commands.entity(entity).insert(before).remove::<Away>();
        }
    }
    if !bike.0.has(Part::Wheel) {
        for (entity, Straight(mesh)) in &straight {
            commands.entity(entity).insert(Mesh3d(mesh.clone())).remove::<Straight>();
        }
    }
}

/// Where the broken shape of a part is on this bike. Without one, the part keeps its own shape, and hangs
/// there.
fn broken_place(kind: BikeKind, part: Part) -> Option<Transform> {
    match (kind, part) {
        // The torn seat is as short as the usual one.
        (BikeKind::Giant | BikeKind::Keke | BikeKind::Cargo, Part::Seat) => None,
        // The shape is that of a low mudguard over a large wheel.
        (BikeKind::Trail | BikeKind::Scooter | BikeKind::Keke, Part::Mudguard) => None,
        (BikeKind::Keke, Part::Headlamp) => Some(Transform::from_translation(KEKE_LAMP)),
        (BikeKind::Keke, Part::Mirror) => Some(Transform::from_translation(KEKE_MIRROR)),
        (BikeKind::Trail | BikeKind::Scooter, Part::Headlamp) => {
            let (smaller, place) = if kind == BikeKind::Trail { TRAIL_LAMP } else { SCOOTER_LAMP };
            Some(Transform::from_translation(place).with_scale(Vec3::splat(smaller)))
        }
        _ => Some(Transform::from_translation(BROKEN_PLACE)),
    }
}

/// Hides what broke, and shows its broken shape.
fn smash(
    mut commands: Commands,
    (assets, shapes): (Res<AssetServer>, Res<Shapes>),
    bike: Single<&Damage, With<Bike>>,
    looks: Query<(Entity, &Shown, Option<&BikeFile>)>,
    children: Query<&Children>,
    parts: Query<(&Name, &AtRest)>,
    drawn: Query<Drawn, Without<Smashed>>,
) {
    for (look, shown, file) in &looks {
        let kind = file.map(|file| file.kind).unwrap_or_default();
        let broke = |part| bike.0.has(part) && !shown.0.has(part);
        if !Part::ALL.into_iter().any(broke) {
            continue;
        }
        for entity in children.iter_descendants(look) {
            let Ok((name, rest)) = parts.get(entity) else { continue };
            let gone = GONE.map(|(part, name)| (part, name, None));
            let replaced = REPLACED.map(|(part, name, mesh)| (part, name, Some(mesh)));
            for (part, _, shape) in
                gone.into_iter().chain(replaced).filter(|it| it.1 == name.as_str() && broke(it.0))
            {
                let shape = shape.map(|number| &shapes.meshes[number]);
                // Without the model, the whole part stays.
                if shape.is_some_and(|shape| assets.load_state(shape).is_failed()) {
                    continue;
                }
                let Some(place) = broken_place(kind, part) else { continue };
                for (mesh, _, before) in meshes_of(entity, &children, &drawn) {
                    commands.entity(mesh).insert((Away(part, before), Visibility::Hidden));
                }
                if let Some(shape) = shape {
                    commands.spawn((
                        Name::new("Broken part"),
                        Smashed(part),
                        ChildOf(entity),
                        Mesh3d(shape.clone()),
                        MeshMaterial3d(shapes.material.clone()),
                        GlobalTransform::from(place).reparented_to(&rest.on_the_bike),
                    ));
                }
            }
        }
    }
}

/// Gives a wheel that broke its buckled shape.
fn buckle_the_wheel(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    bike: Single<&Damage, With<Bike>>,
    looks: Query<(Entity, &Shown)>,
    children: Query<&Children>,
    names: Query<&Name>,
    drawn: Query<Drawn, Without<Smashed>>,
) {
    for (look, shown) in &looks {
        if shown.0.has(Part::Wheel) || !bike.0.has(Part::Wheel) {
            continue;
        }
        let is_wheel =
            |&part: &Entity| names.get(part).is_ok_and(|name| BUCKLED.contains(&name.as_str()));
        for part in children.iter_descendants(look).filter(is_wheel) {
            for (wheel, mesh, _) in meshes_of(part, &children, &drawn) {
                let Some(mut bent) = meshes.get(&mesh.0).cloned() else { continue };
                buckle(&mut bent);
                let bent = Mesh3d(meshes.add(bent));
                commands.entity(wheel).insert((bent, Straight(mesh.0.clone())));
            }
        }
    }
}

/// The part of the model that breaks into fragments, and the one that flies off whole.
fn lost(part: Part) -> (&'static str, Option<&'static str>) {
    match part {
        Part::Headlamp => ("headlamp_glass", None),
        Part::Wheel => ("wheel_front", None),
        Part::Mudguard => ("mudguard_front", None),
        Part::Seat => ("seat", Some("side_cover_left")),
        Part::Mirror => ("mirror_left", None),
        Part::Engine => ("engine", None),
        Part::Chain => ("chain", None),
        Part::Brakes => ("brake_rear", None),
        Part::Shocks => ("shock_left", None),
        Part::TailLamp => ("tail_lamp", None),
    }
}

type Whole = (&'static Mesh3d, &'static MeshMaterial3d<StandardMaterial>, &'static Aabb);

fn throw_pieces(
    mut broke: MessageReader<PartBroke>,
    mut thrown: MessageWriter<Thrown>,
    looks: Query<Entity, With<HasParts>>,
    children: Query<&Children>,
    names: Query<&Name>,
    drawn: Query<Whole>,
    red_seats: Query<Whole, With<RedSeat>>,
) {
    let lose = |(mesh, paint, size): (&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Aabb)| Lost {
        mesh: mesh.clone(),
        paint: paint.clone(),
        middle: size.center.into(),
    };
    let find = |name: &str| {
        looks
            .iter()
            .flat_map(|look| children.iter_descendants(look))
            .filter(|&it| names.get(it).is_ok_and(|found| found.as_str() == name))
            .flat_map(|it| children.iter_descendants(it))
            .find_map(|it| drawn.get(it).ok())
            .map(lose)
    };
    for &PartBroke(part) in broke.read() {
        let (smashed, whole) = lost(part);
        let red = red_seats.iter().next().filter(|_| part == Part::Seat).map(lose);
        let smashed = red.or_else(|| find(smashed));
        thrown.write(Thrown { part, smashed, whole: whole.and_then(find) });
    }
}

#[cfg(test)]
mod tests;
