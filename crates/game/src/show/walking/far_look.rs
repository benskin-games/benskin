//! How animals and people look where their models are not drawn: the same body in the same coat, in one
//! still mesh with few triangles. Until it is made, the plain boxes of `crossing_view` stand there.
//!
//! One of each model stands once, unseen, on nothing: the pose comes from there.

use benskin_sim::quality::Platform;
use bevy::{
    ecs::system::SystemParam,
    gltf::{Gltf, GltfMaterial},
    platform::collections::HashMap,
    prelude::*,
};

use super::{DrawnNear, Going, Keeps, Model, Poses, StandIn, Standing, Variant};
use crate::{quality::QualityChoice, rider_models::Shapes, soup::Soup};

/// At most this many triangles. A phone has few to spare, and boxes had as many there.
const MOST_ON_A_PHONE: usize = 160;
const MOST_ON_A_COMPUTER: usize = 450;
/// The finest detail of a copy, in metres, and how much coarser each next try is.
const STEP: f32 = 0.03;
const COARSER: f32 = 1.15;

pub(super) struct FarLookPlugin;

impl Plugin for FarLookPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FarLooks>()
            .add_systems(Last, (take_a_pose, look_alike, let_them_go).chain().run_if(can_read));
    }
}

/// Whoever stands for their picture, below one hidden body.
#[derive(Component)]
struct Poser;

/// This stand-in has its look, or keeps its boxes.
#[derive(Component)]
struct Settled;

/// Who stands how, in the space of their model.
enum Pose {
    /// Someone stands for it.
    Awaited,
    /// The mesh of the model, and its file.
    Taken(Box<Mesh>, Handle<Gltf>),
}

/// A zebu at a puddle stands 5 cm lower in its body than one on the road. From this far, both share a
/// shape, and so a draw call.
const SHARES: f32 = 0.06;

/// The place of a model in its body, and its shape. `None` when nobody can make it.
type Look = (Transform, Option<Handle<Mesh>>);

/// Every pose, coat and look so far.
#[derive(Resource, Default)]
struct FarLooks {
    poses: HashMap<Model, Pose>,
    coats: HashMap<(Model, usize), Handle<Image>>,
    looks: HashMap<(Model, usize), Vec<Look>>,
}

/// Whether the boxes of this model give way. On a phone each more shape is one more draw call, and
/// people are thin from there.
fn gives_way(model: Model, platform: Platform) -> bool {
    match model {
        Model::Zebu | Model::Goat | Model::Dog | Model::Pig => true,
        Model::Hen | Model::Pedestrian(_) | Model::Neighbour(_) => platform.is_computer(),
        _ => false,
    }
}

type New = (With<StandIn>, Without<Settled>);
type ItsModel = (
    &'static Model,
    &'static Transform,
    Option<&'static Variant>,
    Option<&'static Standing>,
    Has<Keeps>,
);

/// Boxes that wait for their look, and who stands in whose place.
#[derive(SystemParam)]
struct Bodies<'w, 's> {
    boxes: Query<'w, 's, (Entity, &'static ChildOf), New>,
    all_boxes: Query<'w, 's, (), With<StandIn>>,
    parts: Query<'w, 's, &'static Children>,
    models: Query<'w, 's, ItsModel, Without<StandIn>>,
}

impl Bodies<'_, '_> {
    /// The model that the boxes of this body stand in for, its coat and its place. `None` for boxes that stay.
    fn model_of(&self, parts: &Children) -> Option<(Model, usize, Transform)> {
        let mut mine = parts.iter().filter_map(|it| self.models.get(it).ok());
        let (&model, place, variant, standing, keeps) = mine.next()?;
        let sits = standing.is_some_and(|it| Some(it.0) != model.standing());
        let boxes = parts.iter().filter(|&it| self.all_boxes.contains(it)).count();
        if keeps || sits || boxes > 1 || mine.next().is_some() {
            return None;
        }
        let coat = usize::from(variant.map_or(0, |it| it.coat)) % (model.coats().len() + 1);
        // The body turns some models later. Its boxes look ahead.
        Some((model, coat, place.with_rotation(model.ahead())))
    }

