//! People who fall: the bones of their model follow a [`Body`] without strength, and go back to
//! their clip when they get up. It is for the eyes only, and moves nothing in the game.

use avian3d::prelude::{RigidBody, Sensor, SpatialQuery, SpatialQueryFilter};
use bevy::{
    app::AnimationSystems, ecs::system::SystemParam, prelude::*, transform::TransformSystems,
};

use crate::{
    ground::{Ground, Shape},
    patch::Lying,
};

mod body;

pub(crate) use body::FEET;
pub(crate) use body::{Body, POINTS};
use body::{HIPS, LIMBS, NAMES, NECK, STEP, off_the_ground};

/// A frame shows this many steps at most: a slow device must not get slower.
const MOST_STEPS: usize = 12;

/// Whoever hangs over an edge with the hips this much lower slips off it, in metres.
const HANGS: f32 = 0.1;
/// How far they slip in one step, in metres.
const SLIPS: f32 = 0.02;

/// The model of someone who falls.
#[derive(Component, Debug, Clone)]
#[require(Bones)]
pub(crate) struct Tumble {
    pub(crate) body: Body,
    /// How much the bones follow the body, from 0 to 1. The rest follows the clip.
    pub(crate) weight: f32,
    /// Time that no step has used yet, in seconds.
    left: f32,
}

impl Tumble {
    pub(crate) fn new(body: Body) -> Self {
        Self { body, weight: 1.0, left: 0.0 }
    }
}

/// The bones of a model, in the order of [`NAMES`].
#[derive(Component, Debug, Clone, Default)]
pub(crate) struct Bones(pub(crate) Option<[Entity; POINTS]>);

/// Finds the bones of a model.
#[derive(SystemParam)]
pub(crate) struct Skeleton<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    places: Query<'w, 's, &'static GlobalTransform>,
}

impl Skeleton<'_, '_> {
    /// The bones below this entity, once all of them are there.
    pub(crate) fn of(&self, model: Entity) -> Bones {
        Bones(self.bones(model))
    }

    fn bones(&self, model: Entity) -> Option<[Entity; POINTS]> {
        let mut found = [None; POINTS];
        for part in self.children.iter_descendants(model) {
            let Ok(name) = self.names.get(part) else { continue };
            if let Some(at) = NAMES.iter().position(|it| *it == name.as_str()) {
                found[at].get_or_insert(part);
            }
        }
        let bones: Vec<_> = found.into_iter().flatten().collect();
        bones.try_into().ok()
    }

    /// Where the bones below this entity were in the last frame.
    pub(crate) fn points(&self, model: Entity) -> Option<[Vec3; POINTS]> {
        let places = self.bones(model)?.map(|bone| self.places.get(bone).ok());
        let points: Vec<_> = places.into_iter().flatten().map(|it| it.translation()).collect();
        points.try_into().ok()
    }
}

/// Moves the bodies and bends the bones.
pub(crate) struct TumblePlugin;

impl Plugin for TumblePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (find_the_bones, fall).chain()).add_systems(
            PostUpdate,
            (bend, darken_the_ground)
                .chain()
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        );
        app.add_observer(leave_the_ground);
    }
}

fn find_the_bones(skeleton: Skeleton, mut models: Query<(Entity, &mut Bones), With<Tumble>>) {
    for (model, mut bones) in &mut models {
        if bones.0.is_none()
            && let Some(found) = skeleton.bones(model)
        {
            bones.0 = Some(found);
        }
    }
}

/// What stands in the way of someone who falls. Whatever moves by itself does not.
#[derive(SystemParam)]
pub(crate) struct Walls<'w, 's> {
    spatial: SpatialQuery<'w, 's>,
    solids: Query<'w, 's, &'static RigidBody, (Without<Sensor>, Without<Ground>)>,
    shape: Res<'w, Shape>,
}

