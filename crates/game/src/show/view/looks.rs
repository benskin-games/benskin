//! Simple shapes and colours for what has no model.

use std::{f32::consts::FRAC_PI_2, marker::PhantomData};

use benskin_sim::comfort::Mood;
use bevy::prelude::*;

use super::{BIKE_RED, CHARCOAL, CREAM, DRIVER_SIZE, Pools};
use crate::{
    bike,
    client::{self, Client},
    ground::Town,
    hazard::Puddle,
    mirror::not_mirrored,
    passenger_view::Sits,
    soil_look, water,
};

/// The grey-box shape and colour of every `Body`.
#[derive(Resource)]
pub(super) struct Look<Body> {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    body: PhantomData<Body>,
}

/// A material without any shine: a shine lays a white haze over the approved colours, and over the
/// dark side of a bump or a hole.
pub(crate) fn matte(color: Color) -> StandardMaterial {
    StandardMaterial { base_color: color, reflectance: 0.0, ..default() }
}

pub(super) fn add_look<Body: Component>(
    app: &mut App,
    shape: impl Into<Mesh>,
    material: impl Into<StandardMaterial>,
) {
    let world = app.world_mut();
    let mesh = world.resource_mut::<Assets<Mesh>>().add(shape);
    let material = world.resource_mut::<Assets<StandardMaterial>>().add(material);
    app.insert_resource(Look::<Body> { mesh, material, body: PhantomData })
        .add_systems(Update, dress::<Body>);
}

pub(super) fn dress<Body: Component>(
    mut commands: Commands,
    look: Res<Look<Body>>,
    bodies: Query<Entity, (With<Body>, Without<Mesh3d>)>,
) {
    for body in &bodies {
        commands
            .entity(body)
            .insert((Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone())));
    }
}

/// Things of this kind that nobody sees yet.
type Bare<Kind> = (With<Kind>, Without<Mesh3d>);

pub(super) fn dress_puddles(
    mut commands: Commands,
    pools: Res<Pools>,
    town: Res<Town>,
    puddles: Query<(Entity, &Transform), Bare<Puddle>>,
) {
    for (puddle, place) in &puddles {
        let at = place.translation.xz();
        let soils = town.0.soils();
        // Sand sinks, so water on earth that drinks well stays clear. Clay floats.
        let earth = water::made_of(soil_look::mud(&soils, at), soils.drinks(at.x, at.y));
        let look = (Mesh3d(pools.mesh.clone()), MeshMaterial3d(pools.material.clone()));
        commands.entity(puddle).insert((look, earth, not_mirrored()));
    }
}

/// A box of this colour with red side covers, without wheels.
pub(crate) fn body_mesh(color: Color) -> Mesh {
    let radius = bike::SIZE.x / 2.0;
    let body = Vec3::new(bike::SIZE.x, bike::SIZE.y - radius, bike::SIZE.z);
    let mut mesh =
        painted(Cuboid::from_size(body).into(), color).translated_by(Vec3::Y * (radius / 2.0));
    let covers = Vec3::new(bike::SIZE.x + 0.04, body.y * 0.5, body.z * 0.3);
    // Both have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&painted(Cuboid::from_size(covers).into(), BIKE_RED));
    mesh
}

/// The same box on two dark wheels, with its driver.
pub(crate) fn bike_mesh_in(color: Color) -> Mesh {
    let mut mesh = parked_bike_mesh_in(color);
    let seat = Vec3::Y * ((bike::SIZE.y + DRIVER_SIZE.y) / 2.0);
    // All parts have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&painted(Cuboid::from_size(DRIVER_SIZE).into(), CREAM).translated_by(seat));
    mesh
}

/// The same without its driver.
pub(crate) fn parked_bike_mesh_in(color: Color) -> Mesh {
    let radius = bike::SIZE.x / 2.0;
    let mut mesh = body_mesh(color);
    let wheels = [-0.5, 0.5].map(|side| {
        let axle = Vec3::new(0.0, radius - bike::SIZE.y / 2.0, side * bike::WHEELBASE);
        painted(Cylinder::new(radius, bike::SIZE.x * 0.6).into(), CHARCOAL)
            .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
            .translated_by(axle)
    });
    for part in &wheels {
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(part);
    }
    mesh
}

pub(crate) fn painted(mesh: Mesh, color: Color) -> Mesh {
    let colors = vec![color.to_linear().to_f32_array(); mesh.count_vertices()];
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// How far the mesh of a puddle reaches beyond its usual shore. `water.wesl` cuts an uneven shore
/// out of it, which is as large as the puddle on average.
pub(crate) const SHORE: f32 = 1.28;

/// Water lying on the road: it is 1 cm above its level, so the water and the
/// ground never flicker.
pub(super) fn pool(size: Vec3) -> Mesh {
    Circle::new(0.5)
        .mesh()
        .resolution(24)
        .build()
        .rotated_by(Quat::from_rotation_x(-FRAC_PI_2))
        .scaled_by((size * SHORE).with_y(1.0))
        .translated_by(Vec3::Y * 0.01)
}

/// The mood a client's colour shows.
#[derive(Component, PartialEq)]
pub(super) struct ShownMood(Mood);

/// Once the model of a client is there, only the sign shows their mood.
type IsABox = (Changed<Client>, Without<Sits>);

pub(super) fn dress_clients(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    clients: Query<(Entity, &Client, Option<&ShownMood>), IsABox>,
) {
    for (entity, client, shown) in &clients {
        let mood = client.mood();
        if shown == Some(&ShownMood(mood)) {
            continue;
        }
        let color = match mood {
            Mood::Calm => Color::srgb(0.18, 0.38, 0.66),
            Mood::Worried | Mood::WantsOff => Color::srgb(0.95, 0.55, 0.1),
        };
        commands.entity(entity).insert((
            ShownMood(mood),
            Mesh3d(meshes.add(Cuboid::from_size(client::SIZE))),
            MeshMaterial3d(materials.add(color)),
        ));
    }
}
