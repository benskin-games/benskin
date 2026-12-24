//! How those who cross the street look. Everyone has a model. Plain boxes in the approved colours
//! stand in for it until it is loaded. All boxes share one material, and two of the same look share one mesh.

use benskin_sim::crossing::Who;
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    crossing::Crosser,
    pedestrians::Pedestrian,
    view::{CHARCOAL, CREAM, RIPE_PLANTAIN, painted},
    walking::{Going, Model, Rolls, StandIn, Variant, ZEBU},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const SKIN: Color = Color::srgb_u8(0x6b, 0x32, 0x19);
const BLUE: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
const LIGHT_BLUE: Color = Color::srgb_u8(0x9e, 0xc7, 0xe0);
const GREEN: Color = Color::srgb_u8(0x3f, 0x7d, 0x3a);
pub(crate) const RED: Color = Color::srgb_u8(0xc8, 0x36, 0x2b);
pub(crate) const EARTH: Color = Color::srgb_u8(0xa8, 0x53, 0x2b);
pub(crate) const KHAKI: Color = Color::srgb_u8(0xc9, 0x8b, 0x5e);

/// Where the middle of the cart is, and where the man stands who pushes it, behind the middle of
/// both, in metres. His hands are on the bar when he stands 1.3 m behind the middle of the cart.
const CART: f32 = -0.35;
const PUSHER: f32 = CART + 1.3;
/// How large a chick is, as a share of its mother.
const CHICK: f32 = 0.4;
/// Where the tyre of the boy rolls: how far to his right and in front of him, in metres.
const TYRE: Vec2 = Vec2::new(0.20, 0.72);
/// Radius of the tyre and of the football, in metres.
const TYRE_RADIUS: f32 = 0.29;
const BALL_RADIUS: f32 = 0.107;

/// How far a step lifts the body, in metres, and how far it leans, in radians.
const GAIT: Vec2 = Vec2::new(0.06, 0.06);
/// How fast the steps follow each other, in radians per second.
const STEPS: f32 = 9.0;

/// Shows the people and the animals who cross.
pub struct CrossingViewPlugin;

impl Plugin for CrossingViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(Update, (dress, walk).chain());
    }
}

/// The shapes made so far, by who it is and which look they have.
#[derive(Resource, Default)]
pub(crate) struct Looks {
    meshes: HashMap<(Who, u8), Handle<Mesh>>,
    /// White: the colours are in the corners of each mesh.
    painted: Option<Handle<StandardMaterial>>,
}

