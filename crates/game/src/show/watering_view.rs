//! How the animals at the puddles look and move.

use avian3d::prelude::TransformInterpolation;
use benskin_sim::{
    chase::Beast,
    watering::{Guest, Phase},
};
use bevy::prelude::*;

use crate::{
    chase_view::Looks,
    crossing_view,
    small::Small,
    walking::{DRINK, DrawnNear, Going, Model, StandIn, Standing, Variant, WALLOW, ZEBU},
    watering::Drinker,
};

/// On the lowest tier, the model of an animal is only drawn nearer than this, in metres.
const NEAR_ON_LOW: f32 = 18.0;

/// Shows the animals at the puddles.
pub struct WateringViewPlugin;

impl Plugin for WateringViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<crossing_view::Looks>()
            .add_systems(Update, (dress, act).chain());
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Drinker, TransformInterpolation>();
    }
}

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut crossers: ResMut<crossing_view::Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    drinkers: Query<(Entity, &Drinker), Added<Drinker>>,
) {
    for (number, (body, drinker)) in (0..).zip(&drinkers) {
        let guest = drinker.guest();
        let (beast, size) = plain(guest);
        let looks = looks.plain(beast, &mut crossers, &mut meshes, &mut materials);
        let (model, scale) = match guest {
            Guest::Pig => (Model::Pig, 1.0),
            Guest::Goat => (Model::Goat, 1.0),
            Guest::Dog => (Model::Dog, 1.0),
            Guest::Zebu => (Model::Zebu, ZEBU),
        };
        let on_the_ground = Transform::from_xyz(0.0, -guest.size()[1] / 2.0, 0.0)
            .with_rotation(model.ahead())
            .with_scale(Vec3::splat(scale));
        let small = Small::animal(guest.size()[1]);
        commands
            .entity(body)
            .insert((Going::default(), DrawnNear(NEAR_ON_LOW)))
            .with_child((StandIn, looks, Transform::from_scale(size), small))
            .with_child((model, Variant { number, coat: number }, Standing("idle"), on_the_ground));
    }
}

/// What an animal does while it stands.
fn movement(phase: Phase) -> &'static str {
    match phase {
        Phase::Drinks(_) => DRINK,
        Phase::Plays(_) => WALLOW,
        _ => "idle",
    }
}

fn act(drinkers: Query<&Drinker>, mut models: Query<(&ChildOf, &mut Standing)>) {
    for (body, mut standing) in &mut models {
        let Ok(drinker) = drinkers.get(body.parent()) else { continue };
        let next = movement(drinker.phase());
        if standing.0 != next {
            standing.0 = next;
        }
    }
}

/// The plain shape for a far animal: that of a dog or a goat who chases, in the size of this one.
/// So the slowest phones draw them together, and the animals here cost no draw call of their own.
fn plain(guest: Guest) -> (Beast, Vec3) {
    let beast = match guest {
        Guest::Pig | Guest::Dog => Beast::Dog,
        Guest::Goat | Guest::Zebu => Beast::Goat,
    };
    let size = |[length, height, width]: [f32; 3]| Vec3::new(width, height, length);
    (beast, size(guest.size()) / size(beast.size()))
}
