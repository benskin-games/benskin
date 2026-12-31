//! What the player sees of the things that they fitted to the bike: an umbrella that opens in the
//! rain and only then, and the luxurious finish.
//!
//! Each one is a model that holds only what changes. The game loads it once the bike has it, so
//! nothing costs memory before that. Without its model, the thing still does its work.

use benskin_sim::{
    bike_kind::BikeKind,
    parts::Part,
    shop::{Item, Kit},
};
use bevy::{
    camera::visibility::VisibilitySystems, prelude::*, world_serialization::WorldInstanceReady,
};

use crate::{
    bike::{Bike, Fitted},
    bike_motion::MovingPart,
    bike_view::{BikeFile, BikeModel, HasParts},
    mirror::Eye,
    parts::Damage,
    parts_view::Smashed,
    weather::Day,
};

/// How strongly the lamps of the finish shine.
const SHINE: f32 = 1.6;

/// The things that show on the bike, with their model and its place on the model of the bike:
/// `docs/reference/recipes.md` of `benskin-assets` says so. A padlock stays in the pocket.
const MODELS: [(Item, &str, Vec3); 2] = [
    (Item::Umbrella, "models/bike-umbrella.glb", Vec3::new(0.065, 0.98, 0.0)),
    (Item::Finish, "models/bike-luxury.glb", Vec3::new(0.071, 0.28, 0.0)),
];

/// The pole of the umbrella, from its foot to its tip, on its model, in metres.
const POLE: (Vec3, Vec3) = (Vec3::new(-0.394, 0.0, 0.0), Vec3::new(-0.394, 1.15, 0.0));
/// Closer than this to the eye, the pole would cover the road, in metres. The driver has it half a metre
/// before him. With two eyes he would see past it, and the picture has only one.
const IN_THE_WAY: f32 = 0.75;

/// The model of something that the bike has.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extra(pub Item);

/// The cloth of the umbrella, open or closed.
#[derive(Component)]
struct Cloth {
    open: bool,
}

/// The pole of the umbrella.
#[derive(Component)]
struct Pole;

/// The red seat of the finish, with its backrest.
#[derive(Component)]
pub(crate) struct RedSeat;

/// The black seat of a bike that has the red one.
#[derive(Component)]
struct BlackSeat;

/// Shows what is fitted to the bike.
pub struct KitViewPlugin;

impl Plugin for KitViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fit, show_the_umbrella)).add_systems(
            PostUpdate,
            // A break and a repair of the seat change what shows, in `Update`.
            show_one_seat.before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn fit(
    mut commands: Commands,
    assets: Res<AssetServer>,
    bikes: Query<Ref<Fitted>, With<Bike>>,
    // The parts of the bike are there once its model is.
    models: Query<(Entity, Ref<HasParts>), With<BikeModel>>,
    extras: Query<(Entity, &Extra)>,
) {
    let (Ok(fitted), Ok((model, parts))) = (bikes.single(), models.single()) else { return };
    if !fitted.is_changed() && !parts.is_added() {
        return;
    }
    // These things have the shape of a bike. A tricycle has its roof, and its own bench.
    if fitted.0.rides().has_a_roof() {
        return;
    }
    // The red seat would go through the front wall of a box, where the client has a bench.
    let fits = |item| !(item == Item::Finish && fitted.0.rides().has_a_box());
    for (item, file, place) in MODELS {
        let shown = extras.iter().any(|(_, extra)| extra.0 == item);
        if fitted.0.has(item) && fits(item) && !shown {
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(file));
            commands
                .spawn((
                    Extra(item),
                    Name::new(file),
                    ChildOf(model),
                    WorldAssetRoot(scene),
                    Transform::from_translation(place),
                ))
                .observe(put_in_place);
        }
    }
}

/// Where a part of the bike is at rest, seen from the model of the bike.
fn at_rest(part: Entity, model: Entity, places: &Query<Placed>) -> Transform {
    let mut place = Transform::IDENTITY;
    let mut at = part;
    while at != model {
        let Ok((_, now, moving, holder)) = places.get(at) else { break };
        place = moving.map_or(*now, MovingPart::rest) * place;
        let Some(holder) = holder else { break };
        at = holder.parent();
    }
    place
}

type Placed = (
    Option<&'static Name>,
    &'static Transform,
    Option<&'static MovingPart>,
    Option<&'static ChildOf>,
);

