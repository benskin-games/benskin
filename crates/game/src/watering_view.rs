//! How the animals at the puddles look and move.

use avian3d::prelude::TransformInterpolation;
use benskin_sim::{
    crossing::Who,
    watering::{Guest, Phase},
};
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    chase_view::on_four_legs,
    crossing_view::{EARTH, blocks, built},
    view::{CHARCOAL, CREAM},
    walking::{DRINK, DrawnNear, Going, Model, StandIn, Standing, Variant, WALLOW, ZEBU},
    watering::Drinker,
};

/// On the lowest tier, the model of an animal is only drawn nearer than this, in metres.
const NEAR_ON_LOW: f32 = 18.0;

/// Shows the animals at the puddles.
pub struct WateringViewPlugin;

impl Plugin for WateringViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(Update, (dress, act).chain());
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Drinker, TransformInterpolation>();
    }
}

/// The plain shapes made so far, and their paint. It is white: the colours are in the corners.
#[derive(Resource, Default)]
struct Looks {
    boxes: HashMap<Guest, Handle<Mesh>>,
    paint: Option<Handle<StandardMaterial>>,
}

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    drinkers: Query<(Entity, &Drinker), Added<Drinker>>,
) {
    for (number, (body, drinker)) in (0..).zip(&drinkers) {
        let guest = drinker.guest();
        let Looks { boxes, paint } = &mut *looks;
        let shape = boxes.entry(guest).or_insert_with(|| meshes.add(figure(guest))).clone();
        let paint = paint.get_or_insert_with(|| materials.add(Color::WHITE)).clone();
        let (model, scale) = match guest {
            Guest::Pig => (Model::Pig, 1.0),
            Guest::Goat => (Model::Goat, 1.0),
            Guest::Dog => (Model::Dog, 1.0),
            Guest::Zebu => (Model::Zebu, ZEBU),
        };
        let on_the_ground = Transform::from_xyz(0.0, -guest.size()[1] / 2.0, 0.0)
            .with_rotation(model.ahead())
            .with_scale(Vec3::splat(scale));
        commands
            .entity(body)
            .insert((Going::default(), DrawnNear(NEAR_ON_LOW)))
            .with_child((StandIn, Mesh3d(shape), MeshMaterial3d(paint)))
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

/// The plain shape of an animal that looks towards `-z`.
fn figure(guest: Guest) -> Mesh {
    let size = guest.size();
    let blocks = match guest {
        Guest::Pig => on_four_legs(size, CHARCOAL, 0.26),
        Guest::Goat => on_four_legs(size, CREAM, 0.2),
        Guest::Dog => on_four_legs(size, EARTH, 0.14),
        Guest::Zebu => blocks(Who::Zebu, 0),
    };
    built(blocks, size[1])
}
