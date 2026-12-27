//! Shows the decks over a lake: grey old planks, the beam along their edge, and the posts that carry
//! them. `ground/decks.rs` makes them solid.

use benskin_sim::{quality::Level, water::Waters};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    ground::{Shape, Town},
    mirror::not_mirrored,
    quality::{self, QualityChoice},
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
};

mod boards;
mod wood;

/// The planks of a square of the map with this side are one mesh, in metres.
const PLANKS: f32 = 120.0;
/// The same for the posts: they are small, and only the near ones show.
const POSTS: f32 = 40.0;

/// What a mesh of this module shows.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Planks,
    Posts,
}

impl Part {
    /// How far away its middle shows, in metres.
    fn range(self, level: Level) -> VisibilityRange {
        let until = match (self, level) {
            (Self::Planks, Level::Least | Level::Light) => 260.0,
            (Self::Planks, Level::Medium) => 420.0,
            (Self::Planks, _) => 700.0,
            (Self::Posts, Level::Least | Level::Light) => 60.0,
            (Self::Posts, Level::Medium) => 110.0,
            (Self::Posts, _) => 190.0,
        };
        VisibilityRange::abrupt(0.0, until)
    }
}

/// Shows the decks.
pub struct DecksViewPlugin;

impl Plugin for DecksViewPlugin {
    fn build(&self, app: &mut App) {
        app.makes_ahead::<Wood>().on_each_map(MapStage::After, || spawn).add_systems(
            Update,
            follow_the_level.run_if(resource_exists_and_changed::<QualityChoice>),
        );
    }
}

/// All meshes of the decks of a map, each around its middle, and the picture of the wood.
struct Wood {
    parts: Vec<(Part, Vec2, Mesh)>,
    picture: Option<Image>,
}

impl Wood {
    fn over(waters: &Waters) -> Self {
        if waters.decks().is_empty() {
            return Self { parts: Vec::new(), picture: None };
        }
        let edges = waters.deck_edges();
        let planks = boards::planks(&waters.boards(), &edges, PLANKS);
        let posts = boards::posts(waters, &edges, POSTS);
        let planks = planks.into_iter().map(|(middle, mesh)| (Part::Planks, middle, mesh));
        let posts = posts.into_iter().map(|(middle, mesh)| (Part::Posts, middle, mesh));
        Self { parts: planks.chain(posts).collect(), picture: Some(wood::picture()) }
    }
}

impl OfAMap for Wood {
    fn of(town: &Town, _: &Shape) -> Self {
        Self::over(&town.0.waters)
    }
}

fn spawn(
    mut commands: Commands,
    map: ThisMap,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    images: Option<ResMut<Assets<Image>>>,
    choice: Option<Res<QualityChoice>>,
) {
    let Wood { parts, picture } = map.part();
    if parts.is_empty() {
        return;
    }
    let level = quality::now(choice);
    let paint = materials.add(StandardMaterial {
        base_color_texture: images.zip(picture).map(|(mut images, picture)| images.add(picture)),
        perceptual_roughness: 0.93,
        reflectance: 0.2,
        ..default()
    });
    for (part, middle, mesh) in parts {
        commands.spawn((
            Name::new("Planks and posts"),
            part,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            Transform::from_xyz(middle.x, 0.0, middle.y),
            part.range(level),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
}

fn follow_the_level(
    choice: Option<Res<QualityChoice>>,
    mut parts: Query<(&Part, &mut VisibilityRange)>,
) {
    let level = quality::now(choice);
    for (part, mut shown) in &mut parts {
        *shown = part.range(level);
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{map::Map, region::Region};

    use super::*;

    #[test]
    fn only_a_town_on_a_lake_has_decks_to_show() {
        assert!(Wood::over(&Map::of(Region::LargeTown, 1).waters).parts.is_empty());
        let lake = Wood::over(&Map::of(Region::LakeTown, 1).waters);
        let triangles = |of: Part, near: Vec2, metres: f32| -> usize {
            let these = lake.parts.iter().filter(|it| it.0 == of && it.1.distance(near) < metres);
            these.map(|it| it.2.indices().map_or(0, |it| it.len() / 3)).sum()
        };
        // In the middle of the town, on the light level: more than what the camera sees at once.
        let around = Vec2::new(80.0, 200.0);
        let (planks, posts) =
            (triangles(Part::Planks, around, 260.0), triangles(Part::Posts, around, 60.0));
        println!("{planks} triangles of planks, {posts} of posts");
        assert!(planks > 1_000 && planks < 30_000, "{planks}");
        assert!(posts > 200 && posts < 8_000, "{posts}");
    }
}