impl Walls<'_, '_> {
    /// How far to push a point out of the ground and of what stands there.
    pub(crate) fn push(&self, at: Vec3, thick: f32) -> Vec3 {
        let ground = off_the_ground(at, thick, self.shape.0.height(at.x, at.z));
        let solid = |it| self.solids.get(it).is_ok_and(|body| !body.is_dynamic());
        let filter = SpatialQueryFilter::default();
        let near = self.spatial.project_point_predicate(at, true, &filter, &solid);
        let wall = near.and_then(|near| {
            let away = at - near.point;
            // Inside, the point goes back to the nearest side.
            if near.is_inside {
                let side = self.spatial.project_point_predicate(at, false, &filter, &solid)?;
                let out = (side.point - at).try_normalize()?;
                return Some(side.point + out * thick - at);
            }
            let (out, distance) = (away.try_normalize()?, away.length());
            (distance < thick).then(|| out * (thick - distance))
        });
        ground + wall.unwrap_or_default()
    }

    /// The same for a point of someone whose hips are here: nobody stays hanging on the edge of a car.
    fn push_off(&self, at: Vec3, thick: f32, hips: Vec3) -> Vec3 {
        slips_off(self.push(at, thick), at, hips)
    }
}

/// What lifts a point far above the hips is an edge: the point goes back to the side of the hips.
fn slips_off(push: Vec3, at: Vec3, hips: Vec3) -> Vec3 {
    if at.y > hips.y + HANGS && push.y > 0.5 * push.length() {
        (hips - at).with_y(0.0).normalize_or_zero() * SLIPS
    } else {
        push
    }
}

pub(crate) fn fall(time: Res<Time>, walls: Walls, mut bodies: Query<&mut Tumble>) {
    for mut tumble in &mut bodies {
        tumble.left += time.delta_secs();
        let steps = (tumble.left / STEP) as usize;
        tumble.left -= steps as f32 * STEP;
        for _ in 0..steps.min(MOST_STEPS) {
            let hips = tumble.body.points()[HIPS];
            tumble.body.step(&|at, thick| walls.push_off(at, thick, hips));
        }
    }
}

pub(crate) type Places<'w, 's> = Query<'w, 's, (&'static mut Transform, Option<&'static ChildOf>)>;

/// Where this entity is now, before the engine works it out.
pub(crate) fn place_of(entity: Entity, places: &Places) -> Transform {
    let mut place = Transform::IDENTITY;
    let mut next = Some(entity);
    while let Some((own, parent)) = next.and_then(|it| places.get(it).ok()) {
        place = *own * place;
        next = parent.map(ChildOf::parent);
    }
    place
}

pub(crate) fn holder_of(entity: Entity, places: &Places) -> Transform {
    let parent = places.get(entity).ok().and_then(|it| it.1).map(ChildOf::parent);
    parent.map_or(Transform::IDENTITY, |parent| place_of(parent, places))
}

