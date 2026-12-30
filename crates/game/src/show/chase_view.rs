//! How the animals who chase look: their model, plain boxes until it is loaded, and the scrap of
//! trousers that they take home.

use avian3d::prelude::TransformInterpolation;
use benskin_sim::{chase::Beast, crossing::Who};
use bevy::{
    asset::RenderAssetUsages, mesh::PrimitiveTopology, platform::collections::HashMap, prelude::*,
};

use crate::{
    chase::Chaser,
    crossing_view::{self, Block, EARTH, KHAKI, blocks, built},
    small::Small,
    view::{CHARCOAL, CREAM, painted},
    walking::{DrawnNear, Going, Model, StandIn, Variant},
};

/// On the lowest tier, the model of an animal is only drawn nearer than this, in metres.
const NEAR_ON_LOW: f32 = 18.0;
/// The scrap of trousers hangs from the mouth. Its corners from one side to the other, in metres:
/// where the teeth hold it, where it is widest, and the torn end.
const HELD: [[f32; 3]; 5] = [
    [-0.03, 0.0, 0.0],
    [-0.015, 0.01, 0.01],
    [0.0, 0.0, -0.01],
    [0.015, 0.01, 0.01],
    [0.03, 0.0, 0.0],
];
const WIDEST: [[f32; 3]; 5] = [
    [-0.08, -0.07, 0.01],
    [-0.04, -0.06, -0.02],
    [0.0, -0.08, 0.02],
    [0.04, -0.06, -0.02],
    [0.08, -0.07, 0.0],
];
const TORN: [[f32; 3]; 5] = [
    [-0.09, -0.19, 0.02],
    [-0.045, -0.12, -0.01],
    [0.0, -0.2, 0.03],
    [0.04, -0.13, -0.02],
    [0.085, -0.17, 0.01],
];
/// Denim, from `style/palette.toml` in the `benskin-assets` repository.
const DENIM: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);

/// Shows the animals who chase.
pub struct ChaseViewPlugin;

impl Plugin for ChaseViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<crossing_view::Looks>()
            .add_systems(Update, (dress, carry).chain());
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Chaser, TransformInterpolation>();
    }
}

/// The shapes made so far.
#[derive(Resource, Default)]
pub(crate) struct Looks {
    boxes: HashMap<Beast, Handle<Mesh>>,
    scrap: Option<Handle<Mesh>>,
}

impl Looks {
    /// The plain shape of an animal, and its paint. All that share a shape are drawn together.
    pub(crate) fn plain(
        &mut self,
        beast: Beast,
        crossers: &mut crossing_view::Looks,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> (Mesh3d, MeshMaterial3d<StandardMaterial>) {
        if beast == Beast::Hen {
            return crossers.plain((Who::Hen, 0), meshes, materials);
        }
        let shape = self.boxes.entry(beast).or_insert_with(|| meshes.add(figure(beast)));
        (Mesh3d(shape.clone()), crossers.paint(materials))
    }
}

/// The scrap of trousers in the mouth of its parent.
#[derive(Component)]
pub struct Scrap;

/// So many animals get their look in one frame: a large town has hundreds, and nobody sees them yet.
const AT_ONCE: usize = 12;

/// Numbers that tell the animals apart. A large town has more animals than there are numbers.
fn numbers() -> impl Iterator<Item = u8> {
    (0..=u8::MAX).cycle()
}

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut crossers: ResMut<crossing_view::Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    chasers: Query<(Entity, &Chaser), Without<Going>>,
    mut dressed: Local<usize>,
) {
    let new = numbers().skip(*dressed % 256).zip(chasers.iter().take(AT_ONCE));
    for (number, (body, chaser)) in new {
        *dressed += 1;
        let beast = chaser.beast();
        let ground = -beast.size()[1] / 2.0;
        let (shape, paint) = looks.plain(beast, &mut crossers, &mut meshes, &mut materials);
        let scrap = looks.scrap.get_or_insert_with(|| meshes.add(torn_cloth()));
        let model = match beast {
            Beast::Dog => Model::Dog,
            Beast::Goat => Model::Goat,
            Beast::Hen => Model::Hen,
        };
        let on_the_ground = Transform::from_xyz(0.0, ground, 0.0).with_rotation(model.ahead());
        let plain = commands.spawn((StandIn, shape, paint.clone(), ChildOf(body))).id();
        commands.entity(body).insert((Going::default(), DrawnNear(NEAR_ON_LOW))).with_child((
            model,
            Variant { number, ..default() },
            on_the_ground,
        ));
        let small = if beast == Beast::Hen { Small::HEN } else { Small::animal(beast.size()[1]) };
        commands.entity(plain).insert(small);
        if let Some(mouth) = mouth(beast) {
            let held = Transform::from_translation(mouth + Vec3::Y * ground);
            commands.entity(body).with_child((
                Scrap,
                Mesh3d(scrap.clone()),
                paint,
                held,
                Visibility::Hidden,
            ));
        }
    }
}

