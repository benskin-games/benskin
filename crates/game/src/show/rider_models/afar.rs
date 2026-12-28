//! How the other riders look where their models are not drawn: far away, and on the light levels also with
//! three clients. It is the same bike, the same rider and the same load, in one still mesh. So nobody turns
//! into someone else when they come nearer.
//!
//! One of each model sits once, unseen, on nothing: the pose comes from there.

use benskin_sim::traffic::Manner;
use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    Bikes, Dressed, RiderKind,
    bikes::{Paint, Shapes},
    on_the_bike, paint_of,
};
use crate::{
    figure::from_the_body,
    riders::TaxiLook,
    riders_view::Alike,
    soup::Soup,
    walking::{DrawnNear, Going, Model, Poses, StandIn},
};

/// Whoever sits for their picture, below one hidden body.
#[derive(Component)]
pub(super) struct Sits;

/// Everyone who sat already, in the space of their model, and the meshes made of them.
#[derive(Resource, Default)]
pub(super) struct Afar {
    people: HashMap<Model, Soup>,
    looks: HashMap<(RiderKind, Paint, Manner), Handle<Mesh>>,
}

/// Lets one of each model take their place.
pub(super) fn seat(mut commands: Commands) {
    commands.init_resource::<Afar>();
    let riders = RiderKind::ALL.map(|who| on_the_bike(who, Manner::Ordinary));
    let loads = [Manner::ThreeClients, Manner::WithGoat]
        .map(|manner| on_the_bike(RiderKind::Football, manner).split_off(1));
    let hidden = (Going::default(), DrawnNear(f32::MAX), Visibility::Hidden);
    commands.spawn((hidden, Transform::default())).with_children(|body| {
        for (model, keeps, _) in riders.into_iter().chain(loads).flatten() {
            body.spawn((Sits, model, keeps, Transform::default(), Visibility::Inherited));
        }
    });
}

/// Reads the pose of whoever sits, and lets them go.
pub(super) fn read_the_poses(
    mut commands: Commands,
    mut afar: ResMut<Afar>,
    sitters: Query<(Entity, &Model), With<Sits>>,
    poses: Poses,
    shapes: Shapes,
) {
    // One in each frame.
    let still = sitters.iter().find_map(|(it, model)| Some((it, *model, poses.still(it)?)));
    let Some((sitter, model, (mesh, file))) = still else { return };
    if let Some(person) = shapes.painted_as_in(&file, &mesh) {
        afar.people.insert(model, person);
    } else {
        error!("cannot read the paint of {}: a plain shape stands in for it", model.name());
    }
    commands.entity(sitter).despawn();
}

type Plain = (With<StandIn>, Without<Alike>);

/// Gives the plain shape of each rider the look of their models.
pub(super) fn look_alike(
    mut commands: Commands,
    mut afar: ResMut<Afar>,
    (bikes, mut meshes): (Res<Bikes>, ResMut<Assets<Mesh>>),
    riders: Query<(&TaxiLook, &Children), With<Dressed>>,
    mut plain: Query<(Entity, &ChildOf, &mut Mesh3d), Plain>,
) {
    for (shape, rider, mut mesh) in &mut plain {
        let Ok((look, _)) = riders.get(rider.parent()) else { continue };
        let (who, paint) = (RiderKind::of(look.number), paint_of(look));
        // Whoever hurries looks like the others.
        let hurries = look.manner == Manner::Hurried;
        let manner = if hurries { Manner::Ordinary } else { look.manner };
        let Afar { people, looks } = &mut *afar;
        let known = looks.get(&(who, paint, manner)).cloned();
        let Some(right) = known.or_else(|| {
            let whole = everyone(bikes.simple.get(&paint)?, who, manner, people)?;
            let new = meshes.add(whole.mesh());
            looks.insert((who, paint, manner), new.clone());
            Some(new)
        }) else {
            continue;
        };
        mesh.0 = right;
        commands.entity(shape).insert(Alike);
    }
}

/// This bike with everyone on it, seen from the middle of its body. `None` while someone still sits.
fn everyone(
    bike: &Soup,
    who: RiderKind,
    manner: Manner,
    people: &HashMap<Model, Soup>,
) -> Option<Soup> {
    let mut all = Soup::default();
    all.add(bike, from_the_body());
    for (model, _, place) in on_the_bike(who, manner) {
        all.add(people.get(&model)?, place);
    }
    Some(all)
}