/// The clips have moved the bones already: each one turns from there to where the body has it.
pub(crate) fn bend(models: Query<(&Tumble, &Bones)>, mut places: Places) {
    for (tumble, bones) in &models {
        let Some(bones) = bones.0 else { continue };
        let clip = bones.map(|bone| place_of(bone, &places));
        let from = clip.map(|it| it.translation);
        let to = tumble.body.points();
        let trunk = tumble.body.trunk() * body::trunk(&from).inverse();
        let turn = |bone: usize, turned: Quat, places: &mut Places| {
            let holder = holder_of(bones[bone], places).rotation;
            let wanted = holder.inverse() * turned * clip[bone].rotation;
            if let Ok((mut place, _)) = places.get_mut(bones[bone]) {
                place.rotation = place.rotation.slerp(wanted.normalize(), tumble.weight);
            }
        };
        let hips = holder_of(bones[HIPS], &places).compute_affine().inverse();
        let hips = hips.transform_point3(to[HIPS]);
        turn(HIPS, trunk, &mut places);
        if let Ok((mut place, _)) = places.get_mut(bones[HIPS]) {
            place.translation = place.translation.lerp(hips, tumble.weight);
        }
        for (start, end) in LIMBS {
            let was = trunk * (from[end] - from[start]).normalize_or(Vec3::Y);
            let is = (to[end] - to[start]).normalize_or(Vec3::Y);
            turn(start, Quat::from_rotation_arc(was, is) * trunk, &mut places);
        }
        debug_assert_eq!(LIMBS[0].0, NECK);
        if tumble.weight > 0.0 && tumble.weight < 1.0 {
            let lowest = |points: &[Vec3]| points.iter().map(|it| it.y).fold(f32::MAX, f32::min);
            let wanted = lowest(&from).lerp(lowest(to), tumble.weight);
            let is = lowest(&bones.map(|bone| place_of(bone, &places).translation));
            let holder = holder_of(bones[HIPS], &places).compute_affine().inverse();
            // Whoever gets up turns and rises at once: without this, they would float.
            if let Ok((mut place, _)) = places.get_mut(bones[HIPS]) {
                place.translation += holder.transform_vector3(Vec3::Y * (wanted - is));
            }
        }
    }
}

