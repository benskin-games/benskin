//! The models of the people who come out to see a crash. They look where they go, and then at what
//! happened. The one who helps bends down to it.

use benskin_sim::{onlookers::Does, quality::Level};
use bevy::prelude::*;

use crate::{
    client::{self, Passenger},
    onlookers::{MostOnlookers, Watches},
    pedestrians::Pedestrian,
    quality::QualityChoice,
    walking::{CATCH_BREATH, DrawnNear, Going, Model, StandIn, Standing, looking},
};

/// On the light levels they are models from this far, in metres.
const DRAWN: f32 = 16.0;

/// Those who look, and those who help.
const LOOKS: [Model; 6] = [
    Model::Pedestrian(Pedestrian::DressGirl),
    Model::Pedestrian(Pedestrian::Mother),
    Model::Pedestrian(Pedestrian::StreetSeller),
    Model::Pedestrian(Pedestrian::Schoolboy),
    Model::Pedestrian(Pedestrian::OldWoman),
    Model::Pedestrian(Pedestrian::Herder),
];
const HELPS: [Model; 3] = [
    Model::Passenger(Passenger::Groom),
    Model::Passenger(Passenger::Businesswoman),
    Model::Passenger(Passenger::Grandfather),
];

/// Shows the people who come out. It needs `WalkingPlugin`.
pub struct OnlookersViewPlugin;

impl Plugin for OnlookersViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(
            Update,
            (limit.run_if(resource_exists_and_changed::<QualityChoice>), dress, look_at_it),
        );
    }
}

/// What stands in for everyone until their model is there.
#[derive(Resource)]
struct Plain(Mesh3d, MeshMaterial3d<StandardMaterial>);

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = Mesh3d(meshes.add(Cuboid::from_size(client::SIZE)));
    commands.insert_resource(Plain(mesh, MeshMaterial3d(materials.add(crate::view::CREAM))));
}

/// How many may come on this level.
fn most(level: Level) -> usize {
    match level {
        Level::Least | Level::Light => 2,
        Level::Medium => 3,
        Level::Strong | Level::Full => 5,
    }
}

fn limit(choice: Res<QualityChoice>, mut limit: ResMut<MostOnlookers>) {
    limit.set_if_neq(MostOnlookers(most(choice.level())));
}

fn dress(
    mut commands: Commands,
    plain: Res<Plain>,
    new: Query<(Entity, &Watches), Added<Watches>>,
) {
    for (body, watches) in &new {
        let number = usize::from(watches.number());
        let model =
            if watches.helps() { HELPS[number % HELPS.len()] } else { LOOKS[number % LOOKS.len()] };
        let feet = Transform::from_xyz(0.0, -client::SIZE.y / 2.0, 0.0);
        let mut body = commands.entity(body);
        body.insert((Going::default(), DrawnNear(DRAWN)));
        body.with_child((StandIn, plain.0.clone(), plain.1.clone()));
        let shown = (model, feet.with_rotation(model.ahead()));
        if watches.helps() {
            body.with_child((shown, Standing(CATCH_BREATH)));
        } else {
            body.with_child(shown);
        }
    }
}

type OfAnOnlooker = (&'static Model, &'static ChildOf, &'static mut Transform);

fn look_at_it(
    people: Query<(&Watches, &Transform, &Going)>,
    mut models: Query<OfAnOnlooker, Without<Watches>>,
) {
    for (model, body, mut place) in &mut models {
        let Ok((watches, there, going)) = people.get(body.parent()) else { continue };
        let turned = if matches!(watches.does(), Does::Looks(_)) {
            Some(looking(watches.at() - there.translation.xz()))
        } else {
            going.heading()
        };
        if let Some(turned) = turned {
            place.rotation = turned * model.ahead();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_level_lets_more_people_come() {
        assert!(Level::ALL.windows(2).all(|pair| most(pair[0]) <= most(pair[1])));
    }
}