/// Joins the parts of a new model to the parts of the bike.
fn put_in_place(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    (extras, files): (Query<(&Extra, &ChildOf)>, Query<&BikeFile>),
    children: Query<&Children>,
    places: Query<Placed>,
    paints: Query<&MeshMaterial3d<StandardMaterial>, Without<Smashed>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let thing = ready.entity;
    let Ok((Extra(item), model)) = extras.get(thing) else { return };
    let model = model.parent();
    let named = |root: Entity, name: &str| {
        children.iter_descendants(root).find(|&part| {
            places.get(part).is_ok_and(|(found, ..)| found.is_some_and(|it| it.as_str() == name))
        })
    };
    let meshes = |part: Entity| children.iter_descendants(part).filter(|&it| paints.contains(it));

    if *item == Item::Umbrella {
        for (name, open) in [("umbrella_open", true), ("umbrella_closed", false)] {
            if let Some(cloth) = named(thing, name) {
                commands.entity(cloth).insert((Cloth { open }, Visibility::Hidden));
            }
        }
        if let Some(pole) = named(thing, "frame") {
            commands.entity(pole).insert(Pole);
        }
        return;
    }

    for mesh in named(model, "seat").into_iter().flat_map(meshes) {
        commands.entity(mesh).insert(BlackSeat);
    }
    for mesh in named(thing, "frame").into_iter().flat_map(meshes) {
        commands.entity(mesh).insert(RedSeat);
    }
    // The model looks towards `-x`, and the rear wheel of a long bike is further back.
    let longer = files.get(model).map_or(0.0, |file| file.kind.longer());
    for (cap, wheel, back) in
        [("cap_front", "wheel_front", 0.0), ("cap_rear", "wheel_rear", longer)]
    {
        let (Some(cap), Some(wheel)) = (named(thing, cap), named(model, wheel)) else { continue };
        let on_the_wheel = GlobalTransform::from(
            Transform::from_xyz(back, 0.0, 0.0) * at_rest(cap, model, &places),
        )
        .reparented_to(&GlobalTransform::from(at_rest(wheel, model, &places)));
        commands.entity(cap).insert((ChildOf(wheel), on_the_wheel));
    }
    let lit: Vec<_> = ["lamps", "light_row"]
        .into_iter()
        .filter_map(|name| named(thing, name))
        .flat_map(meshes)
        .collect();
    let paint = lit.first().and_then(|&lamp| materials.get(&paints.get(lamp).ok()?.0)).cloned();
    if let Some(paint) = paint {
        let shining = materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(SHINE, SHINE, SHINE),
            emissive_texture: paint.base_color_texture.clone(),
            ..paint
        });
        for lamp in lit {
            commands.entity(lamp).insert(MeshMaterial3d(shining.clone()));
        }
    }
}

/// The red seat takes the place of the black one, and the torn seat the place of both.
fn show_one_seat(
    bikes: Query<(&Damage, &Fitted), With<Bike>>,
    mut red: Query<&mut Visibility, With<RedSeat>>,
    mut black: Query<&mut Visibility, (With<BlackSeat>, Without<RedSeat>)>,
) {
    let Ok((damage, fitted)) = bikes.single() else { return };
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    // The red seat is for one client, and the long one stays black.
    let is_long = fitted.0.rides() == BikeKind::Giant;
    let is_torn = damage.0.has(Part::Seat);
    red.iter_mut().for_each(|mut seat| _ = seat.set_if_neq(seen(!is_torn && !is_long)));
    black.iter_mut().for_each(|mut seat| _ = seat.set_if_neq(seen(is_long)));
}

/// Opens the umbrella in the rain. Before the eyes of the driver, only the open cloth over his head shows.
fn show_the_umbrella(
    day: Res<Day>,
    bikes: Query<&Fitted, With<Bike>>,
    eye: Query<&GlobalTransform, Eye>,
    mut poles: Query<(&GlobalTransform, &mut Visibility), With<Pole>>,
    mut cloths: Query<(&Cloth, &mut Visibility), Without<Pole>>,
) {
    let Ok((pole, mut visibility)) = poles.single_mut() else { return };
    let seen = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    // Both places are those of the last picture, or a fast bike would leave the eye behind.
    let is_clear = eye.single().map_or(true, |eye| is_clear(eye.translation(), pole));
    visibility.set_if_neq(seen(is_clear));

    let kit = bikes.single().map_or_else(|_| Kit::default(), |fitted| fitted.0);
    let is_open = kit.opens_the_umbrella(day.weather());
    for (cloth, mut visibility) in &mut cloths {
        // The closed cloth is around the pole.
        visibility.set_if_neq(seen(cloth.open == is_open && (is_open || is_clear)));
    }
}

/// Whether the pole is far enough from the eye.
fn is_clear(eye: Vec3, pole: &GlobalTransform) -> bool {
    let (foot, tip) = (pole.transform_point(POLE.0), pole.transform_point(POLE.1));
    let along = (eye - foot).dot(tip - foot) / foot.distance_squared(tip);
    eye.distance(foot.lerp(tip, along.clamp(0.0, 1.0))) > IN_THE_WAY
}
