//! How the other riders look where their models are not drawn: far away, and on the light levels also with
//! three clients. It is the same bike, the same rider and the same load, in one still mesh. So nobody turns
//! into someone else when they come nearer. From where they are a few pixels high, the same mesh without
//! its small triangles shows.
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
    mirror::Eye,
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
    looks: HashMap<(RiderKind, Paint, Manner), Copies>,
}

/// The still copy of a rider, and the coarse one of it for further away.
#[derive(Component, Debug, Clone)]
pub(super) struct Copies([Handle<Mesh>; 2]);

/// From here on the coarse copy shows, in metres.
const COARSE_FROM: f32 = 55.0;
/// A copy stays until the rider is this share nearer, so that the two do not change all the time.
const KEEPS: f32 = 0.9;
/// The finest detail of the coarse copy, in metres: about a pixel at that distance on a phone.
const STEP: f32 = 0.1;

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
    assets: Res<AssetServer>,
) {
    // The picture of a person is a file of its own, and may come later than their shape.
    let is_whole = |model: &Model| {
        poses.file(model).is_some_and(|it| !assets.recursive_dependency_load_state(it).is_loading())
    };
    // One in each frame.
    let still = sitters
        .iter()
        .filter(|(_, model)| is_whole(model))
        .find_map(|(it, model)| Some((it, *model, poses.still(it)?)));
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
            let new = Copies([&whole, &whole.coarser(STEP)].map(|it| meshes.add(it.mesh())));
            looks.insert((who, paint, manner), new.clone());
            Some(new)
        }) else {
            continue;
        };
        mesh.0 = right.0[0].clone();
        commands.entity(shape).insert((Alike, right));
    }
}

/// Which of the two copies shows at this distance.
fn is_coarse(was: bool, distance: f32) -> bool {
    distance > COARSE_FROM * if was { KEEPS } else { 1.0 }
}

/// Shows the coarse copy of whoever is far away.
pub(super) fn choose_the_copy(
    eye: Single<&GlobalTransform, Eye>,
    mut riders: Query<(&Copies, &GlobalTransform, &mut Mesh3d)>,
) {
    for (Copies([fine, coarse]), place, mut mesh) in &mut riders {
        let distance = eye.translation().distance(place.translation());
        let right = if is_coarse(mesh.0 == *coarse, distance) { coarse } else { fine };
        if mesh.0 != *right {
            mesh.0 = right.clone();
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_rider_gets_the_coarse_copy_and_keeps_it_for_a_while() {
        let mut app = App::new();
        app.add_systems(Update, choose_the_copy);
        app.world_mut().spawn((Camera3d::default(), GlobalTransform::IDENTITY));
        let mut meshes = Assets::<Mesh>::default();
        let copies = [2.0, 1.0].map(|size| meshes.add(Cuboid::from_length(size)));
        let look = (Copies(copies.clone()), Mesh3d(copies[0].clone()));
        let rider = app.world_mut().spawn((look, GlobalTransform::IDENTITY)).id();
        let ways = [(40.0, 0), (54.0, 0), (56.0, 1), (54.0, 1), (45.0, 0)];
        for (distance, right) in ways {
            app.world_mut().entity_mut(rider).insert(GlobalTransform::from_xyz(distance, 0.0, 0.0));
            app.update();
            let shown = &app.world().get::<Mesh3d>(rider).unwrap().0;
            assert_eq!(*shown, copies[right], "{distance} m");
        }
    }
}