    fn has_a_model(&self, parts: &Children) -> bool {
        parts.iter().any(|it| self.models.contains(it))
    }
}

/// Notes the pose of whoever has one now, one in each frame, and lets them go.
fn take_a_pose(
    mut commands: Commands,
    mut far: ResMut<FarLooks>,
    posers: Query<(Entity, &Model), With<Poser>>,
    poses: Poses,
) {
    let still = posers.iter().find_map(|(it, model)| Some((it, *model, poses.still(it)?)));
    if let Some((poser, model, (mesh, file))) = still {
        far.poses.insert(model, Pose::Taken(Box::new(mesh), file));
        commands.entity(poser).insert(Leaves).remove::<Poser>();
    }
}

/// Gives the boxes of each animal the look of their model.
fn look_alike(
    mut commands: Commands,
    mut far: ResMut<FarLooks>,
    choice: Option<Res<QualityChoice>>,
    (shapes, assets): (Shapes, Res<AssetServer>),
    bodies: Bodies,
) {
    let platform = choice.map_or(Platform::of_this_build(), |it| it.platform);
    let most = if platform.is_computer() { MOST_ON_A_COMPUTER } else { MOST_ON_A_PHONE };
    for (shape, body) in &bodies.boxes {
        let Ok(parts) = bodies.parts.get(body.parent()) else { continue };
        if !bodies.has_a_model(parts) {
            continue;
        }
        let model = bodies.model_of(parts).filter(|it| gives_way(it.0, platform));
        let look = match model {
            Some((model, coat, place)) => {
                if !far.poses.contains_key(&model) {
                    commands.spawn(poser(model));
                    far.poses.insert(model, Pose::Awaited);
                }
                let Some(look) = far.look((model, coat, place), most, (&shapes, &assets)) else {
                    continue;
                };
                look
            }
            None => None,
        };
        let mut shape = commands.entity(shape);
        shape.insert(Settled);
        if let Some(look) = look {
            shape.insert((Mesh3d(look), Transform::IDENTITY));
        }
    }
}

impl FarLooks {
    /// The shape of this model in this coat, made at the first ask. `None` while something for it is on its way, and
    /// `Some(None)` when nobody can make it.
    fn look(
        &mut self,
        (model, coat, place): (Model, usize, Transform),
        most: usize,
        (shapes, assets): (&Shapes, &AssetServer),
    ) -> Option<Option<Handle<Mesh>>> {
        let mut known = self.looks.get(&(model, coat)).into_iter().flatten();
        if let Some((_, known)) = known.find(|it| shares(&it.0, &place)) {
            return Some(known.clone());
        }
        let Some(Pose::Taken(mesh, file)) = self.poses.get(&model) else { return None };
        let other = coat
            .checked_sub(1)
            .and_then(|it| model.coats().get(it))
            .map(|path| &*self.coats.entry((model, coat)).or_insert_with(|| assets.load(*path)));
        if assets.recursive_dependency_load_state(file).is_loading()
            || other.is_some_and(|it| assets.load_state(it).is_loading())
        {
            return None;
        }
        let own = match other {
            Some(image) => shapes.painted_with(image, mesh),
            None => shapes.painted_as_in(file, mesh),
        };
        if own.is_none() {
            warn!("cannot read the coat of {}: boxes stand in for it", model.name());
        }
        let look = own.map(|own| {
            let mut whole = Soup::default();
            whole.add(&own, place);
            assets.add(slim(&whole, most).mesh())
        });
        self.looks.entry((model, coat)).or_default().push((place, look.clone()));
        Some(look)
    }
}

/// Whether two of the same model stand so much alike in their bodies that one shape does for both.
fn shares(one: &Transform, other: &Transform) -> bool {
    one.scale == other.scale && one.translation.distance(other.translation) < SHARES
}

/// This one has shown its pose.
#[derive(Component)]
struct Leaves;

fn poser(model: Model) -> impl Bundle {
    let keeps = Keeps { clip: model.standing().unwrap_or("walk"), at: Some(0.0) };
    let hidden = (Going::default(), DrawnNear(f32::MAX), Visibility::Hidden, Transform::default());
    (hidden, children![(Poser, model, keeps, Transform::default(), Visibility::Inherited)])
}

/// The same shape with at most this many triangles.
fn slim(shape: &Soup, most: usize) -> Soup {
    let mut step = STEP;
    let mut slim = shape.coarser(step);
    while slim.len() > most {
        step *= COARSER;
        slim = shape.coarser(step);
    }
    slim
}

/// Lets those go who have shown their pose. Until the end of a frame, others still write to them, such
/// as the streaming of textures.
fn let_them_go(mut commands: Commands, posers: Query<&ChildOf, With<Leaves>>) {
    for body in &posers {
        commands.entity(body.parent()).despawn();
    }
}

/// Whether the parts of a file can be read. Most tests load none.
fn can_read(
    materials: Option<Res<Assets<GltfMaterial>>>,
    images: Option<Res<Assets<Image>>>,
) -> bool {
    materials.is_some() && images.is_some()
}

#[cfg(test)]
mod tests {
    use benskin_sim::{crossing::Who, watering::Guest};

    use super::*;

    #[test]
    fn a_round_body_gets_few_triangles_and_keeps_its_size() {
        let ball = Soup::read(&Sphere::new(0.7).mesh().uv(64, 64), |_| [1.0; 4]).unwrap();
        for most in [MOST_ON_A_PHONE, MOST_ON_A_COMPUTER] {
            let slim = slim(&ball, most);
            assert!((most / 4..=most).contains(&slim.len()), "{} of {most}", slim.len());
            assert!(slim.middle().length() < 0.1);
        }
    }

    #[test]
    fn a_zebu_at_a_puddle_shares_its_shape_with_one_on_the_road_and_a_chick_has_its_own() {
        let on_the_ground = |height: f32| Transform::from_xyz(0.0, -height / 2.0, 0.0);
        let [guest, crosser] = [Guest::Zebu.size()[1], Who::Zebu.size()[1]].map(on_the_ground);
        assert!(shares(&guest, &crosser));
        assert!(!shares(&crosser, &crosser.with_scale(Vec3::splat(0.5))));
    }

    #[test]
    fn animals_give_way_everywhere_and_people_only_on_a_computer() {
        let person = Model::Pedestrian(crate::pedestrians::Pedestrian::Herder);
        for platform in [Platform::Phone, Platform::BuiltInChip, Platform::Computer] {
            assert!(gives_way(Model::Zebu, platform));
            assert_eq!(gives_way(person, platform), platform.is_computer());
            assert!(!gives_way(Model::Handcart, platform), "two models share its boxes");
        }
    }
}
