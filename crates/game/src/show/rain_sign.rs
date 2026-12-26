//! The sign above someone who minds the rain: an umbrella on a yellow disc while they think about the
//! ride, and on a red one with spikes when they refuse it. It says what they miss, and the outline says
//! the answer without the colour.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::sign::{Drawing, FacesCamera, MIDDLE, ring};
use crate::{
    dashboard::Dashboard,
    drenched::MindsTheRain,
    photo::takes_pictures,
    settings_page::Page,
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// From the middle of someone who stands to the middle of the sign, in metres. It leaves the face free.
const ABOVE: f32 = 1.75;

/// The sign of one person who waits. It is a child of them.
#[derive(Component)]
struct RainSign;

/// The two signs, shared by everyone.
#[derive(Resource)]
struct Signs {
    thinks: Handle<Mesh>,
    refuses: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

/// Shows who minds the rain. It needs `SignPlugin`, which turns the signs towards the camera.
pub struct RainSignPlugin;

impl Plugin for RainSignPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dashboard>()
            .add_systems(Startup, draw)
            .add_systems(Update, (take, give, show).chain());
    }
}

fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Signs {
        thinks: meshes.add(thinks()),
        refuses: meshes.add(refuses()),
        // Unlit, so it reads the same under a dark sky.
        material: materials.add(StandardMaterial { unlit: true, ..default() }),
    });
}

fn give(
    mut commands: Commands,
    signs: Res<Signs>,
    people: Query<(Entity, &MindsTheRain), Added<MindsTheRain>>,
) {
    for (person, minds) in &people {
        let mesh = if minds.refuses() { &signs.refuses } else { &signs.thinks };
        commands.entity(person).insert_if_new(Visibility::default()).with_child((
            Name::new("Rain sign"),
            RainSign,
            FacesCamera,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(signs.material.clone()),
            Transform::from_xyz(0.0, ABOVE, 0.0),
            Visibility::Hidden,
        ));
    }
}

fn take(
    mut commands: Commands,
    signs: Query<(Entity, &ChildOf), With<RainSign>>,
    people: Query<(), With<MindsTheRain>>,
) {
    for (sign, person) in &signs {
        if !people.contains(person.parent()) {
            commands.entity(sign).despawn();
        }
    }
}

fn show(
    dashboard: Res<Dashboard>,
    page: Option<Res<Page>>,
    people: Query<&MindsTheRain>,
    mut signs: Query<(&ChildOf, &mut Visibility), With<RainSign>>,
) {
    let is_on = dashboard.faces && !takes_pictures(page);
    for (person, mut visibility) in &mut signs {
        let still_minds = people.get(person.parent()).is_ok_and(|minds| !minds.lets_on());
        let wanted = if is_on && still_minds { Visibility::Inherited } else { Visibility::Hidden };
        visibility.set_if_neq(wanted);
    }
}

fn thinks() -> Mesh {
    let mut sign = Drawing::default();
    sign.outlined(&ring(MIDDLE, 12, |_| 29.0), 2.5, RIPE_PLANTAIN);
    umbrella(&mut sign, CHARCOAL);
    sign.mesh()
}

fn refuses() -> Mesh {
    let mut sign = Drawing::default();
    let spikes = |corner| if corner % 2 == 0 { 30.5 } else { 23.5 };
    sign.outlined(&ring(MIDDLE, 20, spikes), 2.25, BIKE_RED);
    umbrella(&mut sign, CREAM);
    sign.mesh()
}

fn umbrella(sign: &mut Drawing, color: Color) {
    /// The middle of its lower edge, and how far it goes to each side.
    const EDGE: Vec2 = Vec2::new(32.0, 34.0);
    const REACH: f32 = 17.0;
    let stick = [(32.0, 33.0), (32.0, 48.0), (38.0, 48.0), (38.0, 44.0)];
    sign.line(&stick.map(Vec2::from), 3.5, color);
    let cloth = (0..9u8).map(|corner| {
        let turn = PI * f32::from(corner) / 8.0 - FRAC_PI_2;
        EDGE + REACH * Vec2::new(turn.sin(), -turn.cos())
    });
    sign.fill(&cloth.collect::<Vec<_>>(), color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_takes_few_triangles() {
        for sign in [thinks(), refuses()] {
            assert!((1..=100).contains(&(sign.count_vertices() / 3)));
        }
    }
}