impl Looks {
    /// The plain shape of someone, and its paint. All that share a shape are drawn together.
    pub(crate) fn plain(
        &mut self,
        (who, look): (Who, u8),
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> (Mesh3d, MeshMaterial3d<StandardMaterial>) {
        let mesh = self.meshes.entry((who, look)).or_insert_with(|| meshes.add(figure(who, look)));
        (Mesh3d(mesh.clone()), self.paint(materials))
    }

    /// White paint, for a mesh with its colours in its corners.
    pub(crate) fn paint(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
    ) -> MeshMaterial3d<StandardMaterial> {
        let paint = self.painted.get_or_insert_with(|| materials.add(Color::WHITE));
        MeshMaterial3d(paint.clone())
    }
}

/// The visible part of someone. It goes up and down with their steps.
#[derive(Component)]
struct Figure;

/// How many looks there are.
fn looks(who: Who) -> u8 {
    match who {
        Who::Adult | Who::Zebu | Who::Child => 3,
        Who::Pupil => 2,
        _ => 1,
    }
}

fn dress(
    mut commands: Commands,
    mut looks_made: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bodies: Query<(Entity, &Crosser), Added<Crosser>>,
) {
    for (body, crosser) in &bodies {
        let look = crosser.number % looks(crosser.who);
        let plain = looks_made.plain((crosser.who, look), &mut meshes, &mut materials);
        let figure = (Figure, StandIn, plain);
        commands.entity(body).insert(Going::default()).with_child(figure);
        for (model, place) in models(crosser.who, look) {
            let variant = Variant { coat: look, number: crosser.number };
            commands.entity(body).with_child((model, variant, place));
        }
        if let Some((model, rolls)) = rolling(crosser.who, look) {
            commands.entity(body).with_child((model, rolls));
        }
    }
}

/// The models of someone who looks towards -z, with their middle at half their height.
fn models(who: Who, look: u8) -> Vec<(Model, Transform)> {
    let ground = -who.size()[1] / 2.0;
    let at =
        |model: Model, z| (model, Transform::from_xyz(0.0, ground, z).with_rotation(model.ahead()));
    match who {
        Who::Zebu => {
            let (model, place) = at(Model::Zebu, 0.0);
            vec![(model, place.with_scale(Vec3::splat(ZEBU)))]
        }
        Who::Hen => vec![at(Model::Hen, 0.0)],
        Who::Chick => {
            let (model, place) = at(Model::Hen, 0.0);
            vec![(model, place.with_scale(Vec3::splat(CHICK)))]
        }
        Who::Handcart => vec![at(Model::Handcart, CART), at(Model::Pusher, PUSHER)],
        Who::Adult | Who::LeadingPupil | Who::Pupil | Who::Child | Who::Herder => {
            pedestrian(who, look).map(|it| at(Model::Pedestrian(it), 0.0)).into_iter().collect()
        }
        Who::Ball => Vec::new(),
    }
}

/// Who this person is.
fn pedestrian(who: Who, look: u8) -> Option<Pedestrian> {
    Some(match (who, look) {
        (Who::Adult, 0) => Pedestrian::Mother,
        (Who::Adult, 1) => Pedestrian::StreetSeller,
        (Who::Adult, _) => Pedestrian::OldWoman,
        (Who::LeadingPupil, _) => Pedestrian::Schoolgirl,
        (Who::Pupil, 0) => Pedestrian::Schoolboy,
        (Who::Pupil, _) => Pedestrian::PrimaryPupil,
        (Who::Child, 0) => Pedestrian::FootballBoy,
        (Who::Child, 1) => Pedestrian::TyreBoy,
        (Who::Child, _) => Pedestrian::DressGirl,
        (Who::Herder, _) => Pedestrian::Herder,
        _ => return None,
    })
}

/// What rolls: the football, and the tyre in front of its boy.
fn rolling(who: Who, look: u8) -> Option<(Model, Rolls)> {
    let ground = -who.size()[1] / 2.0;
    let rolls = |x, z, radius| Rolls { middle: Vec3::new(x, ground + radius, z), radius };
    if who == Who::Ball {
        return Some((Model::Football, rolls(0.0, 0.0, BALL_RADIUS)));
    }
    let is_his = pedestrian(who, look) == Some(Pedestrian::TyreBoy);
    is_his.then(|| (Model::Tyre, rolls(TYRE.x, -TYRE.y, TYRE_RADIUS)))
}

/// Makes those who walk bob and lean from one foot to the other.
fn walk(
    time: Res<Time>,
    crossers: Query<&Crosser>,
    mut figures: Query<(&ChildOf, &mut Transform), With<Figure>>,
) {
    for (body, mut figure) in &mut figures {
        let Ok(crosser) = crossers.get(body.parent()) else { continue };
        figure.set_if_neq(if crosser.moves {
            let phase = time.elapsed_secs() * STEPS + f32::from(crosser.number);
            gait(crosser.who, phase)
        } else {
            Transform::IDENTITY
        });
    }
}

fn gait(who: Who, phase: f32) -> Transform {
    if who == Who::Ball {
        return Transform::from_rotation(Quat::from_rotation_x(-2.0 * phase));
    }
    // A big animal and a cart hardly bob.
    let share = if who.is_solid() { 0.3 } else { 1.0 };
    Transform::from_xyz(0.0, GAIT.x * share * phase.sin().abs(), 0.0)
        .with_rotation(Quat::from_rotation_z(GAIT.y * share * phase.sin()))
}

/// A box of this size and colour, with its middle at `at`.
pub(crate) type Block = ([f32; 3], Color, [f32; 3]);

/// The shape of someone who looks towards -z, with their middle at half their height.
fn figure(who: Who, look: u8) -> Mesh {
    built(blocks(who, look), who.size()[1])
}

/// One mesh of these boxes, for someone this tall.
pub(crate) fn built(blocks: Vec<Block>, height: f32) -> Mesh {
    let mut figure = Mesh::from(Cuboid::from_size(Vec3::ZERO));
    for (at, (size, color, middle)) in blocks.into_iter().enumerate() {
        let from_the_ground = Vec3::from(middle) - Vec3::Y * height / 2.0;
        let block =
            painted(Cuboid::from_size(size.into()).into(), color).translated_by(from_the_ground);
        if at == 0 {
            figure = block;
        } else {
            // All parts have the same attributes, so merging them cannot fail.
            let _ = figure.merge(&block);
        }
    }
    figure
}

/// Two legs apart, a body and a head, for someone this tall.
fn person(height: f32, top: Color, bottom: Color) -> Vec<Block> {
    let head = 0.24;
    let hips = height * 0.47;
    let chest = height - head - hips;
    let leg = |x, z| ([0.14, hips, 0.16], bottom, [x, hips / 2.0, z]);
    vec![
        leg(-0.1, -0.1),
        leg(0.1, 0.1),
        ([0.4, chest, 0.24], top, [0.0, hips + chest / 2.0, 0.0]),
        ([0.2, head, 0.22], SKIN, [0.0, height - head / 2.0, 0.0]),
    ]
}

/// Someone in a long dress or a wrapper: no legs to see.
fn in_a_wrapper(height: f32, top: Color, wrapper: Color) -> Vec<Block> {
    let mut blocks = person(height, top, SKIN);
    blocks.push(([0.42, height * 0.4, 0.34], wrapper, [0.0, height * 0.32, 0.0]));
    blocks
}

/// The bag of a pupil.
fn bag(height: f32) -> Block {
    ([0.28, 0.34, 0.16], CHARCOAL, [0.0, height * 0.68, 0.2])
}

pub(crate) fn blocks(who: Who, look: u8) -> Vec<Block> {
    let [length, height, width] = who.size();
    match (who, look) {
        // A mother in a wrapper, with her baby on her back.
        (Who::Adult, 0) => {
            let mut blocks = in_a_wrapper(height, CREAM, BLUE);
            blocks.push(([0.28, 0.4, 0.22], RED, [0.0, height * 0.68, 0.22]));
            blocks.push(([0.16, 0.16, 0.16], SKIN, [0.0, height * 0.84, 0.22]));
            blocks
        }
        // A seller with a tray on one shoulder.
        (Who::Adult, 1) => {
            let mut blocks = person(height, RIPE_PLANTAIN, CHARCOAL);
            blocks.push(([0.12, 0.5, 0.12], SKIN, [0.26, height * 0.78, 0.0]));
            blocks.push(([0.5, 0.12, 0.4], KHAKI, [0.32, height * 0.97, 0.0]));
            blocks
        }
        // An old woman under her umbrella.
        (Who::Adult, _) => {
            let mut blocks = in_a_wrapper(height, GREEN, GREEN);
            blocks.push(([0.04, 1.0, 0.04], CHARCOAL, [0.28, 1.5, -0.1]));
            blocks.push(([1.0, 0.08, 1.0], CHARCOAL, [0.2, 2.0, -0.05]));
            blocks.push(([0.5, 0.14, 0.5], CHARCOAL, [0.2, 2.1, -0.05]));
            blocks
        }
        (Who::LeadingPupil, _) => {
            let mut blocks = in_a_wrapper(height, LIGHT_BLUE, LIGHT_BLUE);
            blocks.push(bag(height));
            blocks.push(([0.1, 0.6, 0.1], SKIN, [0.24, height, 0.0]));
            blocks
        }
        (Who::Pupil, look) => {
            let cloth = if look == 0 { KHAKI } else { BLUE };
            let mut blocks = person(height, cloth, cloth);
            blocks.push(bag(height));
            blocks
        }
        (Who::Child, look) => {
            let (top, bottom) = match look {
                0 => (RED, BLUE),
                1 => (GREEN, CHARCOAL),
                _ => (RIPE_PLANTAIN, RIPE_PLANTAIN),
            };
            person(height, top, bottom)
        }
        (Who::Ball, _) => vec![
            ([length, height, width], CREAM, [0.0, height / 2.0, 0.0]),
            ([length * 0.5, height * 1.04, width * 0.5], CHARCOAL, [0.0, height / 2.0, 0.0]),
            ([length * 1.04, height * 0.5, width * 0.5], CHARCOAL, [0.0, height / 2.0, 0.0]),
        ],
        (Who::Zebu, look) => zebu([CREAM, EARTH, CHARCOAL][usize::from(look)]),
        // In a long blue robe, with a stick.
        (Who::Herder, _) => {
            let mut blocks = in_a_wrapper(height, BLUE, BLUE);
            blocks.push(([0.26, 0.1, 0.26], CREAM, [0.0, height, 0.0]));
            blocks.push(([0.05, 1.5, 0.05], EARTH, [0.32, 1.2, -0.1]));
            blocks
        }
        (Who::Hen, _) => vec![
            ([0.22, 0.2, 0.3], EARTH, [0.0, 0.2, 0.03]),
            ([0.1, 0.2, 0.1], EARTH, [0.0, 0.34, -0.13]),
            ([0.05, 0.08, 0.1], RED, [0.0, 0.46, -0.13]),
            ([0.12, 0.16, 0.1], CHARCOAL, [0.0, 0.32, 0.2]),
            ([0.1, 0.1, 0.05], RIPE_PLANTAIN, [0.0, 0.05, 0.0]),
        ],
        (Who::Chick, _) => vec![
            ([0.1, 0.1, 0.13], RIPE_PLANTAIN, [0.0, 0.07, 0.0]),
            ([0.07, 0.07, 0.07], RIPE_PLANTAIN, [0.0, 0.14, -0.06]),
        ],
        // The cart goes first, with its sacks, and the one who pushes it walks behind.
        (Who::Handcart, _) => {
            let mut blocks: Vec<_> = person(1.7, RED, CHARCOAL)
                .into_iter()
                .map(|(size, color, [x, y, z])| (size, color, [x, y, z + 1.1]))
                .collect();
            let half = width / 2.0;
            blocks.extend([
                ([width * 0.8, 0.35, 1.6], EARTH, [0.0, 0.65, -0.5]),
                ([width * 0.7, 0.3, 1.1], CREAM, [0.0, 0.95, -0.5]),
                ([width * 0.4, 0.25, 0.6], KHAKI, [0.0, 1.2, -0.5]),
                ([0.08, 0.7, 0.7], CHARCOAL, [half - 0.04, 0.35, -0.5]),
                ([0.08, 0.7, 0.7], CHARCOAL, [0.04 - half, 0.35, -0.5]),
                ([0.05, 0.05, 0.7], EARTH, [0.25, 0.85, 0.6]),
                ([0.05, 0.05, 0.7], EARTH, [-0.25, 0.85, 0.6]),
            ]);
            blocks
        }
    }
}

/// A humped back, a low neck and long horns.
fn zebu(coat: Color) -> Vec<Block> {
    let leg = |x, z| ([0.16, 0.8, 0.18], coat, [x, 0.4, z]);
    let horn = |side: f32| {
        [
            ([0.34, 0.08, 0.08], KHAKI, [side * 0.29, 1.63, -1.09]),
            ([0.08, 0.46, 0.08], KHAKI, [side * 0.46, 1.84, -1.09]),
        ]
    };
    let mut blocks = vec![
        ([0.69, 0.69, 1.61], coat, [0.0, 1.15, 0.11]),
        ([0.34, 0.29, 0.4], coat, [0.0, 1.61, -0.4]),
        ([0.3, 0.37, 0.52], coat, [0.0, 1.44, -0.92]),
        ([0.23, 0.21, 0.14], SKIN, [0.0, 1.32, -1.17]),
        ([0.06, 0.69, 0.06], SKIN, [0.0, 1.03, 0.95]),
        leg(-0.23, -0.52),
        leg(0.23, -0.52),
        leg(-0.23, 0.75),
        leg(0.23, 0.75),
    ];
    blocks.extend(horn(1.0));
    blocks.extend(horn(-1.0));
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERYONE: [Who; 10] = [
        Who::Adult,
        Who::LeadingPupil,
        Who::Pupil,
        Who::Child,
        Who::Ball,
        Who::Zebu,
        Who::Herder,
        Who::Hen,
        Who::Chick,
        Who::Handcart,
    ];

    #[test]
    fn everyone_stands_on_the_ground() {
        for who in EVERYONE {
            for look in 0..looks(who) {
                let bottoms =
                    blocks(who, look).into_iter().map(|(size, _, at)| at[1] - size[1] / 2.0);
                let lowest = bottoms.fold(f32::MAX, f32::min);
                assert!(lowest.abs() < 0.03, "{who:?} {look} stands {lowest} m off the ground");
            }
        }
    }

    /// A bike that touches a zebu or a cart must touch what the player sees.
    #[test]
    fn what_a_bike_hits_is_what_the_player_sees() {
        for who in [Who::Zebu, Who::Handcart] {
            let [length, ..] = who.size();
            let ends = |side: f32| {
                blocks(who, 0)
                    .into_iter()
                    .map(|(size, _, at)| side * at[2] + size[2] / 2.0)
                    .fold(0.0, f32::max)
            };
            for side in [-1.0, 1.0] {
                assert!((ends(side) - length / 2.0).abs() < 0.2, "{who:?}: {}", ends(side));
            }
        }
    }

    #[test]
    fn a_figure_stays_light_for_a_cheap_phone() {
        for who in EVERYONE {
            let triangles = blocks(who, 0).len() * 12;
            assert!(triangles <= 160, "{who:?} has {triangles} triangles");
        }
    }
}