/// Where an animal holds what it bites off, above the ground and before its middle.
fn mouth(beast: Beast) -> Option<Vec3> {
    match beast {
        Beast::Dog => Some(Vec3::new(0.0, 0.45, -0.49)),
        Beast::Goat => Some(Vec3::new(0.0, 0.45, -0.42)),
        Beast::Hen => None,
    }
}

fn carry(chasers: Query<&Chaser>, mut scraps: Query<(&ChildOf, &mut Visibility), With<Scrap>>) {
    for (animal, mut look) in &mut scraps {
        let has_it = chasers.get(animal.parent()).is_ok_and(Chaser::has_cloth);
        look.set_if_neq(if has_it { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// A piece of denim that both sides show.
fn torn_cloth() -> Mesh {
    let mut corners = Vec::new();
    for (above, below) in [(HELD, WIDEST), (WIDEST, TORN)] {
        for (over, under) in above.windows(2).zip(below.windows(2)) {
            for [a, b, c] in [[over[0], under[0], under[1]], [over[0], under[1], over[1]]] {
                corners.extend([a, b, c, a, c, b]);
            }
        }
    }
    let cloth = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_computed_flat_normals();
    painted(cloth, DENIM)
}

/// The plain shape of an animal that looks towards `-z`.
fn figure(beast: Beast) -> Mesh {
    let blocks = match beast {
        Beast::Dog => on_four_legs(beast.size(), EARTH, 0.14),
        Beast::Goat => on_four_legs(beast.size(), CREAM, 0.2),
        Beast::Hen => blocks(Who::Hen, 0),
    };
    built(blocks, beast.size()[1])
}

/// Four legs, a body, a head and a muzzle, for an animal of this length, height and width.
fn on_four_legs([length, height, width]: [f32; 3], coat: Color, belly: f32) -> Vec<Block> {
    let legs = height * 0.5;
    let leg = |x: f32, z: f32| {
        ([0.06, legs, 0.07], coat, [x * width * 0.35, legs / 2.0, z * length * 0.26])
    };
    vec![
        ([width, belly + 0.06, length * 0.62], coat, [0.0, legs + belly / 2.0, 0.04]),
        ([0.14, 0.17, 0.2], coat, [0.0, height * 0.88, -length * 0.36]),
        ([0.08, 0.08, 0.12], KHAKI, [0.0, height * 0.82, -length * 0.44]),
        ([0.05, 0.16, 0.05], CHARCOAL, [0.0, legs + belly, length * 0.38]),
        leg(-1.0, -1.0),
        leg(1.0, -1.0),
        leg(-1.0, 1.0),
        leg(1.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_can_have_more_animals_than_numbers() {
        assert_eq!(numbers().nth(300), Some(44));
    }

    #[test]
    fn each_plain_shape_stands_on_the_ground_and_is_as_large_as_its_animal() {
        for beast in Beast::ALL {
            let mesh = figure(beast);
            let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|it| it.as_float3());
            let points = points.unwrap_or_default();
            let lowest = points.iter().map(|point| point[1]).fold(f32::MAX, f32::min);
            assert!((lowest + beast.size()[1] / 2.0).abs() < 0.03, "{beast:?}: {lowest}");
            let front = points.iter().map(|point| point[2]).fold(f32::MAX, f32::min);
            assert!((front + beast.size()[0] / 2.0).abs() < 0.1, "{beast:?}: {front}");
        }
    }
}