type Patches<'w, 's> = Query<'w, 's, (Entity, &'static ChildOf), With<Lying>>;

/// The dark patch on the ground stays under the body, between the hips and the feet.
fn darken_the_ground(models: Query<&Bones, With<Tumble>>, patches: Patches, mut places: Places) {
    for (patch, model) in &patches {
        let Ok(Bones(Some(bones))) = models.get(model.parent()) else { continue };
        let [one, other] = FEET;
        let points = [HIPS, one, other].map(|at| place_of(bones[at], &places).translation);
        let middle = points.iter().sum::<Vec3>() / points.len() as f32;
        let back = place_of(model.parent(), &places).compute_affine().inverse();
        let under = back.transform_point3(middle);
        if let Ok((mut place, _)) = places.get_mut(patch) {
            place.translation = under.with_y(place.translation.y);
        }
    }
}

/// Whoever is on their feet has the patch below them again.
fn leave_the_ground(
    gone: On<Remove<Tumble>>,
    patches: Patches,
    mut places: Query<&mut Transform, With<Lying>>,
) {
    for (patch, _) in patches.iter().filter(|it| it.1.parent() == gone.entity) {
        if let Ok(mut place) = places.get_mut(patch) {
            place.translation = Vec3::Y * place.translation.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::{body::tests::STANDS, *};

    /// Bones that hang from the hips one after the other, as in a model that stands.
    fn model(world: &mut World) -> Entity {
        let holders =
            [None, Some(0), Some(1), Some(1), Some(3), Some(4), Some(1), Some(6), Some(7)];
        let legs = [Some(0), Some(9), Some(10), Some(0), Some(12), Some(13)];
        let model = world.spawn((Transform::from_xyz(3.0, 0.0, 1.0), GlobalTransform::default()));
        let model = model.id();
        let mut bones: Vec<Entity> = Vec::new();
        for (at, holder) in holders.into_iter().chain(legs).enumerate() {
            let (holder, from) =
                holder.map_or((model, Vec3::ZERO), |it: usize| (bones[it], STANDS[it]));
            let place = Transform::from_translation(STANDS[at] - from);
            bones.push(world.spawn((Name::new(NAMES[at]), place, ChildOf(holder))).id());
        }
        model
    }

    #[test]
    fn the_bones_go_where_the_body_is() {
        let mut world = World::new();
        let model = model(&mut world);
        let mut body = Body::new(STANDS, Vec3::new(1.0, 1.0, 4.0), Vec3::Z * 2.0);
        for _ in 0..90 {
            body.step(&|at, thick| off_the_ground(at, thick, 0.0));
        }
        let points = *body.points();
        world.entity_mut(model).insert(Tumble::new(body));
        world.run_system_once(find_the_bones).unwrap();
        world.run_system_once(bend).unwrap();
        let bones = world.get::<Bones>(model).unwrap().0.unwrap();
        let there = world
            .run_system_once(move |places: Places| {
                bones.map(|bone| place_of(bone, &places).translation)
            })
            .unwrap();
        for (at, (is, wanted)) in there.iter().zip(points).enumerate() {
            assert!(is.distance(wanted) < 0.15, "{}: {is} and not {wanted}", NAMES[at]);
        }
    }

    #[test]
    fn the_dark_patch_goes_with_the_body_and_back() {
        let mut world = World::new();
        world.add_observer(leave_the_ground);
        let model = model(&mut world);
        let lying = Lying { mesh: Handle::default(), reach: 9.0, moves: true };
        let patch = world.spawn((lying, Transform::from_xyz(0.0, 0.03, 0.0), ChildOf(model))).id();
        let far = STANDS.map(|at| at + Vec3::X * 5.0);
        let tumble = Tumble::new(Body::new(far, Vec3::ZERO, Vec3::ZERO));
        world.entity_mut(model).insert(tumble);
        world.run_system_once(find_the_bones).unwrap();
        world.run_system_once(bend).unwrap();
        world.run_system_once(darken_the_ground).unwrap();
        let place = |world: &World| world.get::<Transform>(patch).unwrap().translation;
        // The model stands at 3 m.
        assert!((place(&world).x - 2.0).abs() < 0.3, "{}", place(&world));
        world.entity_mut(model).remove::<Tumble>();
        world.flush();
        assert_eq!(place(&world), Vec3::Y * 0.03);
    }

    #[test]
    fn whoever_gets_up_stays_on_the_ground() {
        for weight in [0.2, 0.5, 0.8] {
            let mut world = World::new();
            let model = model(&mut world);
            let mut body = Body::new(STANDS, Vec3::new(1.0, 1.0, 4.0), Vec3::Z * 2.0);
            for _ in 0..90 {
                body.step(&|at, thick| off_the_ground(at, thick, 0.0));
            }
            world.entity_mut(model).insert(Tumble { weight, ..Tumble::new(body) });
            world.run_system_once(find_the_bones).unwrap();
            world.run_system_once(bend).unwrap();
            let bones = world.get::<Bones>(model).unwrap().0.unwrap();
            let lowest = world
                .run_system_once(move |places: Places| {
                    let heights = bones.map(|bone| place_of(bone, &places).translation.y);
                    heights.into_iter().fold(f32::MAX, f32::min)
                })
                .unwrap();
            assert!((-0.05..0.2).contains(&lowest), "{lowest} m above the ground at {weight}");
        }
    }

    #[test]
    fn whoever_hangs_over_an_edge_slips_off_it_and_whoever_lies_on_it_stays() {
        let (chest, up) = (Vec3::new(0.0, 1.5, -0.3), Vec3::Y * 0.1);
        let slips = slips_off(up, chest, Vec3::new(0.0, 1.0, 0.0));
        assert!(slips.z > 0.0 && slips.y == 0.0, "{slips}");
        assert_eq!(slips_off(up, chest, Vec3::new(0.0, 1.5, 0.0)), up);
    }

    #[test]
    fn a_body_without_weight_leaves_the_clip_alone() {
        let mut world = World::new();
        let model = model(&mut world);
        let tumble = Tumble { weight: 0.0, ..Tumble::new(Body::new(STANDS, Vec3::Z, Vec3::Z)) };
        world.entity_mut(model).insert(tumble);
        world.run_system_once(find_the_bones).unwrap();
        let hips = world.get::<Bones>(model).unwrap().0.unwrap()[HIPS];
        let before = *world.get::<Transform>(hips).unwrap();
        world.run_system_once(bend).unwrap();
        assert_eq!(*world.get::<Transform>(hips).unwrap(), before);
    }
}
